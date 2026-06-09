use anyhow::Context;
use std::path::{Path, PathBuf};

pub fn resolve_output(
    source: &Path,
    output_pattern: Option<&str>,
    index: usize,
) -> anyhow::Result<PathBuf> {
    let source_dir = source
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .context("source file has invalid unicode filename")?;
    let ext = source
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    let file = source
        .file_name()
        .and_then(|s| s.to_str())
        .context("source file has invalid unicode filename")?;

    if let Some(pattern) = output_pattern {
        let mut rendered = pattern.to_string();
        rendered = rendered.replace("{dir}", &source_dir);
        rendered = rendered.replace("{name}", stem);
        rendered = rendered.replace("{ext}", ext);
        rendered = rendered.replace("{file}", file);
        rendered = rendered.replace("{index}", &index.to_string());

        let mut out = PathBuf::from(rendered);
        if out.is_dir() || pattern.ends_with('/') {
            out = out.join(format!("{stem}.webp"));
        }
        if out.extension().is_none() {
            out.set_extension("webp");
        }
        return Ok(out);
    }

    let mut out = source.to_path_buf();
    out.set_extension("webp");
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::resolve_output;
    use std::path::Path;

    #[test]
    fn default_output_replaces_extension() {
        let out = resolve_output(Path::new("img/a/cat.png"), None, 0).expect("resolve output");
        assert_eq!(out, Path::new("img/a/cat.webp"));
    }

    #[test]
    fn template_output_renders_placeholders() {
        let out = resolve_output(Path::new("img/a/cat.png"), Some("dist/{name}-{index}"), 3)
            .expect("resolve output");
        assert_eq!(out, Path::new("dist/cat-3.webp"));
    }
}
