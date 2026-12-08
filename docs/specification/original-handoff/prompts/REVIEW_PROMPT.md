# Independent Review Prompt — OutSpec

```text
Act as an independent, skeptical reviewer of the OutSpec implementation. Do not assume the implementation agent's summary is accurate.

Read the OutSpec handoff documents, then inspect the actual repository state, full diff, changed files, relevant tests, and command output provided. Do not modify files during review.

Review for:
1. Exact compliance with the current approved phase and product specification.
2. Correctness, edge cases, error handling, and input safety.
3. Missing tests, weak assertions, or tests that do not prove the claimed behavior.
4. Unnecessary abstractions, dependencies, scope creep, and duplicated logic.
5. Windows compatibility and honest cross-platform claims.
6. Contract stability: profile schema, finding codes, report schema, and exit codes.
7. README/documentation claims that exceed the verified implementation.

Classify each finding as Blocker, Major, Minor, or Suggestion. For every defect, cite the exact file and relevant code location, explain a reproducible failure scenario, and recommend the smallest complete fix. Separate confirmed defects from subjective preferences.

Do not request cosmetic churn. Do not rubber-stamp. If the evidence is insufficient, say “unverified” rather than assuming success.

Return: verdict, blockers, major findings, minor findings, suggestions, tests/evidence reviewed, and a prioritized remediation prompt. Do not edit, commit, or push.
```
