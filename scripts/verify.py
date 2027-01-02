"""Local and CI checks. Never signs, publishes or accesses a live device."""
import argparse
import ast
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

import release_assets as assets

ROOT = Path(__file__).resolve().parents[1]
PY = sys.executable
ALL = {"rust", "windows", "mac", "panel", "android", "fnos", "router"}


def run(*cmd, env=None):
    print("+", *cmd, flush=True)
    subprocess.run(cmd, cwd=ROOT, check=True, env=env)


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True)


def changed(base=None):
    revision = "HEAD" if not base else git("merge-base", "HEAD", base).strip()
    modified = git("diff", "--no-renames", "--name-only", "-z", revision, "--")
    new = git("ls-files", "--others", "--exclude-standard", "-z")
    return set((modified + new).split("\0")) - {""}


def select(paths):
    checks = set()
    for name in paths:
        if name.endswith(".md") or name.startswith("docs/"):
            if name.endswith("launcher.png"):
                checks.update(ALL)
            continue
        if name.startswith((".github/", ".agents/")) or name in {
            "scripts/verify.py", "scripts/test_verify.py", "scripts/release_assets.py",
        }:
            continue
        if name.startswith("apps/android/"):
            checks.add("android")
            if "/res/" in name:
                checks.add("panel")
        elif name.startswith(("apps/linux/", "deploy/linux/")):
            checks.update(("rust", "panel"))
        elif name.startswith("apps/windows/"):
            checks.add("windows")
        elif name.startswith("apps/macos/"):
            checks.add("mac")
        elif name.startswith("deploy/fnos/"):
            checks.update(("fnos", "rust"))
        elif name.startswith("deploy/openwrt/"):
            checks.update(("router", "rust"))
        elif name.startswith(("crates/", "Cargo.")):
            checks.update(ALL - {"android"})
        else:
            checks.update(ALL)
    return checks


def quick(base=None):
    revision = git("merge-base", "HEAD", base).strip() if base else "HEAD"
    run("git", "diff", "--check", revision, "--")
    assets.version()
    for name in git("ls-files", "--cached", "--others", "--exclude-standard", "-z").split("\0"):
        if not name or not (ROOT / name).is_file():
            continue
        if name.endswith(".py"):
            ast.parse((ROOT / name).read_text(), filename=name)
        if name.endswith(".sh"):
            run("bash", "-n", name)
        if name.startswith(".github/workflows/") and name.endswith((".yaml", ".yml")):
            for line in (ROOT / name).read_text().splitlines():
                match = re.match(r"\s*(?:- )?uses:\s+(\S+)", line)
                if match and not (match[1].startswith("./") or re.fullmatch(r"[\w./-]+@[0-9a-f]{40}", match[1])):
                    raise ValueError(f"Pin external action in {name}: {match[1]}")
    run(PY, "-B", "scripts/test_verify.py")
    run(PY, "-B", "scripts/check-locales.py")
    run("node", "scripts/launcher-icon.mjs", "--check")
    run("node", "--check", "deploy/fnos/app/ui/app.js")
    run("node", "--check", "deploy/openwrt/wakey/files/wakey.js")
    run("sh", "-n", "deploy/openwrt/wakey/files/wakey.init")
    if shutil.which("actionlint"):
        run("actionlint", "-shellcheck=", "-pyflakes=")
    else:
        print("actionlint not installed locally. CI runs it separately.")


def exercise(checks):
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "debug"
    bridge, agent = (str(target / name) for name in ("wakey-bridge", "wakey-agent"))
    if "rust" in checks:
        run("cargo", "fmt", "--all", "--check")
        run("cargo", "clippy", "--workspace", "--all-targets", "--all-features",
            "--locked", "--", "-D", "warnings")
        run("cargo", "test", "--workspace", "--all-features", "--locked")
        run("cargo", "build", "--locked", "--features", "mcp")
        run(PY, "scripts/smoke.py", bridge)
        run(PY, "scripts/setup_smoke.py", bridge, agent)
        run(PY, "scripts/control_smoke.py", bridge, agent)
        run(PY, "scripts/mcp_smoke.py", bridge)
    if "panel" in checks:
        if "rust" not in checks:
            run("cargo", "build", "--locked", "-p", "wakey-agent")
        run(PY, "scripts/panel_smoke.py", env=dict(os.environ, WAKEY_TEST_AGENT=agent))
    if "fnos" in checks:
        run(PY, "scripts/fnos_ui_smoke.py")
    if "router" in checks:
        run("jq", "-e", ".", *sorted(ROOT.glob("deploy/openwrt/wakey/files/*.json")))
    if "windows" in checks:
        manifest = "apps/windows/Cargo.toml"
        run("cargo", "fmt", "--manifest-path", manifest, "--all", "--check")
        run("cargo", "test", "--locked", "--manifest-path", manifest, "--features", "installer")
    if "mac" in checks:
        run("cargo", "fmt", "--manifest-path", "apps/macos/native/Cargo.toml", "--all", "--check")
        print("Native SwiftUI and Windows installer validation requires the platform CI jobs.")
    if "android" in checks:
        run("bash", "apps/android/gradlew", "-p", "apps/android", "--no-daemon",
            "testDebugUnitTest", "lintDebug", "assembleDebug")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--changed", action="store_true", help="Quick checks and affected suites (default)")
    group.add_argument("--quick", action="store_true", help="Run the checks that need no platform SDK")
    group.add_argument("--full", action="store_true", help="Run all local suites")
    group.add_argument("--release", action="store_true", help="Verify existing release files offline")
    parser.add_argument("--base", help="Compare from the merge base with this revision")
    parser.add_argument("--assets", type=Path, default=ROOT / "target/packages")
    parser.add_argument("--source", help="Expected full release commit (default HEAD)")
    args = parser.parse_args()
    if args.release:
        assets.verify(args.assets.resolve(), args.source or git("rev-parse", "HEAD").strip())
    else:
        quick(args.base)
        if not args.quick:
            checks = ALL if args.full else select(changed(args.base))
            print("Affected suites:", sorted(checks), flush=True)
            exercise(checks)
    print("Wakey verification passed", flush=True)


if __name__ == "__main__":
    if not __debug__ or os.environ.get("PYTHONOPTIMIZE"):
        sys.exit("Python assertions must be enabled for verification.")
    try:
        main()
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        sys.exit(f"Verification failed: {error}")
