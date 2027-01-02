---
name: wakey-verify
description: Validate Wakey code, UI, package or documentation changes before handoff or an authorized push. No real devices, signing or publication.
---

1. Inspect the base SHA, worktree and untracked files. Define a positive case, a rejection case and any state that must survive the change.
2. Run `python3 scripts/verify.py --changed` at the repository root. Supply `--base <sha>` when comparing committed changes. Run `--full` for shared contracts or workflow changes on a provisioned Linux host.
3. Use the tests in docs/development.md for platform-specific work. UI changes also need rendered evidence. Only use loopback, dry-run and synthetic credentials.
4. Reproduce failures, fix the smallest cause, then repeat the failed check and the affected suite. Use wakey-ci-repair for remote failures. Review the final diff for removed coverage, secrets and unrelated edits.
5. Report the checked SHA, actual results, missing platforms and residual risks separately. Confirm remote tree equality after an authorized push. Never equate a queued run with success.
