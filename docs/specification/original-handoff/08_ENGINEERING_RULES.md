# 08 — Engineering Rules for Implementation and Review

## Protect the repository first

- Inspect before modifying.
- Record the baseline and working-tree state.
- Preserve all user changes and unexplained files.
- Never run destructive cleanup/reset commands to make the repository look clean.
- Keep changes local to the current phase.

## Prefer a small complete design

- Build only what v0.1 requires.
- Choose direct data structures and functions before adding traits or generic frameworks.
- Add an abstraction only when it removes real duplication, makes a required boundary testable, or prevents a concrete class of defects.
- Do not build future plugin architecture, arbitrary rule engines, dynamic loading, databases, telemetry, or a GUI.
- Avoid premature async and concurrency.

## Reliability requirements

- Treat FFprobe output as external, partially optional data.
- Validate profile data before it reaches the validator.
- Keep validation deterministic.
- Use rational arithmetic for frame-rate comparisons.
- Preserve stream identity and order.
- Do not conflate missing metadata with zero or an empty string.
- Do not allow an unconfigured rule to create a failure.
- Do not silently skip a configured rule because metadata is unavailable.
- No panics for invalid user input or malformed FFprobe output.
- No shell command construction.
- Never mutate the input media.

## Code quality

- Keep functions cohesive and names explicit.
- Avoid deeply nested control flow where early returns clarify errors.
- Use typed errors where they add useful context.
- Avoid broad `unwrap()`/`expect()` on external or user-controlled data.
- Do not hide errors with blanket defaults.
- Document non-obvious behavior, especially profile matching and FFprobe metadata semantics.
- Add a regression test for every confirmed bug.

## Dependencies

- Explain the purpose of each direct dependency.
- Check dependency MSRV and license.
- Avoid duplicate crates that solve the same problem.
- Do not add a large dependency to save a few lines unless it is justified by safety or correctness.

## Verification and reporting

For every task, distinguish:

- **Verified:** supported by an actual command, test, inspection, or reproducible result.
- **Implemented but unverified:** code exists but evidence is missing.
- **Not implemented:** requirement has not been built.
- **Blocked:** a concrete environment or design issue prevents progress.

Never call a task complete based only on a code review or on the fact that code was generated. Run the relevant tests. Report exact commands and outcomes. Do not fabricate output.

## Reviewer checklist

The reviewer should inspect:

- Actual diff and changed-file list.
- Requirements covered by the diff.
- Error handling for invalid/missing external data.
- Tests for normal, boundary, and failure cases.
- Windows path and child-process behavior.
- Stable finding codes, report schema, and exit-code mapping.
- Any new dependency and its justification/MSRV/license.
- Scope creep and unnecessary abstractions.
- README claims versus implemented and tested behavior.

Classify review findings as:

- **Blocker:** correctness, data loss, security, broken build, or contract violation.
- **Major:** important requirement or edge case missing.
- **Minor:** maintainability or clarity issue with limited impact.
- **Suggestion:** optional improvement, not a release blocker.

Do not demand cosmetic rewrites when the implementation is correct and clear. Do not rubber-stamp actual defects.
