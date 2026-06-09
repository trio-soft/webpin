# webpin

`webpin` is a Rust CLI tool that converts image files to WebP.

It supports:
- wildcard input patterns
- multiple patterns in the same command
- configurable WebP encoder settings
- parallel conversion
- optional JSON reporting

If no output pattern is provided, `webpin` writes output next to each source file using the same filename stem and a `.webp` extension.

## Features

- Convert common image formats (`jpg`, `jpeg`, `png`, `bmp`, `tiff`, `gif`, and others supported by the `image` crate)
- Use multiple inputs at once:
  - exact file paths
  - directory paths
  - glob patterns like `images/**/*.png`
- Fine-grained WebP controls:
  - quality, lossless, near-lossless
  - alpha quality
  - encoder method/speed tradeoff
  - preset and exact mode
- Safe-by-default output behavior (skip existing outputs unless forced)
- Dry run mode for previewing work without writing files
- Fail-fast or continue-on-error behavior
- Progress bar display

## Installation

## Requirements

- Rust toolchain (stable)

## Build from source

```bash
cargo build --release
```

Binary path:

```bash
target/release/webpin
```

Optional local install:

```bash
cargo install --path .
```

## Quick Start

Convert all JPG files in a folder:

```bash
webpin "images/*.jpg"
```

Convert multiple patterns in one run:

```bash
webpin "images/**/*.jpg" "assets/**/*.png" "cover.jpeg"
```

Default output behavior (no `--output`):

- `photos/cat.png` -> `photos/cat.webp`
- `banner.JPG` -> `banner.webp`

## Usage

```bash
webpin [OPTIONS] <INPUTS>...
```

`<INPUTS>...` accepts one or more file paths, directories, or glob patterns.

### Examples

Set quality and method:

```bash
webpin "img/*.{jpg,png}" --quality 90 --method 6
```

Lossless conversion with near-lossless preprocessing:

```bash
webpin "assets/**/*.png" --lossless --near-lossless 75
```

Control alpha channel quality:

```bash
webpin "icons/**/*.png" --alpha-quality 85
```

Use encoder preset and exact mode:

```bash
webpin "art/**/*.png" --preset drawing --exact
```

Custom output pattern with directory creation:

```bash
webpin "input/**/*.*" --output "dist/{dir}/{name}.webp" --mkdir
```

Preview actions only:

```bash
webpin "images/**/*.*" --dry-run --verbose
```

Show progress and write JSON report:

```bash
webpin "batch/**/*.tif" --progress --report report.json
```

## Output Pattern Placeholders

When using `--output`, these placeholders are supported:

- `{dir}`: source directory
- `{name}`: source filename stem
- `{ext}`: source extension
- `{file}`: source filename with extension
- `{index}`: sequence index within current run

Examples:

```bash
webpin "img/*.png" --output "dist/{name}.webp"
webpin "img/*.png" --output "dist/{name}-{index}"
```

If rendered output has no extension, `.webp` is appended.

## Command Options

## Input and output

- `-o, --output <pattern>` output template/pattern
- `--mkdir` create missing output directories

## Encoding

- `-q, --quality <0-100>` lossy quality (default: `90`)
- `--lossless` use lossless mode
- `--near-lossless <0-100>` near-lossless preprocessing level
- `--alpha-quality <0-100>` alpha channel quality (default: `100`)
- `-m, --method <0-6>` encoding effort/speed (default: `4`)
- `--preset <default|photo|picture|drawing|icon|text>` encoder preset
- `--exact` preserve RGB in transparent areas

## Execution and behavior

- `-j, --jobs <N>` parallel worker count
- `--progress` show progress bar
- `--dry-run` plan without writing files
- `--continue-on-error` continue processing after failures
- `--fail-fast` stop on first failure

## Filtering

- `--recursive` recurse into directory inputs
- `--include-hidden` include hidden files
- `--ext <csv>` allowed extensions (example: `--ext jpg,png`)
- `--min-size <bytes>` skip files below size
- `--max-size <bytes>` skip files above size

## Safety and logging

- `-f, --force` overwrite output files
- `-n, --no-clobber` skip existing outputs
- `-v, --verbose` verbose logs
- `-s, --silent` suppress non-error output
- `--report <path>` write JSON run report

## Exit Behavior

- Without `--fail-fast`, all matched files are attempted and failures are reported.
- With `--fail-fast`, processing stops on first failed conversion and exits non-zero.

## Development

Run tests:

```bash
cargo test
```

Show help:

```bash
cargo run -- --help
```

## Notes

- Hidden files are excluded by default.
- Existing outputs are skipped by default unless `--force` is set.
- Use quotes around glob patterns so your shell passes patterns to `webpin`.

## License

No license file has been added yet.
