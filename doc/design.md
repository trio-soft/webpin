# Image to WebP CLI (Rust) - Design

## Overview

`webpin` is a Rust CLI tool that converts image files to WebP.

Core requirements:
- Accept wildcard patterns and multiple input patterns in one command.
- Provide conversion controls (quality, lossless mode, parallelism, overwrite behavior).
- If no output pattern is provided, write output with the same filename and a `.webp` extension.

## Scope (v1)

- Input: file paths, directory paths, glob patterns.
- Output: `.webp` files.
- Conversion controls: `quality`, `lossless`, `jobs`, dry-run, overwrite policy.
- Selection controls: recursive scan, hidden files, extension allow-list, min/max input size.
- Reporting: optional JSON report.

Out of scope for v1:
- GUI
- URL input
- image editing operations (resize/crop/filter)

## CLI Contract

### Positional input

- `inputs...` (required): one or more paths or glob patterns

### Output behavior

- `-o, --output <pattern>`: output template
  - Placeholders: `{dir}`, `{name}`, `{ext}`, `{file}`, `{index}`
  - If omitted: output next to source with `.webp` extension
- `--mkdir`: create parent directories when needed

### Conversion options

- `-q, --quality <0-100>` (default `90`)
- `--lossless`

### Execution options

- `-j, --jobs <N>` (default: CPU count)
- `--dry-run`
- `--continue-on-error` (default)
- `--fail-fast`

### Selection and safety

- `--recursive`
- `--include-hidden`
- `--ext <csv>`
- `--min-size <bytes>`
- `--max-size <bytes>`
- `-f, --force` overwrite existing output
- `-n, --no-clobber` skip existing output (default)

### Logging/report

- `-v, --verbose`
- `-s, --silent`
- `--report <path>` JSON summary

## Input Resolution Rules

For each `inputs...` entry:
1. If it is an existing file, include it.
2. If it is an existing directory, scan it (`--recursive` decides depth).
3. Otherwise, treat it as a glob pattern.

Resolved files are deduplicated by canonical path.

## Output Resolution Rules

Given source `S`:

1. If `--output` is not set:
   - `target = S` with extension changed to `.webp`
2. If `--output` is set:
   - Render placeholders from source metadata
   - If rendered output points to a directory, append `<name>.webp`
   - If no extension is present, append `.webp`

Collision handling:
- default / `--no-clobber`: skip existing target
- `--force`: overwrite target

## Implementation Design

Modules:
- `cli.rs`: argument parsing and validation
- `input.rs`: path/glob resolution + filtering
- `plan.rs`: output path resolution
- `convert.rs`: image decode + WebP encode
- `report.rs`: result models and JSON report
- `main.rs`: orchestration

Key crates:
- `clap`, `globwalk`, `walkdir`
- `image`, `webp`
- `rayon`
- `anyhow`, `serde`, `serde_json`

## Verification

- Unit tests for output template rendering and path planning.
- Integration-level behavior tested via CLI execution manually:
  - multiple patterns
  - wildcard support
  - default output naming
  - force/no-clobber behavior
