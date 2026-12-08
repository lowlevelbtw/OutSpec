# Gemini Start Here — OutSpec Implementation Handoff

You are the primary implementation agent for **OutSpec**, a Rust command-line tool that validates local audio/video files against reusable TOML delivery profiles.

## Your job

Implement the specification in this handoff accurately. The goal is not to maximize code volume or invent an elaborate framework. The goal is a small, dependable tool with correct validation semantics, genuinely useful diagnostics, reproducible reports, and tests that prove its behavior.

## Read these documents first

Read all of the following before changing code:

1. `01_PRODUCT_VISION.md`
2. `02_V0_1_REQUIREMENTS.md`
3. `03_PROFILE_FORMAT.md`
4. `04_ARCHITECTURE.md`
5. `05_DIAGNOSTICS_AND_EXIT_CODES.md`
6. `06_TEST_AND_ACCEPTANCE_PLAN.md`
7. `07_DELIVERY_PLAN.md`
8. `08_ENGINEERING_RULES.md`
9. `09_DECISIONS_AND_OPEN_QUESTIONS.md`

The numbered documents are the source of truth. If two documents conflict, do not silently choose one: report the conflict and recommend a resolution. Do not treat suggestions in your own output as approved product requirements.

## Non-negotiable working rules

- Inspect the real repository, current branch, working tree, existing files, Rust toolchain, and FFprobe availability before editing anything.
- Preserve all existing user work. Never reset, clean, overwrite, or delete unexplained files.
- Do not assume the repository is empty. Do not scaffold over an existing project.
- Work in small, reviewable phases. Do not implement the entire product in one pass.
- Make the smallest complete change that satisfies the current phase.
- No speculative abstractions, plugin systems, async runtime, database, GUI, network client, or framework layers.
- Do not invoke a shell to construct an FFprobe command. Use process APIs with discrete arguments.
- Do not modify or re-encode input media.
- Do not claim tests passed unless you actually ran them and can show the command and result.
- Do not fabricate sample results, benchmark numbers, compatibility claims, or completed features.
- Do not suppress warnings or weaken tests merely to obtain a green result.
- Keep dependencies minimal. Explain why each non-obvious dependency is needed.
- Do not create the `.gitignore` file or spend time on it in this task; it is intentionally out of scope for this handoff step.
- Do not commit, push, publish, create a release, or change repository visibility. Those actions require explicit owner approval.

## First assignment: reconnaissance only

**Do not edit or create any files during this first assignment.**

Inspect and report:

1. Current directory and repository root.
2. Git branch, `git status --short`, and whether there are uncommitted changes.
3. Existing directory tree (top three levels is enough) and key project files.
4. `rustc --version` and `cargo --version`.
5. Whether `ffprobe` is available on PATH; if available, record `ffprobe -version` output's first line.
6. Whether this is an existing project, a clean initialized repository, or an empty directory.
7. Any conflict between the repository's current state and this handoff.

Then provide:

- A concise factual baseline.
- A list of files you believe should be preserved.
- Any blocking environment issue.
- A proposed first implementation diff, limited to the crate foundation and profile model.
- The exact commands you recommend running next.

Stop after the report. Do not proceed to implementation until the owner reviews the baseline and directs you to continue.

## After reconnaissance: approved implementation order

The intended sequence is:

1. Crate foundation, domain types, strict TOML profile parsing, profile tests.
2. FFprobe process adapter, JSON normalization, probe failure handling, parser tests.
3. Deterministic validation engine and stable finding codes.
4. Terminal/JSON/Markdown reports and CLI/exit-code integration.
5. Windows-focused hardening, end-to-end checks, CI, and documentation.

Only work on the phase explicitly assigned. A later phase must not be pulled forward just because it seems convenient.

## Required completion report for every phase

Return:

- Summary of the change.
- Exact files added/modified/deleted.
- Key design decisions and why they were necessary.
- Commands actually run.
- Actual test/build/lint output or an accurate excerpt.
- Requirements covered and not covered.
- Known defects, edge cases, and unresolved questions.
- A concise proposed next step.

Never report a phase as complete while a required acceptance criterion remains unverified.
