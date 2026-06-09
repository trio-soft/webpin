use anyhow::Context;
use image::DynamicImage;
use libwebp_sys::{WebPConfig, WebPImageHint, WebPPreset};
use std::fs;
use std::path::Path;
use webp::Encoder;

#[derive(Debug, Clone, Copy)]
pub struct ConvertOptions {
    pub quality: f32,
    pub lossless: bool,
    pub near_lossless: Option<u8>,
    pub alpha_quality: u8,
    pub method: u8,
    pub preset: WebPPreset,
    pub exact: bool,
    pub mkdir: bool,
}

pub fn convert_to_webp(
    source: &Path,
    output: &Path,
    options: ConvertOptions,
) -> anyhow::Result<()> {
    let bytes = fs::read(source).with_context(|| format!("failed to read source: {}", source.display()))?;
    let image = image::load_from_memory(&bytes)
        .with_context(|| format!("failed to decode image: {}", source.display()))?;

    let webp_data = encode(image, options)?;

    if let Some(parent) = output.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            if options.mkdir {
                fs::create_dir_all(parent)
                    .with_context(|| format!("failed to create output dir: {}", parent.display()))?;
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

    let mut config = WebPConfig::new_with_preset(options.preset, options.quality)
        .map_err(|_| anyhow::anyhow!("failed to initialize WebP config"))?;
    config.lossless = if options.lossless { 1 } else { 0 };
    config.quality = options.quality;
    config.method = i32::from(options.method);
    config.alpha_quality = i32::from(options.alpha_quality);
    config.exact = if options.exact { 1 } else { 0 };
    config.image_hint = if options.preset == WebPPreset::WEBP_PRESET_PHOTO {
        WebPImageHint::WEBP_HINT_PHOTO
    } else if options.preset == WebPPreset::WEBP_PRESET_PICTURE {
        WebPImageHint::WEBP_HINT_PICTURE
    } else if options.preset == WebPPreset::WEBP_PRESET_DRAWING
        || options.preset == WebPPreset::WEBP_PRESET_ICON
        || options.preset == WebPPreset::WEBP_PRESET_TEXT
    {
        WebPImageHint::WEBP_HINT_GRAPH
    } else {
        WebPImageHint::WEBP_HINT_DEFAULT
    };
    if let Some(level) = options.near_lossless {
        config.near_lossless = i32::from(level);
    }

    encoder
        .encode_advanced(&config)
        .map_err(|e| anyhow::anyhow!("webp encode error: {e:?}"))
}
