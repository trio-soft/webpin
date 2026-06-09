use crate::cli::PresetArg;
use anyhow::Context;
use image::DynamicImage;
use std::fs;
use std::path::Path;
use webp::{Encoder, WebPConfig};

#[derive(Debug, Clone, Copy)]
pub struct ConvertOptions {
    pub quality: f32,
    pub lossless: bool,
    pub near_lossless: Option<u8>,
    pub alpha_quality: u8,
    pub method: u8,
    pub preset: PresetArg,
    pub exact: bool,
    pub mkdir: bool,
}

pub fn convert_to_webp(
    source: &Path,
    output: &Path,
    options: ConvertOptions,
) -> anyhow::Result<()> {
    let bytes =
        fs::read(source).with_context(|| format!("failed to read source: {}", source.display()))?;
    let image = image::load_from_memory(&bytes)
        .with_context(|| format!("failed to decode image: {}", source.display()))?;

    let webp_data = encode(image, options)?;

    if let Some(parent) = output.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            if options.mkdir {
                fs::create_dir_all(parent).with_context(|| {
                    format!("failed to create output dir: {}", parent.display())
                })?;
            } else {
                anyhow::bail!(
                    "output directory does not exist: {} (use --mkdir)",
                    parent.display()
                );
            }
        }
    }
    fs::write(output, &*webp_data)
        .with_context(|| format!("failed to write output: {}", output.display()))?;
    Ok(())
}

fn encode(image: DynamicImage, options: ConvertOptions) -> anyhow::Result<webp::WebPMemory> {
    let rgba = image.to_rgba8();
    let (width, height) = rgba.dimensions();
    let encoder = Encoder::from_rgba(rgba.as_raw(), width, height);

    let mut config =
        WebPConfig::new().map_err(|_| anyhow::anyhow!("failed to initialize WebP config"))?;
    config.lossless = if options.lossless { 1 } else { 0 };
    config.quality = options.quality;
    config.method = i32::from(options.method);
    config.alpha_quality = i32::from(options.alpha_quality);
    config.exact = if options.exact { 1 } else { 0 };

    apply_preset(&mut config, options.preset);

    if let Some(level) = options.near_lossless {
        config.near_lossless = i32::from(level);
    }

    encoder
        .encode_advanced(&config)
        .map_err(|e| anyhow::anyhow!("webp encode error: {e:?}"))
}

fn apply_preset(config: &mut WebPConfig, preset: PresetArg) {
    match preset {
        PresetArg::Default => {}
        PresetArg::Photo => {
            config.sns_strength = 80;
            config.filter_strength = 35;
            config.filter_sharpness = 3;
        }
        PresetArg::Picture => {
            config.sns_strength = 70;
            config.filter_strength = 25;
            config.filter_sharpness = 4;
        }
        PresetArg::Drawing => {
            config.sns_strength = 20;
            config.filter_strength = 10;
            config.filter_sharpness = 6;
        }
        PresetArg::Icon => {
            config.sns_strength = 0;
            config.filter_strength = 0;
            config.filter_sharpness = 7;
        }
        PresetArg::Text => {
            config.sns_strength = 0;
            config.filter_strength = 0;
            config.filter_sharpness = 7;
            config.segments = 2;
        }
    }
}
