# Gemini Prompt — Phase 1: Crate Foundation and Profile Model

Use this only after the owner has reviewed the reconnaissance report and approved implementation.

```text
Implement ONLY Phase 1 of OutSpec: the minimal Rust crate foundation and strict TOML delivery-profile model.

Before editing, re-check the current branch, git status, and relevant files. Preserve all existing work. Read GEMINI_START_HERE.md and the numbered specifications, especially 02, 03, 04, 06, and 08.

SCOPE
- Establish or adapt the Rust 2024 package without overwriting existing files.
- Keep the crate structure minimal and testable.
- Implement profile loading, schema_version validation, strict unknown-key rejection, and semantic validation exactly as specified in 03_PROFILE_FORMAT.md.
- Add the example profile at profiles/example-1080p.toml if it does not already exist.
- Add focused unit/integration tests for valid profiles, missing/unsupported schema version, unknown keys, invalid values, invalid rationals, inconsistent duration bounds, and empty profiles.
- Add only dependencies that are necessary and compatible with the declared MSRV. Explain every non-obvious dependency.

DO NOT
- Implement FFprobe execution or metadata parsing.
- Implement the media validator or report renderers.
- Add GUI, network access, database, async runtime, plugin system, batch mode, or speculative abstractions.
- Modify input media or run destructive Git commands.
- Create `.gitignore` or spend time on it.
- Commit or push.

ACCEPTANCE
- Valid example TOML parses into a validated profile.
- Unknown keys and unsupported schema versions fail clearly.
- Semantically invalid values fail before validation begins.
- Frame-rate profile values are parsed/validated as positive rationals without float rounding.
- No panic on malformed TOML or invalid user values.
- Run cargo fmt -- --check, cargo clippy --all-targets --all-features -- -D warnings, and cargo test --all-targets. If any command cannot run, state why; do not claim success.

OUTPUT
Return exact changed files, design decisions, dependency justifications, commands and actual results, acceptance criteria status, and known issues. Stop after Phase 1. Do not begin Phase 2 without owner direction.
```
