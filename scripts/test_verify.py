"""Run fast positive and negative checks without devices, credentials or network."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import release_assets as assets
import verify


class VerificationTests(unittest.TestCase):
    def test_changes(self):
        self.assertEqual(verify.select(["README.md"]), set())
        self.assertIn("android", verify.select(["apps/android/app/build.gradle.kts"]))
        self.assertIn("panel", verify.select(["apps/android/app/src/main/res/xml/locales_config.xml"]))
        self.assertIn("windows", verify.select(["crates/desktop/src/lib.rs"]))
        self.assertEqual(verify.select([".github/workflows/release.yml", "scripts/verify.py"]), set())
        self.assertEqual(verify.select(["scripts/new-packager.py"]), verify.ALL)

    def test_mixed_changes(self):
        self.assertEqual(verify.select(["docs/linux.md", ".github/workflows/ci.yml",
                                        "deploy/fnos/app/ui/app.js"]), {"rust", "fnos"})

    def test_panel_builds_its_agent(self):
        with patch.object(verify, "run") as run:
            verify.exercise({"panel"})
        self.assertEqual(run.call_args_list[0].args, ("cargo", "build", "--locked", "-p", "wakey-agent"))
        self.assertIn("WAKEY_TEST_AGENT", run.call_args.kwargs["env"])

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


if __name__ == "__main__":
    unittest.main()
