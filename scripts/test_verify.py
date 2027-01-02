"""Run fast positive and negative checks without devices, credentials or network."""
from pathlib import Path
import json
import tempfile
import unittest
import os
from unittest.mock import patch

import ci_retry
import release_assets as assets
import verify


class VerificationTests(unittest.TestCase):
    def test_changes(self):
        self.assertEqual(verify.select(["README.md"]), set())
        self.assertIn("android", verify.select(["apps/android/app/build.gradle.kts"]))
        self.assertIn("panel", verify.select(["apps/android/app/src/main/res/xml/locales_config.xml"]))
        self.assertIn("windows", verify.select(["crates/desktop/src/lib.rs"]))
        self.assertEqual(verify.select([".github/workflows/release.yml"]), verify.ALL)

    def test_release_inventory(self):
        files = assets.inventory("3.2.1")
        self.assertIn("Wakey-3.2.1-release.apk", files)
        for arch in ("amd64", "arm64"):
            self.assertIn(f"wakey-fnos-{arch}-3.2.1.fpk", files)
            self.assertIn(f"Wakey-3.2.1-docker-linux-{arch}.tar.gz", files)

    def test_missing_asset(self):
        with tempfile.TemporaryDirectory() as folder:
            with self.assertRaisesRegex(ValueError, "Missing"):
                assets.verify(Path(folder), "f" * 40)

    def test_corrupt_sums(self):
        data = "a" * 64 + "  ./app.apk\n"
        self.assertEqual(assets.hashes(data), {"app.apk": "a" * 64})
        for bad in ("invalid", data * 2, data + data.replace("./", "")):
            with self.assertRaises(ValueError):
                assets.hashes(bad)

    def test_version_code_requires_increase(self):
        _, build = assets.version()
        with patch.object(assets, "output", return_value=f"versionCode = {build}"):
            with self.assertRaisesRegex(ValueError, "must increase"):
                assets.version("v1.2.3")

    def test_architecture(self):
        arm = b"\x7fELF\x02\x01" + bytes(12) + b"\xb7\x00"
        assets.check_elf(arm, True)
        with self.assertRaises(ValueError):
            assets.check_elf(arm, False)

    def test_retry_eligibility(self):
        run = dict(path=".github/workflows/ci.yml", event="push", head_branch="main",
                   head_repository={"full_name": ci_retry.REPO}, head_sha="a", run_attempt=2,
                   conclusion="failure")
        self.assertTrue(ci_retry.eligible(run, "a"))
        self.assertFalse(ci_retry.eligible(run, "b"))
        for difference in (dict(path=".github/workflows/release.yml"), dict(event="pull_request"),
                           dict(head_repository={"full_name": "fork/Wakey"}), dict(run_attempt=3),
                           dict(head_branch="feature"), dict(conclusion="success")):
            self.assertFalse(ci_retry.eligible(run | difference, "a"))

    def test_retry_only_one_job_and_recheck_head(self):
        run = dict(path=".github/workflows/ci.yml", event="push", head_branch="main", id=12,
                   head_repository={"full_name": ci_retry.REPO}, head_sha="a", run_attempt=1,
                   conclusion="failure")
        jobs = {"jobs": [{"id": i, "conclusion": "cancelled", "steps": []} for i in (45, 46)]}
        notes = [{"message": "job was not acquired by Runner"}]
        with tempfile.TemporaryDirectory() as work:
            event = Path(work) / "event.json"
            event.write_text(json.dumps({"workflow_run": run}))
            for head in ("a", "newer"):
                calls = [{"sha": "a"}, jobs, notes, run, {"sha": head}]
                with patch.dict(os.environ, GITHUB_EVENT_PATH=str(event)), \
                     patch.object(ci_retry, "api", side_effect=calls), \
                     patch.object(ci_retry.subprocess, "run") as post:
                    with patch("builtins.print"):
                        ci_retry.main()
                    if head == "a":
                        post.assert_called_once_with(["gh", "api", "--method", "POST",
                                                      "repos/Infinifar/Wakey/actions/jobs/45/rerun"], check=True)
                    else:
                        post.assert_not_called()

    def test_transient(self):
        job = {"conclusion": "cancelled", "steps": []}
        reason = [{"message": "The job was not acquired by Runner of type hosted even after multiple attempts"}]
        self.assertTrue(ci_retry.transient(job, reason))
        self.assertFalse(ci_retry.transient(job, []))
        self.assertFalse(ci_retry.transient(job | {"steps": [1]}, reason))
        self.assertFalse(ci_retry.transient({"conclusion": "failure"}, [{"message": "test failed"}]))


if __name__ == "__main__":
    unittest.main()
