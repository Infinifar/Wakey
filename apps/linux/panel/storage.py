"""Append a validated desktop profile without replacing existing data on failure."""
from ipaddress import IPv4Address, IPv4Network
import json
import os
import re
from tempfile import NamedTemporaryFile


def endpoint(control):
    host, number = control.split(":")
    local = IPv4Address(host)
    private = any(local in IPv4Network(net) for net in
                  ("127.0.0.0/8", "10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16"))
    if not private or not 1024 <= int(number) <= 65535:
        raise ValueError("bad_ip")
    return f"{local}:{int(number)}"


def add(path, name, mac, address, port, control):
    if not re.fullmatch("[A-Za-z0-9_-]{1,48}", name):
        return "bad_id"
    if not re.fullmatch(r"[0-9a-fA-F]{2}([:-])[0-9a-fA-F]{2}(?:\1[0-9a-fA-F]{2}){4}", mac):
        return "bad_mac"
    normalized = mac.upper().replace("-", ":")
    if int(normalized[:2], 16) & 1 or normalized == "00:00:00:00:00:00":
        return "bad_mac"
    try:
        ip = IPv4Address(address)
        if ip.is_multicast or ip.is_unspecified or not 1 <= int(port) <= 65535:
            return "bad_ip"
        if control:
            control = endpoint(control)
    except ValueError:
        return "bad_ip"
    device = {"id": name, "mac": normalized, "destination": f"{ip}:{int(port)}"}
    if control:
        device["control"] = control
    temp = None
    try:
        if path.is_symlink():
            return "failed"
        before = path.read_bytes() if path.exists() else None
        entries = json.loads(before) if before is not None else []
        if not isinstance(entries, list) or not all(isinstance(d, dict) for d in entries):
            return "failed"
        if any(d.get("id") == name for d in entries):
            return "bad_id"
        entries.append(device)
        with NamedTemporaryFile("w", dir=path.parent, delete=False) as stream:
            temp = stream.name
            json.dump(entries, stream, indent=2)
            stream.write("\n")
        if (path.read_bytes() if path.exists() else None) != before:
            return "failed"
        os.replace(temp, path)
        temp = None
        return ""
    except (ValueError, OSError):
        return "failed"
    finally:
        if temp and os.path.exists(temp):
            os.unlink(temp)
