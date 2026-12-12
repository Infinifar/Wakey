"""Exercise the actual stdio protocol and verify the UDP packet on loopback only."""
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile

with tempfile.TemporaryDirectory() as tmp, socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as udp:
    udp.bind(("127.0.0.1", 0))
    udp.settimeout(3)
    path = Path(tmp, "devices.json")
    path.write_text(json.dumps([{"id": "desk", "mac": "02:ab:cd:ef:01:23",
                                 "destination": "127.0.0.1:%d" % udp.getsockname()[1]}]))
    call = {"name": "wake_device", "arguments": {"id": "desk"}}
    messages = [
        ("tools/call", call),
        ("initialize", {"protocolVersion": "2025-11-25", "capabilities": {},
                        "clientInfo": {"name": "test", "version": "1"}}),
        ("notifications/initialized", {}),
        ("tools/list", {}),
        ("tools/call", {"name": "list_devices"}),
        ("tools/call", {"name": "wake_device", "arguments": {"id": "missing"}}),
        ("tools/call", {"name": "wake_device", "arguments": {"id": "desk", "mac": "other"}}),
        ("tools/call", call),  # A notification must not trigger a send.
        ("tools/call", call),
        ("tools/call", call),
        ("ping", {}),
    ]
    lines = []
    for index, (method, params) in enumerate(messages):
        obj = {"jsonrpc": "2.0", "method": method, "params": params}
        if index not in (2, 7):
            obj["id"] = index
        lines.append(json.dumps(obj))
    proc = subprocess.run([sys.argv[1], "mcp"], input="\n".join(lines) + "\n",
                          env=dict(os.environ, WAKEY_DEVICES=str(path)),
                          stdout=subprocess.PIPE, text=True, timeout=10, check=True)
    assert "02:ab" not in proc.stdout and "127.0.0.1" not in proc.stdout
    results = {item["id"]: item for item in map(json.loads, proc.stdout.splitlines())}
    assert len(results) == 9 and results[0]["error"]["code"] == -32002
    assert results[1]["result"]["protocolVersion"] == "2025-11-25"
    assert len(results[3]["result"]["tools"]) == 2
    assert results[4]["result"]["content"][0]["text"] == '["desk"]'
    assert results[5]["result"]["isError"] and results[6]["error"]["code"] == -32602
    assert not results[8]["result"]["isError"] and results[9]["result"]["isError"]
    assert results[10]["result"] == {}
    assert udp.recv(1024) == b"\xff" * 6 + bytes.fromhex("02abcdef0123") * 16
    udp.settimeout(0.2)
    try:
        udp.recv(1024)
        raise AssertionError("unexpected duplicate packet")
    except TimeoutError:
        pass
    print("MCP stdio lifecycle, allowlist, cooldown and loopback UDP passed")
