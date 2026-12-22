"""Exercise an FPK built from this checkout on Linux with the matching CPU."""
from contextlib import closing
import http.client
import json
import os
from pathlib import Path
import re
import socket
import struct
import subprocess
import sys
import tarfile
import tempfile

ROOT = "/app/wakey"
ADMIN = {"X-Trim-Userid": "1000", "X-Trim-Isadmin": "true", "X-Wakey-UI": "1",
         "Sec-Fetch-Site": "same-origin"}


class Gateway(http.client.HTTPConnection):
    """Stand in for fnOS forwarding the signed-in administrator's request."""
    def __init__(self, path):
        super().__init__("localhost", timeout=3)
        self.path = path

    def connect(self):
        self.sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.sock.settimeout(self.timeout)
        self.sock.connect(str(self.path))


def unpack(root, package):
    app, etc, var = (root / d for d in ["target", "etc", "var"])
    for directory in (app, etc, var):
        directory.mkdir()
    with tarfile.open(package) as bundle:
        bundle.extractall(root, filter="data")
    with tarfile.open(root / "app.tgz") as payload:
        payload.extractall(app, filter="data")
    for filename, size in (("ICON.PNG", 64), ("ICON_256.PNG", 256)):
        png = (root / filename).read_bytes()
        assert struct.unpack(">II", png[16:24]) == (size, size)
        assert (app / f"ui/images/icon_{size}.png").read_bytes() == png
    for path in ["config/privilege", "config/resource"]:
        json.loads((root / path).read_text())
    assert not list((root / "wizard").glob("*"))
    assert not (app / "configure").exists()
    ids = re.findall(r' id="([^"]+)"', (app / "ui/index.html").read_text())
    assert len(set(ids)) == len(ids), "Duplicate UI ID"
    manifest = dict(map(str.strip, line.split("=", 1)) for line in (root / "manifest").read_text().splitlines() if "=" in line)
    assert manifest["desktop_uidir"] == "ui" and manifest["os_min_version"] == "1.1.3100"
    entry = json.loads((app / "ui/config").read_text())[".url"][manifest["desktop_applaunchname"]]
    assert entry["gatewayPrefix"] == entry["url"] == ROOT and entry["gatewaySocket"] == "app.sock"
    assert not entry["allUsers"] and entry["control"]["accessPerm"] == "readonly"
    return app, etc, var


