# Technical References

These are implementation references, not substitutes for testing against the actual installed toolchain.

- FFprobe documentation: https://ffmpeg.org/ffprobe.html
  - FFprobe can emit JSON and exposes container metadata with `-show_format` and stream metadata with `-show_streams`.
- Rust 2024 Edition Guide: https://doc.rust-lang.org/edition-guide/rust-2024/
  - Rust 2024 became stable in Rust 1.85.0.
- Rust release notes: https://doc.rust-lang.org/releases.html

Implementation must verify the actual Rust and FFprobe versions available in the development environment. Do not assume a local machine has FFprobe installed.
