# Project Origin and Provenance

## Purpose and Problem Statement

OutSpec was conceived to solve a recurring workflow problem for creators, editors, and media pipeline developers: media delivery specifications (containers, codecs, dimensions, frame rates, audio sample rates, channel counts, durations, and size limits) are commonly scattered across briefs, spreadsheets, export presets, and ad-hoc review messages. Checking exports manually is error-prone and produces vague rejection feedback.

OutSpec turns those requirements into version-controlled TOML delivery contracts and returns deterministic, actionable reports and automation-ready exit codes.

## Human-Led Direction and Governance

- **Creator and Maintainer:** `[OWNER CONFIRMATION REQUIRED: Display Name / GitHub Handle]`
- **Human-owned decisions:** Product vision, v0.1 scope boundaries, metadata-only honesty guarantees, technology selection (Rust, external FFprobe, strict TOML profiles), Apache-2.0 licensing, independent review workflow, and final release authority.
- **Working name notice:** **OutSpec** is a working name pending trademark, crates.io, and repository namespace clearance prior to public launch.

## Architecture and Scope History

The original project specification is preserved byte-for-byte under [`docs/specification/original-handoff/`](specification/original-handoff/). Key foundational decisions established before implementation:

1. Single Rust package (Edition 2024, initial MSRV target `1.85.0`, no workspace).
2. Read-only local operation using external `ffprobe` via discrete process arguments (no shell invocation, no media mutation, no network calls).
3. Strict, versioned TOML delivery profiles (`schema_version = 1`, unknown keys rejected).
4. Exact rational arithmetic for `avg_frame_rate` validation.
5. One shared report model rendered to Terminal, JSON (`schema_version = 1`), and Markdown with format-independent exit codes (`0`–`4`).
6. Initial development and verification target: Windows, with Linux and macOS support claimed only after verified builds and tests.

## Implementation and Review Workflow

- **Primary implementation:** Gemini drafted the v0.1.0 release-candidate source code, tests, documentation, and CI configuration in an isolated Linux workspace (without a Rust toolchain or GitHub access) under the owner's full v0.1 authorization.
- **Local verification:** The owner runs Cargo formatting, Clippy, unit/integration tests, release builds, and Windows FFprobe smoke tests on the target Windows machine.
- **Independent review and GitHub operations:** GPT-6 independently audits the delivered files and verification evidence before any GitHub commit, tag, or release is authorized.

## Release Provenance Plan

No public release has been tagged or published yet. When the project is transferred to its canonical GitHub repository and release infrastructure is ready:

- Official release tags are planned to be personally SSH-signed by the maintainer (`git tag -s`).
- External-integration commits will never be misrepresented as personally signed by the maintainer.
- Release artifacts are planned to include GitHub Actions build provenance attestations (`actions/attest-build-provenance`).

## Release History

| Version | Status | Notes |
|---|---|---|
| `0.1.0-rc1` | Unreleased (pending Windows build/test verification & independent review) | Initial v0.1 implementation package assembled from specification. |