def exercise(root, package, udp):
    app, etc, var = unpack(root, package)
    env = dict(PATH=os.environ["PATH"], TRIM_APPDEST=str(app), TRIM_PKGETC=str(etc),
               TRIM_PKGVAR=str(var), TRIM_TEMP_LOGFILE=str(var / "errors"))
    pidfile, sock = var / "bridge.pid", app / "app.sock"

    def invoke(*cmd, rc=0):
        proc = subprocess.run([root / "cmd" / cmd[0], *cmd[1:]], timeout=15, env=env, capture_output=True)
        assert proc.returncode == rc, (cmd, proc.returncode, proc.stderr)

    def ui(path, method="GET", data=None, rc=(200,), headers=ADMIN):
        with closing(Gateway(sock)) as conn:
            body = None if data is None else json.dumps(data)
            conn.request(method, ROOT + path, body, {**headers, "Content-Type": "application/json"})
            res = conn.getresponse()
            value = res.read()
            assert res.status in rc, (method, path, res.status)
            if res.status != 404:
                assert res.getheader("Cache-Control") == "no-store"
            if res.status == 200 and path.startswith("/api/"):
                return json.loads(value)
            return value

    def mobile(auth, path="/v1/devices/desk/wake"):
        with closing(http.client.HTTPConnection("127.0.0.1", 8787, timeout=3)) as conn:
            conn.request("POST", path, headers={**ADMIN, "Authorization": "Bearer " + auth})
            response = conn.getresponse()
            response.read()
            return response.status

    def save(state, devices, status=200):
        return ui("/api/devices", "PUT", dict(revision=state["revision"], devices=devices), (status,))

    def packet(mac):
        assert udp.recv(200) == bytes.fromhex("ff" * 6 + mac.replace(":", "") * 16)

    invoke("install_init")
    invoke("install_callback")
    invoke("main", "status", rc=3)
    try:
        pidfile.write_text(f"{os.getpid()}\n")
        invoke("main", "stop")  # A stale pidfile must not terminate an unrelated process.
        invoke("main", "start")
        pid = pidfile.read_text()
        invoke("main", "start")
        invoke("main", "status")
        assert pidfile.read_text() == pid
        assert sock.stat().st_mode & 0o777 == 0o600
        for path in ["", "/", "/app.css", "/app.js", "/icon.png"]:
            assert ui(path)
        ui("", headers={}, rc=(403,))
        ui("/bridge.token", rc=(404,))
        for change in ({"X-Trim-Isadmin": "false"}, {"X-Trim-Userid": ""}, {"X-Wakey-UI": ""},
                       {"Sec-Fetch-Site": "cross-site"}):
            ui("/api/token", "POST", headers={**ADMIN, **change}, rc=(403,))
        ui("/api/neighbors", rc=(200, 503))
        initial = ui("/api/state")
        assert set(initial) == {"devices", "revision"} and initial["devices"] == []
        token = ui("/api/token", "POST")["token"]
        assert re.fullmatch("[a-f0-9]{64}", token)
        assert (etc / "bridge.token").stat().st_mode & 0o777 == 0o600
        assert mobile(token, ROOT + "/api/token") == 404 and mobile(token) == 404
        dest = f"127.0.0.1:{udp.getsockname()[1]}"
        desk = dict(id="desk", mac="02:AB:CD:EF:01:23", destination=dest, control="127.0.0.1:8788")
        office = dict(id="office", mac="02:AB:CD:EF:01:24", destination=dest)
        current = save(initial, [desk, office])
        assert current["devices"] == [desk, office]
        assert (etc / "devices.json").stat().st_mode & 0o777 == 0o600
        save(initial, [], 409)
        for bad in (dict(id="bad id"), dict(mac="ff:ff:ff:ff:ff:ff"), dict(control="0.0.0.0:80"),
                    dict(destination="127.0.0.1:0"), dict(id="office")):
            save(current, [{**desk, **bad}, office], 400)
        assert current == ui("/api/state") and current["devices"] == json.loads((etc / "devices.json").read_text())
        assert mobile("wrong") == 401 and mobile(token) == 204
        packet(desk["mac"])
        ui("/api/devices/desk/wake", "POST", rc=(429,))
        ui("/api/devices/office/wake", "POST", rc=(204,))
        packet(office["mac"])
        assert pidfile.read_text() == pid
        invoke("upgrade_init")
        assert not sock.exists()
        invoke("upgrade_callback")
        invoke("main", "start")
        assert ui("/api/state")["devices"] == [desk, office]
        assert ui("/api/token", "POST")["token"] == token and mobile(token) == 204
        packet(desk["mac"])
        ui("/api/token/rotate", "POST", {"revision": current["revision"]}, rc=(409,))
        state = ui("/api/token/rotate", "POST", {"revision": ui("/api/state")["revision"]})
        new = ui("/api/token", "POST")["token"]
        assert new != token and mobile(token) == 401
        state = save(state, [{**desk, "mac": office["mac"]}])
        assert mobile(new) == 204
        packet(office["mac"])
        save(state, [])
        assert mobile(new) == 404
        assert not any(t in (var / "bridge.log").read_text() for t in [token, new])
        invoke("main", "stop")
        invoke("main", "start")
        assert ui("/api/state")["devices"] == [] and ui("/api/token", "POST")["token"] == new
        invoke("uninstall_init")
        invoke("main", "status", rc=3)
        invoke("uninstall_callback")
    finally:
        invoke("main", "stop")
    print("OK: zero-input install, admin isolation, live edits, loopback WoL, upgrade and token rotation")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as work, socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as udp:
        udp.bind(("127.0.0.1", 0))
        udp.settimeout(3)
        exercise(Path(work), Path(sys.argv[1]), udp)
