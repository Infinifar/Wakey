---
name: wakey-release
description: Explicitly requested Wakey cross-platform release preparation, artifact validation and publication. Never infer permission from an ordinary push.
---

1. Identify the requested version, action (build, draft or publish), Infinifar identity, clean main SHA and authorized destination. A build grants no permission to sign. Do not create releases, tags, or external AUR updates without explicit authorization.
2. Check docs/development.md, current release, package versions and increasing Android versionCode. Verify required environments, independent review of sensitive changes and green CI on the source commit. Resolve discrepancies before signing.
3. Use the manual release workflow on the verified main commit. Recheck the actual run SHA. Monitor every required architecture. Never replace a skipped or failed native probe with a cross-build. Do not retry signing or external writes blindly.
4. Verify the artifact manifest, checksums and signer identities with scripts/verify.py --release. Confirm the draft or published status and the commit, download and reverify published assets. Never clobber an existing tag, asset or release. Keep historical releases. AUR submission has a separate manual workflow.
5. Report the final URL, SHA, signatures, validation results and limitations. Keep key material out of the workspace and logs.
