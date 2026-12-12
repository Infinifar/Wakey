"""Run production bridge and companion over loopback. Never enable OS actions."""
from contextlib import contextmanager
import http.client
import json
import os
from pathlib import Path
import secrets
import socket
import subprocess
import sys
import tempfile


@contextmanager
def started(command, cwd, extra):
    env = {k: v for k, v in os.environ.items() if not k.startswith("WAKEY_")}
    proc = subprocess.Popen(command, cwd=cwd, env={**env, **extra},
                            stderr=subprocess.PIPE, text=True)
    try:
        line = proc.stderr.readline()
        assert "listening on " in line, line
        yield proc, line
    finally:
        proc.kill()
        proc.wait(timeout=5)


def exercise(work, bridge, agent, action):
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        endpoint = "127.0.0.1:%d" % sock.getsockname()[1]
    token, key = secrets.token_hex(32), secrets.token_hex(32)
    (work / "bridge.token").write_text(token)
    (work / "control.key").write_text(key)
    (work / "agent.json").write_text(json.dumps({"id": "desk", "listen": endpoint, "allow": [action]}))
    device = {"mac": "02:ab:cd:ef:01:23", "destination": "127.0.0.1:10009"}
    devices = [dict(device, id="disabled")] + [
        dict(device, id=name, control=endpoint) for name in ["desk", "wrong-id"]]
    (work / "devices.json").write_text(json.dumps(devices))

    with started([agent, "--dry-run"], work, {}) as (proc, greeting), \
            started([bridge], work, {"WAKEY_LISTEN": "127.0.0.1:0"}) as (_, line):
        assert "dry run: true" in greeting
        port = int(line.split(":")[1].split()[0])

        def post(name, verb, body, authorized=True):
            conn = http.client.HTTPConnection("127.0.0.1", port, timeout=8)
            try:
                headers = {"Authorization": "Bearer " + token} if authorized else {}
                conn.request("POST", f"/v1/devices/{name}/power/{verb}", body, headers)
                return conn.getresponse().status
            finally:
                conn.close()

        assert post("desk", action, key, False) == 401
        assert post("disabled", action, key) == 403
        assert post("unknown", action, key) == 404
        assert post("desk", "other", key) == 400
        assert post("desk", action, "") == 403
        assert post("desk", action, key + "1") == 413
        assert post("wrong-id", action, key) == 502
        assert post("desk", action, key) == 200
        assert post("desk", action, key) == 429
        assert "DRY RUN: " + action.capitalize() in proc.stderr.readline()

    # Use a new bridge to test allowed actions and key authentication independently of cooldowns.
    with started([agent, "--dry-run"], work, {}) as (_, greeting), \
            started([bridge], work, {"WAKEY_LISTEN": "127.0.0.1:0"}) as (_, line):
        assert "dry run: true" in greeting
        port = int(line.split(":")[1].split()[0])
        if action == "lock":
            assert post("desk", action, secrets.token_hex(32)) == 502
        else:
            assert post("desk", "lock", key) == 403


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        for name in ("shutdown", "restart", "sleep", "lock"):
            exercise(Path(tmp), Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), name)
            print(name, "dry-run passed")
