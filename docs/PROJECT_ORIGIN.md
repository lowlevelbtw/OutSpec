# Project Origin and Provenance

## Purpose and Problem Statement

OutSpec addresses a recurring workflow problem for creators, editors, and media pipeline developers: delivery requirements (containers, codecs, dimensions, frame rates, audio sample rates, channel counts, durations, and size limits) are often scattered across briefs, spreadsheets, export presets, and review messages. Checking exports manually is error-prone and produces inconsistent rejection feedback.

OutSpec turns those requirements into version-controlled TOML delivery contracts and returns deterministic reports with automation-ready exit codes.

## Human-Led Direction and Governance

- **Creator and maintainer:** `@lowlevelbtw` (GitHub repository owner; no legal name is stated here).
- **Human-owned decisions:** Product vision, v0.1 scope boundaries, metadata-only honesty guarantees, Rust/FFprobe/TOML technology choices, Apache-2.0 project licensing, and final release authority.
- **Working name notice:** **OutSpec** remains provisional pending trademark and namespace checks before a stable public launch.

## Architecture and Scope History

The original handoff specification is preserved in the [historical repository snapshot](https://github.com/lowlevelbtw/OutSpec/tree/6d84f442f06510b7599aa5869e2ed2f02f8bcd015d1f66f8cd0ae5f5c7b9270b/docs/specification/original-handoff). The working tree contains the maintained documentation and implementation; historical planning files and prompts remain available through Git history. Its foundational decisions were:

1. One Rust package (Edition 2024, initial MSRV 1.85.0; no workspace).
2. Local, read-only operation using external `ffprobe` through discrete process arguments; no shell interpolation, media mutation, upload, or network dependency.
3. Strict, versioned TOML delivery profiles (`schema_version = 1`) with unknown-key rejection.
4. Exact rational arithmetic for average frame-rate comparisons.
5. One report model rendered as terminal text, JSON schema v1, and Markdown, with format-independent exit codes (`0`–`4`).
6. Windows/Linux/macOS support must be claimed only where the relevant build and test evidence exists.

## Implementation and Review

- **Initial implementation:** Gemini drafted the Rust source, tests, documentation, and CI workflow from the owner's specification.
- **Technical review and repository operations:** GPT-6 inspected the source and GitHub state, identified verification gaps, and performed repository changes under the owner's authorization.
- **Verification standard:** A CI run is evidence only for the exact commit and checks it executed. Synthetic-media tests do not substitute for testing customer media or every target operating system.

## Current Publication State

The v0.1.0-rc1 source candidate is committed to the public `main` branch. It is not yet a published GitHub Release. The release workflow builds platform archives, produces SHA-256 checksums and artifact attestations, and creates a draft release for owner review. A draft is not a public release.

## Release History

| Version | Status | Notes |
|---|---|---|
| `0.1.0-rc1` | Source candidate on `main`; no GitHub Release tag or binary assets | Initial v0.1 implementation package assembled from the original handoff specification. |
