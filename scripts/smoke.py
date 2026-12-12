"""Exercise a built bridge over real HTTP and UDP, using loopback only."""

import http.client
import json
import os
from pathlib import Path
import secrets
import socket
import subprocess
import sys
import tempfile


def main(binary: Path) -> None:
    with tempfile.TemporaryDirectory() as work, socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as udp:
        udp.bind(("127.0.0.1", 0))
        udp.settimeout(2)
        token = secrets.token_hex(32)
        device = {"id": "desk", "mac": "02:ab:cd:ef:01:23",
                  "destination": f"127.0.0.1:{udp.getsockname()[1]}"}
        (Path(work) / "devices.json").write_text(json.dumps([device]), encoding="utf-8")
        (Path(work) / "bridge.token").write_text(token, encoding="ascii")
        env = {k: v for k, v in os.environ.items() if not k.startswith("WAKEY_")}
        env["WAKEY_LISTEN"] = "127.0.0.1:0"
        process = subprocess.Popen([str(binary.resolve())], cwd=work, env=env,
                                   stderr=subprocess.PIPE, text=True)
        try:
            line = process.stderr.readline()
            if "listening on 127.0.0.1:" not in line:
                raise RuntimeError(f"Bridge failed to start: {line}")
            port = int(line.split(":")[1].split()[0])
            connection = http.client.HTTPConnection("127.0.0.1", port, timeout=3)
            path = "/v1/devices/desk/wake"
            auth = {"Authorization": "Bearer " + token}
            for method, url, headers, status in [
                ("GET", "/healthz", {}, 200),
                ("POST", path, {}, 401),
                ("POST", "/v1/devices/other/wake", auth, 404),
                ("POST", path, auth, 204),
                ("POST", path, auth, 429),
            ]:
                connection.request(method, url, headers=headers)
                response = connection.getresponse()
                response.read()
                assert response.status == status, (url, response.status, status)
            connection.close()
            assert udp.recv(256) == bytes.fromhex("ff" * 6 + "02abcdef0123" * 16)
            print("OK: HTTP 200/401/404/204/429 and 102-byte loopback UDP packet")
        finally:
            process.kill()
            process.wait(timeout=5)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
