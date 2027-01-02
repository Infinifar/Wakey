"""Synchronize only an existing, ignored CodeGraph database for this checkout."""
import os
from pathlib import Path
import shutil
import subprocess
import sys

root = Path(__file__).resolve().parents[1]
directory = root / ".codegraph"
db = directory / "codegraph.db"
if directory.is_symlink() or db.is_symlink():
    sys.exit("Refusing a linked index. Use Git search.")
if not db.is_file() or not shutil.which("codegraph"):
    sys.exit("No local CodeGraph index or executable. Use Git search.")
if db.stat().st_nlink != 1 or subprocess.run(
        ["git", "check-ignore", "-q", ".codegraph/codegraph.db"], cwd=root).returncode:
    sys.exit("Expected a private, ignored database. Use Git search.")
if Path(subprocess.check_output(["git", "rev-parse", "--show-toplevel"], cwd=root,
                                text=True).strip()).resolve() != root:
    sys.exit("Unexpected Git root.")
env = dict(os.environ, CODEGRAPH_TELEMETRY="0", CODEGRAPH_NO_UPDATE_CHECK="1",
           CODEGRAPH_NO_PROMPT_HOOK="1", CODEGRAPH_DIR=".codegraph", DO_NOT_TRACK="1")
subprocess.run(["codegraph", "sync", str(root)], cwd=root, env=env, check=True, timeout=180)
