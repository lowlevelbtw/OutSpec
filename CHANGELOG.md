# Changelog

All notable changes to OutSpec are documented in this file.

## [Unreleased] — v0.1.0 Release Candidate

**Verification status:** Implementation package assembled; Cargo build, Clippy, test execution, and Windows smoke testing are **pending** on the owner's Windows machine. Not yet released or tagged.

### Implemented (Pending Runtime/Build Verification)

- Strict, versioned TOML delivery profile loader (`schema_version = 1`, `deny_unknown_fields`, semantic validation, exact GCD-reduced positive rational frame rates).
- Read-only FFprobe process adapter using discrete `std::process::Command` arguments (no shell interpolation), concurrent bounded stdout/stderr draining, 30-second execution timeout with child termination/reaping, and defensive JSON normalization.
- Deterministic media validation engine covering file container tokens, inclusive min/max duration bounds, local file size limit, and per-stream video/audio constraints across all streams of each configured type.
- All 14 stable v0.1 finding codes (`FILE_*`, `VIDEO_*`, `AUDIO_*`, `METADATA_UNAVAILABLE`) with expected/actual values and actionable remediation hints.
- Shared `ValidationReport` model rendered to ANSI-free Terminal, versioned JSON (`schema_version = 1`), and Markdown.
- Safe `--output` handling that refuses to overwrite existing files or collide with input media / profile paths.
- Format-independent process exit codes (`0` through `4`).
- Unit and integration test suites (`profile_tests`, `probe_tests`, `validation_tests`, `report_tests`, `cli_tests`), technical documentation, provenance documents, and GitHub Actions CI workflow.
