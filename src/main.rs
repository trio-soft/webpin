mod cli;
mod convert;
mod input;
mod plan;
mod report;

use crate::cli::Cli;
use crate::convert::ConvertOptions;
use crate::report::{FileResult, RunReport};
use anyhow::Context;
use clap::Parser;
use indicatif::{ProgressBar, ProgressStyle};
use libwebp_sys::WebPPreset;
use rayon::prelude::*;
use rayon::ThreadPoolBuilder;
use std::fs;
use std::sync::{Arc, Mutex};

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    cli.validate()?;

    let inputs = input::resolve_inputs(&cli)?;
    if inputs.is_empty() {
        anyhow::bail!("no input files matched");
    }

    let jobs = cli.jobs.unwrap_or_else(num_cpus::get);
    ThreadPoolBuilder::new()
        .num_threads(jobs)
        .build_global()
        .context("failed to build rayon thread pool")?;

    let progress = build_progress(cli.progress, inputs.len());

    let files = if cli.fail_fast {
        let mut files = Vec::new();
        for (index, source) in inputs.iter().enumerate() {
            let result = process_one(&cli, source, index);
            let failed = result.status == "failed";
            files.push(result);
            if let Some(pb) = &progress {
                pb.inc(1);
            }
            if failed {
                break;
            }
        }
        if let Some(pb) = &progress {
            pb.finish_with_message("done");
        }
        files
    } else {
        let results = Arc::new(Mutex::new(Vec::<FileResult>::new()));
        inputs.par_iter().enumerate().for_each(|(index, source)| {
            let result = process_one(&cli, source, index);
            push_result(&results, result);
            if let Some(pb) = &progress {
                pb.inc(1);
            }
        });

        if let Some(pb) = &progress {
            pb.finish_with_message("done");
        }

        match Arc::try_unwrap(results) {
            Ok(mutex) => mutex.into_inner().unwrap_or_default(),
            Err(shared) => shared.lock().map(|g| g.clone()).unwrap_or_default(),
        }
    };
    let report = RunReport::new(files);

    if let Some(path) = &cli.report {
        let bytes = serde_json::to_vec_pretty(&report)?;
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, bytes)?;
    }

    if !cli.silent {
        println!(
            "total={} success={} failed={} skipped={}",
            report.total, report.success, report.failed, report.skipped
        );
    }

    if cli.should_stop_on_error() && report.failed > 0 {
        anyhow::bail!("conversion failed for one or more files");
    }

    Ok(())
}

fn push_result(results: &Arc<Mutex<Vec<FileResult>>>, result: FileResult) {
    if let Ok(mut guard) = results.lock() {
        guard.push(result);
    }
}

fn process_one(cli: &Cli, source: &std::path::Path, index: usize) -> FileResult {
    let target = match plan::resolve_output(source, cli.output.as_deref(), index) {
        Ok(path) => path,
        Err(err) => {
            return FileResult {
                source: source.to_path_buf(),
                target: source.to_path_buf(),
                status: "failed".to_string(),
                error: Some(err.to_string()),
            };
        }
    };

    if target.exists() && !cli.should_overwrite() {
        return FileResult {
            source: source.to_path_buf(),
            target,
            status: "skipped".to_string(),
            error: Some("target exists (use --force to overwrite)".to_string()),
        };
    }

    if cli.dry_run {
        return FileResult {
            source: source.to_path_buf(),
            target,
            status: "ok".to_string(),
            error: None,
        };
    }

    let options = ConvertOptions {
        quality: f32::from(cli.quality),
        lossless: cli.lossless,
        near_lossless: cli.near_lossless,
        alpha_quality: cli.alpha_quality,
        method: cli.method,
        preset: map_preset(cli.preset),
        exact: cli.exact,
        mkdir: cli.mkdir,
    };

    match convert::convert_to_webp(source, &target, options) {
        Ok(_) => FileResult {
            source: source.to_path_buf(),
            target,
            status: "ok".to_string(),
            error: None,
        },
        Err(err) => FileResult {
            source: source.to_path_buf(),
            target,
            status: "failed".to_string(),
            error: Some(err.to_string()),
        },
    }
}

fn map_preset(preset: cli::PresetArg) -> WebPPreset {
    match preset {
        cli::PresetArg::Default => WebPPreset::WEBP_PRESET_DEFAULT,
        cli::PresetArg::Photo => WebPPreset::WEBP_PRESET_PHOTO,
        cli::PresetArg::Picture => WebPPreset::WEBP_PRESET_PICTURE,
        cli::PresetArg::Drawing => WebPPreset::WEBP_PRESET_DRAWING,
        cli::PresetArg::Icon => WebPPreset::WEBP_PRESET_ICON,
        cli::PresetArg::Text => WebPPreset::WEBP_PRESET_TEXT,
    }
}

fn build_progress(enabled: bool, len: usize) -> Option<ProgressBar> {
    if !enabled {
        return None;
    }
    let pb = ProgressBar::new(len as u64);
    if let Ok(style) =
        ProgressStyle::with_template("[{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} {msg}")
    {
        pb.set_style(style);
    }
    Some(pb)
}
