# Changelog

All notable changes to OutSpec are documented in this file.

## [Unreleased] — v0.1.0 Release Candidate

**Verification status (2026-12-08):** On `main`, GitHub Actions passes formatting, Clippy, tests, and release builds on Windows stable, Ubuntu stable, and Ubuntu Rust 1.85.0. The macOS stable job is queued and has not completed. Automated tests use controlled process fixtures and FFprobe JSON fixtures; a real-media smoke test with an installed FFprobe remains to be run before a stable release. No release tag or binary assets have been published.

### Implemented (Windows/Linux CI verified; macOS pending)

- Strict, versioned TOML delivery profile loader (`schema_version = 1`, `deny_unknown_fields`, semantic validation, exact GCD-reduced positive rational frame rates).
- Read-only FFprobe process adapter using discrete `std::process::Command` arguments (no shell interpolation), concurrent bounded stdout/stderr draining, 30-second execution timeout with child termination/reaping, and defensive JSON normalization.
- Deterministic media validation engine covering file container tokens, inclusive min/max duration bounds, local file size limit, and per-stream video/audio constraints across all streams of each configured type.
- All 14 stable v0.1 finding codes (`FILE_*`, `VIDEO_*`, `AUDIO_*`, `METADATA_UNAVAILABLE`) with expected/actual values and actionable remediation hints.
- Shared `ValidationReport` model rendered to ANSI-free Terminal, versioned JSON (`schema_version = 1`), and Markdown.
- Safe `--output` handling that refuses to overwrite existing files or collide with input media / profile paths.
- Format-independent process exit codes (`0` through `4`).
- Unit and integration test suites (`profile_tests`, `probe_tests`, `validation_tests`, `report_tests`, `cli_tests`), technical documentation, provenance documents, and GitHub Actions CI workflow.
