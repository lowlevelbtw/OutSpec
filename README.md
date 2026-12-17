<h1 align="center">OutSpec</h1>

<p align="center">
  <strong>Media delivery, checked.</strong>
</p>

<p align="center">
  Turn audio and video delivery requirements into repeatable, local checks.
</p>

<p align="center">
  <a href="https://github.com/lowlevelbtw/OutSpec/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/lowlevelbtw/OutSpec/ci.yml?branch=main&style=flat-square&label=CI" alt="CI status"></a>
  <img src="https://img.shields.io/badge/Rust-1.85%2B-CE422B?style=flat-square" alt="Rust 1.85 or newer">
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux-2563eb?style=flat-square" alt="Windows and Linux x86-64">
  <img src="https://img.shields.io/badge/license-Apache--2.0-blue?style=flat-square" alt="Apache 2.0 license">
  <img src="https://img.shields.io/badge/status-v0.1.0--rc1-orange?style=flat-square" alt="Release candidate">
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="docs/PROFILE_REFERENCE.md">Profiles</a> ·
  <a href="docs/REPORT_SCHEMA.md">Reports</a> ·
  <a href="https://github.com/lowlevelbtw/OutSpec/releases">Releases</a>
</p>

---

## What is OutSpec?

OutSpec is a Rust command-line tool that checks a local audio or video file against a reusable TOML delivery profile. It uses FFprobe to inspect media metadata and reports mismatches with stable finding codes, expected and actual values, and suggested fixes.

Delivery requirements often live in briefs, spreadsheets and export presets. OutSpec puts those requirements into a file that editors, media teams and automation pipelines can reuse and version alongside their work.

It checks the file you have against the requirements you define. It does not modify the original media.

## Quick start

