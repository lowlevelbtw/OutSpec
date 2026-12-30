<p align="center">
  <img src="https://raw.githubusercontent.com/lowlevelbtw/OutSpec/main/assets/outspec-hero.webp" alt="A cinematic media frame with offset technical delivery outlines" width="760">
</p>

<h1 align="center">OutSpec</h1>

<p align="center"><strong>Check your export before handing it off.</strong></p>

<p align="center">A local Rust CLI for media delivery validation.</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="docs/PROFILE_REFERENCE.md">Profiles</a> ·
  <a href="docs/REPORT_SCHEMA.md">Reports</a> ·
  <a href="https://github.com/lowlevelbtw/OutSpec/actions">CI</a>
</p>

---

OutSpec reads media metadata with FFprobe and compares it with a reusable
TOML delivery profile. It reports exactly which configured requirements passed
or failed without modifying the source file.

<a id="overview"></a>
<a id="know-what-failed"></a>

## Quick start

Install [FFmpeg/FFprobe](https://ffmpeg.org/download.html) and Rust 1.85 or newer.

```sh
git clone https://github.com/lowlevelbtw/OutSpec.git
cd OutSpec
cargo build --locked --release
```

Linux:

```sh
./target/release/outspec check final-export.mp4 --profile profiles/example-1080p.toml
```

Windows:

```powershell
.\target\release\outspec.exe check final-export.mp4 --profile profiles/example-1080p.toml
```

## Example result

If the profile requires 1920 px but your video is 1280 px wide:

```text
FAIL VIDEO_WIDTH_NOT_ALLOWED
  Expected: [1920]
  Actual:   1280
```

OutSpec checks metadata such as resolution, codec, frame rate and audio. It doesn't perform full video quality control.

## Learn more

- [Installation](docs/INSTALLATION.md)
- [Create a delivery profile](docs/PROFILE_REFERENCE.md)
- [Report format and exit codes](docs/REPORT_SCHEMA.md)
- [Limitations](docs/LIMITATIONS.md)

Source builds are available for supported Windows and Linux targets. Binary releases are pending review.

[Apache 2.0 License](LICENSE).
