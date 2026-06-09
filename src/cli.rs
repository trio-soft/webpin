use clap::{ArgAction, Parser, ValueEnum};
use std::path::PathBuf;

#[derive(Parser, Debug, Clone)]
#[command(name = "webpin", version, about = "Convert image files to WebP")]
pub struct Cli {
    #[arg(required = true)]
    pub inputs: Vec<String>,

    #[arg(short = 'o', long = "output")]
    pub output: Option<String>,

    #[arg(long = "mkdir")]
    pub mkdir: bool,

    #[arg(short = 'q', long = "quality", default_value_t = 90)]
    pub quality: u8,

    #[arg(long = "lossless")]
    pub lossless: bool,

    #[arg(long = "near-lossless")]
    pub near_lossless: Option<u8>,

    #[arg(long = "alpha-quality", default_value_t = 100)]
    pub alpha_quality: u8,

    #[arg(short = 'm', long = "method", default_value_t = 4)]
    pub method: u8,

    #[arg(long = "preset", value_enum, default_value_t = PresetArg::Default)]
    pub preset: PresetArg,

    #[arg(long = "exact")]
    pub exact: bool,

    #[arg(short = 'j', long = "jobs")]
    pub jobs: Option<usize>,

    #[arg(long = "dry-run")]
    pub dry_run: bool,

    #[arg(long = "progress")]
    pub progress: bool,

    #[arg(
        long = "continue-on-error",
        action = ArgAction::SetTrue,
        default_value_t = true,
        conflicts_with = "fail_fast"
    )]
    pub continue_on_error: bool,

    #[arg(long = "fail-fast", conflicts_with = "continue_on_error")]
    pub fail_fast: bool,

    #[arg(long = "recursive")]
    pub recursive: bool,

    #[arg(long = "include-hidden")]
    pub include_hidden: bool,

    #[arg(long = "ext", value_delimiter = ',')]
    pub ext: Vec<String>,

    #[arg(long = "min-size")]
    pub min_size: Option<u64>,

    #[arg(long = "max-size")]
    pub max_size: Option<u64>,

    #[arg(short = 'f', long = "force", conflicts_with = "no_clobber")]
    pub force: bool,

    #[arg(short = 'n', long = "no-clobber")]
    pub no_clobber: bool,

    #[arg(short = 'v', long = "verbose", conflicts_with = "silent")]
    pub verbose: bool,

    #[arg(short = 's', long = "silent", conflicts_with = "verbose")]
    pub silent: bool,

    #[arg(long = "report")]
    pub report: Option<PathBuf>,
}

impl Cli {
    pub fn validate(&self) -> anyhow::Result<()> {
        if self.quality > 100 {
            anyhow::bail!("--quality must be in range 0..=100");
        }
        if self.alpha_quality > 100 {
            anyhow::bail!("--alpha-quality must be in range 0..=100");
        }
        if self.method > 6 {
            anyhow::bail!("--method must be in range 0..=6");
        }
        if let Some(level) = self.near_lossless
            && level > 100
        {
            anyhow::bail!("--near-lossless must be in range 0..=100");
        }
        if let (Some(min), Some(max)) = (self.min_size, self.max_size)
            && min > max
        {
            anyhow::bail!("--min-size cannot be larger than --max-size");
        }
        if let Some(jobs) = self.jobs
            && jobs == 0
        {
            anyhow::bail!("--jobs must be >= 1");
        }
        Ok(())
    }

    pub fn should_overwrite(&self) -> bool {
        self.force
    }

    pub fn should_stop_on_error(&self) -> bool {
        self.fail_fast
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum PresetArg {
    Default,
    Photo,
    Picture,
    Drawing,
    Icon,
    Text,
}
