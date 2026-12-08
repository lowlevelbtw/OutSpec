# Contributing to OutSpec

OutSpec aims to stay small, predictable, and dependable. Contributions that keep the codebase simple and well-tested are welcome.

## Workflow

1. **Inspect first:** Read the relevant specification documents under `docs/` and check existing issues or tests before editing.
2. **Keep changes small:** Solve one clear problem per pull request. Avoid speculative abstractions, extra dependencies, or unapproved scope expansion.
3. **Add tests:** Every new behavior or confirmed bug fix should include deterministic unit or integration tests that do not require network downloads or copyrighted media.
4. **Run local checks before opening a PR:**
   ```text
   cargo fmt --all -- --check
   cargo clippy --locked --all-targets --all-features -- -D warnings
   cargo test --locked --all-targets
   cargo build --locked --release
   ```
5. **Be honest in PR descriptions:** Report exact commands run, OS/Rust/FFprobe versions, and anything you could not test. Never claim a check passed unless you ran it.

## Engineering Guardrails

- Never invoke a shell to run FFprobe; pass discrete arguments via `std::process::Command`.
- Never mutate, rename, delete, upload, or re-encode input media.
- Do not panic on invalid user input or malformed FFprobe JSON.
- Do not repurpose existing stable finding codes or exit codes.
- Explain the purpose, MSRV compatibility, and license of any new direct dependency.
- Preserve the committed `Cargo.lock`; use `--locked` for reproducibility.