Install [FFmpeg/FFprobe](https://ffmpeg.org/download.html) and ensure `ffprobe` is on your PATH. Source builds require Rust 1.85 or newer.

```sh
git clone https://github.com/lowlevelbtw/OutSpec.git
cd OutSpec
cargo build --locked --release
```

**Linux**

```sh
./target/release/outspec check final-export.mp4 --profile profiles/example-1080p.toml
```

**Windows PowerShell**

```powershell
.\target\release\outspec.exe check final-export.mp4 --profile profiles/example-1080p.toml
```

An illustrative failure report:

```text
OutSpec 0.1.0-rc1 — FAIL
Input:   final-export.mp4
Profile: Example 1080p Delivery (schema v1)
Checks:  13 evaluated, 12 passed, 1 failed

FAIL VIDEO_WIDTH_NOT_ALLOWED
  Field:    video[0].width
  Expected: [1920]
  Actual:   1280
  Reason:   Video width is not permitted by this profile.
  Fix:      Export the video stream at an allowed width (1920), then validate again.
```

See [Installation](docs/INSTALLATION.md) for binary archives, prerequisites and checksum verification.

## How it works

```mermaid
flowchart TD
    A["Media file"] --> C["FFprobe inspection"]
    B["TOML profile"] --> D["Profile validation"]
    C --> E["Compare metadata with requirements"]
    D --> E
    E --> F{"Requirements satisfied?"}
    F -->|Yes| G["PASS"]
    F -->|No| H["FAIL with findings"]
    G --> I["Terminal / JSON / Markdown"]
    H --> I
```

| Stage | What happens |
|---|---|
| **Define** | Record delivery requirements in a TOML profile. |
| **Inspect** | Read metadata with FFprobe. |
| **Validate** | Compare file, video and audio properties against the configured rules. |
| **Report** | Return the result, actionable findings and a stable process exit code. |

The diagram shows the normal validation path. Configuration, inspection and report errors have their own exit codes.

## Supported checks

| File and container | Video | Audio |
|---|---|---|
| Container format tokens | Stream presence | Stream presence |
| Duration bounds | Codec | Codec |
| Maximum file size | Width and height | Sample rate |
| | Exact average frame rate | Channel count |

Configured stream constraints apply to every relevant stream. If required metadata is unavailable, OutSpec reports it instead of guessing.

## Delivery profiles

A profile describes what a delivery file must satisfy. For example:

```toml
schema_version = 1
name = "Example 1080p Delivery"

[file]
format_tokens_any = ["mp4"]
max_size_bytes = 1_000_000_000

[video]
required = true
codecs_any = ["h264"]
widths_any = [1920]
heights_any = [1080]
frame_rates_any = ["30000/1001", "25/1"]

[audio]
required = true
codecs_any = ["aac"]
sample_rates_hz_any = [48000]
channels_any = [2]
```

This is a shortened example, not an official delivery specification. The repository includes a [complete example profile](profiles/example-1080p.toml) and a [reference for all supported rules](docs/PROFILE_REFERENCE.md).

## Reports and automation

Select `--format terminal`, `--format json` or `--format markdown`. Add `--output report.json` when generating a JSON report to save it to a new file.

| Exit code | Meaning |
|---:|---|
| `0` | Pass |
| `1` | Delivery requirements failed |
| `2` | Usage or profile error |
| `3` | Media inspection error |
| `4` | Report or output error |

Report formats share the same validation result. JSON output contains no progress logs or ANSI escape codes, and operational errors go to standard error.

OutSpec refuses to overwrite existing output files or write reports to the input media or profile path. See [Report Schema](docs/REPORT_SCHEMA.md) and [Exit Codes](docs/EXIT_CODES.md) for the automation contract.

## Design principles

**Read-only by design.** Inspect media without repairing, transcoding or uploading it.

**Requirements belong in profiles.** Keep delivery contracts explicit, reusable and version-controlled.

**Failures should be actionable.** Explain what differs from the specification and how to address it.

**Be honest about scope.** Metadata checks are not full media quality control. OutSpec does not perform full decoding, perceptual quality assessment, loudness analysis or subtitle verification. It checks one file per invocation and does not guarantee platform acceptance.

Read [Limitations](docs/LIMITATIONS.md) and [Implementation Decisions](docs/IMPLEMENTATION_DECISIONS.md) for the details.

## Tests and compatibility

| Platform | Release scope |
|---|---|
| Windows x86-64 | Supported target |
| Linux x86-64 | Supported target |
| macOS | Deferred |

GitHub Actions runs formatting, Clippy, Rust tests, release builds, Rust 1.85 compatibility, native FFprobe smoke tests and package verification. The synthetic media suite includes video-only, audio-only and multi-audio-stream cases.

Passing CI does not replace testing representative delivery media on the intended operating system.

**v0.1.0-rc1 is a release candidate.** Source is available on `main`. Binary publication is a separate step: the tag-triggered workflow prepares Windows and Linux archives, SHA-256 checksums and provenance attestations in a draft release for review. Windows binaries are not Authenticode-signed. OutSpec remains a working name pending trademark and namespace checks.

See [Release Process](docs/RELEASE_PROCESS.md), [Release Notes](docs/RELEASE_NOTES.md) and [GitHub Releases](https://github.com/lowlevelbtw/OutSpec/releases).

## Repository layout

```text
OutSpec/
├── src/                  Rust implementation
├── profiles/             Example delivery profiles
├── tests/                Integration tests and fixtures
├── scripts/              Smoke tests and release tools
├── docs/                 Technical reference
├── .github/workflows/    CI and release workflows
├── Cargo.toml
├── Cargo.lock
├── LICENSE
└── README.md
```

## Contributing

Focused bug reports and pull requests are welcome. Include reproduction steps, operating system, OutSpec and FFprobe versions, expected behavior and actual results. Use synthetic or shareable media instead of private customer files.

Read [CONTRIBUTING.md](CONTRIBUTING.md) before submitting changes. See [Project Origin](docs/PROJECT_ORIGIN.md) and [AUTHORS.md](AUTHORS.md) for project history and attribution.

## License

OutSpec is licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) for the full terms.
