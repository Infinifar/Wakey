"""Exercise our own fnpack output on a Linux runner with the matching CPU."""
import http.client
import json
import os
from pathlib import Path
import secrets
import socket
import struct
import subprocess
import sys
import tarfile
import tempfile


def exercise(root, package, udp):
    app, etc, var = (root / d for d in ["target", "etc", "var"])
    for directory in (app, etc, var):
        directory.mkdir()
    with tarfile.open(package) as bundle:
        bundle.extractall(root, filter="data")
    with tarfile.open(root / "app.tgz") as payload:
        payload.extractall(app, filter="data")
    for filename, size in (("ICON.PNG", 64), ("ICON_256.PNG", 256)):
        assert struct.unpack(">II", (root / filename).read_bytes()[16:24]) == (size, size)
    for path in ["config/privilege", "config/resource", "wizard/install", "wizard/config"]:
        json.loads((root / path).read_text())
    # Installation and settings should only cover Wakey and its devices.
    for path in ("manifest", "wizard/install", "wizard/config"):
        text = (root / path).read_text()
        assert "反向代理" not in text and "reverse proxy" not in text.lower()
        if path.startswith("wizard/"):
            assert "127.0.0.1:8787" not in text
    token = secrets.token_hex(32)
    wizard = dict(wizard_token=token, wizard_id="desk", wizard_mac="02:AB:CD:EF:01:23",
                  wizard_destination=f"127.0.0.1:{udp.getsockname()[1]}", wizard_control="127.0.0.1:8788")
    env = dict(PATH=os.environ["PATH"], TRIM_APPDEST=str(app), TRIM_PKGETC=str(etc),
               TRIM_PKGVAR=str(var), TRIM_TEMP_LOGFILE=str(var / "errors"))

    def invoke(*cmd, rc=0, **options):
        proc = subprocess.run([root / "cmd" / cmd[0], *cmd[1:]], timeout=15,
                              env={**env, **options}, capture_output=True)
        assert proc.returncode == rc, (cmd, proc.returncode, proc.stderr)

    def post(auth):
        conn = http.client.HTTPConnection("127.0.0.1", 8787, timeout=3)
        conn.request("POST", "/v1/devices/desk/wake", headers={"Authorization": "Bearer " + auth})
        response = conn.getresponse()
        response.read()
        conn.close()
        return response.status

    pidfile = var / "bridge.pid"
    invoke("install_init")
    invoke("install_callback", **wizard)
    invoke("main", "status", rc=3)
    assert (etc / "bridge.token").stat().st_mode & 0o777 == 0o600
    try:
        pidfile.write_text(f"{os.getpid()}\n")
        invoke("main", "stop")  # A stale pidfile must not terminate an unrelated process.
        invoke("main", "start")
        pid = pidfile.read_text()
        invoke("main", "start")
        invoke("main", "status")
        assert pidfile.read_text() == pid
        assert post("wrong") == 401 and post(token) == 204
        assert udp.recv(200) == bytes.fromhex("ff" * 6 + "02abcdef0123" * 16)
        invoke("config_init")
        for field, value in (("wizard_id", "bad id"), ("wizard_token", "short"),
                             ("wizard_extra", "{"), ("wizard_control", "0.0.0.0:80")):
            invoke("config_callback", rc=1, **{**wizard, field: value})
        assert pidfile.read_text() == pid
        extra = dict(id="office", mac="02:AB:CD:EF:01:24", destination="127.0.0.1:10001")
        wizard.update(wizard_extra=json.dumps(extra), wizard_token="")
        invoke("config_callback", **wizard)
        assert json.loads((etc / "devices.json").read_text())[1] == extra
        assert post(token) == 204
        wizard.update(wizard_token=secrets.token_hex(32))
        invoke("config_callback", **wizard)
        assert post(token) == 401 and post(wizard["wizard_token"]) == 204
        for path in [var / "errors", var / "bridge.log"]:
            assert all(secret not in path.read_text() for secret in (token, wizard["wizard_token"]))
        invoke("upgrade_init")
        invoke("upgrade_callback")
        invoke("main", "start")
        invoke("uninstall_init")
        invoke("main", "status", rc=3)
        invoke("uninstall_callback")
    finally:
        invoke("main", "stop")
    print("OK: FPK install, lifecycle, loopback wake, rejected settings, multi-device and token rotation")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as work, socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as udp:
        udp.bind(("127.0.0.1", 0))
        udp.settimeout(3)
        exercise(Path(work), Path(sys.argv[1]), udp)
