use crate::cli::Cli;
use anyhow::Context;
use glob::glob;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub fn resolve_inputs(cli: &Cli) -> anyhow::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();

    for raw in &cli.inputs {
        let path = PathBuf::from(raw);
        if path.is_file() {
            push_if_match(&path, cli, &mut out, &mut seen)?;
            continue;
        }
        if path.is_dir() {
            scan_dir(&path, cli, &mut out, &mut seen)?;
            continue;
        }
        let entries = glob(raw).with_context(|| format!("invalid glob pattern: {raw}"))?;
        for entry in entries {
            match entry {
                Ok(p) if p.is_file() => push_if_match(&p, cli, &mut out, &mut seen)?,
                Ok(p) if p.is_dir() => scan_dir(&p, cli, &mut out, &mut seen)?,
                Ok(_) => {}
                Err(err) => return Err(err.into_error().into()),
            }
        }
    }

    Ok(out)
}

fn scan_dir(
    root: &Path,
    cli: &Cli,
    out: &mut Vec<PathBuf>,
    seen: &mut HashSet<PathBuf>,
) -> anyhow::Result<()> {
    let walker = if cli.recursive {
        WalkDir::new(root)
    } else {
        WalkDir::new(root).max_depth(1)
    };

    for entry in walker {
        let entry = entry?;
        let p = entry.path();
        if p.is_file() {
            push_if_match(p, cli, out, seen)?;
        }
    }
    Ok(())
}

fn push_if_match(
    p: &Path,
    cli: &Cli,
    out: &mut Vec<PathBuf>,
    seen: &mut HashSet<PathBuf>,
) -> anyhow::Result<()> {
    let file_name = p.file_name().and_then(|s| s.to_str()).unwrap_or_default();
    if !cli.include_hidden && file_name.starts_with('.') {
        return Ok(());
    }

    if !cli.ext.is_empty() {
        let ext = p
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let allowed = cli.ext.iter().any(|e| e.eq_ignore_ascii_case(&ext));
        if !allowed {
            return Ok(());
        }
    }

    let metadata = fs::metadata(p)?;
    if let Some(min) = cli.min_size
        && metadata.len() < min
    {
        return Ok(());
    }
    if let Some(max) = cli.max_size
        && metadata.len() > max
    {
        return Ok(());
    }

    let canonical = fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    if seen.insert(canonical) {
        out.push(p.to_path_buf());
    }
    Ok(())
}
