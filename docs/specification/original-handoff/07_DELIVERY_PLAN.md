# 07 — Delivery Plan

## Timebox

Target effort: 12 focused hours across four sessions, approximately three hours per session. This is a planning constraint, not permission to skip tests or ship known defects. If evidence shows the target is unrealistic, report what remains rather than pretending the work is complete.

## Phase 0 — Repository reconnaissance

**Output:** verified baseline report; no files changed.

- Inspect repository and working tree.
- Record Rust/Cargo and FFprobe availability.
- Identify existing work and conflicts.
- Propose the first minimal diff.

## Day 1 — Foundation and profile contract

**Goal:** a clean Rust package foundation and a tested, strict profile model.

- Establish or preserve the existing package structure.
- Confirm edition/MSRV and dependency plan.
- Define normalized data and typed errors only as required by the current phase.
- Implement TOML deserialization and semantic validation.
- Add the example profile and profile tests.

**Exit gate:** valid profiles parse; malformed, unknown-key, unsupported-version, and invalid-value profiles fail with useful errors. No FFprobe integration yet unless the profile work is already complete and reviewed.

## Day 2 — FFprobe adapter

**Goal:** reliably inspect a local file and normalize the relevant metadata.

- Implement executable discovery and invocation.
- Request JSON format and stream metadata.
- Handle timeout, non-zero exit, stderr, malformed JSON, and missing fields.
- Normalize file/container and stream data.
- Add parser and process-boundary tests.

**Exit gate:** representative FFprobe JSON becomes the correct normalized model; missing optional data does not crash the program; process failures are distinguishable.

## Day 3 — Validation and reports

**Goal:** the actual product workflow works end to end.

- Implement deterministic file/video/audio rule evaluation.
- Add rational frame-rate comparison.
- Add stable finding codes and remediation hints.
- Build a shared report model.
- Render terminal, JSON, and Markdown.
- Wire CLI arguments and exit codes.

**Exit gate:** synthetic pass/fail cases produce correct reports and exit codes for all output formats.

## Day 4 — Hardening and release readiness

**Goal:** prove the product is dependable enough for a first public candidate.

- Exercise Windows paths, executable discovery, and real local sample files.
- Add edge-case and regression tests from observed defects.
- Run format, Clippy, tests, and release build.
- Add/verify concise user documentation and profile examples.
- Add basic CI only if the core acceptance gates are already sound.
- Prepare a release checklist and known-limitations section.

**Exit gate:** acceptance criteria pass; no unreported defects; no unsupported claims; public release remains owner-approved.

## Work discipline

- One implementation agent writes at a time.
- GPT/reviewer role independently reviews the actual diff and evidence; it does not assume Gemini's claims are true.
- Do not ask Gemini to rewrite the entire project for a localized bug.
- Do not combine unrelated cleanup with feature work.
- Keep commits small and milestone-based after review and explicit owner approval.
- If a phase fails twice without meaningful progress, stop and reassess the design instead of looping indefinitely.

## Proposed commit milestones (not automatic)

1. `docs: establish OutSpec project specification`
2. `feat: add strict delivery profile model`
3. `feat: inspect media with ffprobe`
4. `feat: validate media delivery profiles`
5. `feat: add structured validation reports`
6. `test: harden cross-platform media validation`
7. `release: prepare v0.1.0`

Use only the commits that correspond to real reviewed changes. Do not create empty or misleading commits.
