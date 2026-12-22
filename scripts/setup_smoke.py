"""Check first-run setup without touching the user's configuration or starting services."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile


def main(bridge, agent):
    with tempfile.TemporaryDirectory() as work:
        root = Path(work)

        def run(binary, answers, success=True):
            result = subprocess.run([binary, "--setup"], cwd=root, input=answers.encode(),
                                    capture_output=True, timeout=10)
            assert (result.returncode == 0) == success, result.stderr
            return result.stdout + result.stderr

        run(bridge, "bad id\nbad\n\n\n", False)
        run(agent, "desk\n0.0.0.0\n", False)
        assert not list(root.iterdir())
        logs = run(bridge, "\n02-AB-CD-EF-01-23\n\n192.168.1.20:8788\n")
        logs += run(agent, "\n192.168.1.20\n")
        snapshot = {p.name: p.read_bytes() for p in root.iterdir()}
        device, = json.loads(snapshot["devices.json"])
        settings = json.loads(snapshot["agent.json"])
        assert device["id"] == settings["id"] == "desk"
        assert device["control"] == settings["listen"] == "192.168.1.20:8788"
        assert settings["allow"] == ["lock"]
        assert snapshot["bridge.token"] != snapshot["control.key"]
        logs += run(bridge, "") + run(agent, "")
        for name in ("bridge.token", "control.key"):
            secret = snapshot[name].strip()
            assert re.fullmatch(rb"[a-f0-9]{64}", secret) and secret not in logs
        assert snapshot == {p.name: p.read_bytes() for p in root.iterdir()}
        subprocess.run([bridge, "--check-config"], cwd=root, check=True, timeout=10)
        if os.name == "nt":
            # Exercise the menu from a different working directory without enabling power actions.
            launcher = bridge.with_name("Start-Wakey.bat")
            result = subprocess.run(["cmd", "/d", "/c", str(launcher)], cwd=root,
                                    input=b"0", capture_output=True, timeout=15)
            assert result.returncode == 0 and b"Select" in result.stdout, result
        print("OK: first-run setup, defaults, secret handling, repeat startup")


if __name__ == "__main__":
    main(*(Path(p).resolve() for p in sys.argv[1:]))
