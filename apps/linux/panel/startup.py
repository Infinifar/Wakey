"""Per-user graphical login and the local, inbound control agent."""
import hashlib
import json
import os
from pathlib import Path
import re
import secrets
import tempfile

from PySide6.QtCore import QObject, Property, QProcess, QTimer, Signal, Slot
from PySide6.QtGui import QGuiApplication
from PySide6.QtNetwork import QNetworkInterface

import storage

ACTIONS = ("shutdown", "restart", "sleep", "lock")
MARKER = "X-Wakey-Managed=true"


def private_write(path, text):
    if path.is_symlink():
        raise ValueError(path.name)
    path.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile("w", dir=path.parent, delete=False) as f:
        try:
            f.write(text)
            f.close()
            os.replace(f.name, path)
        finally:
            Path(f.name).unlink(missing_ok=True)


def entry(program):
    # Desktop Entry Exec has two escape passes and percent field codes. No shell.
    file = str(program)
    if not program.is_absolute() or any(ord(ch) < 32 for ch in file):
        raise ValueError("Exec")
    quoted = re.sub(r'(["$\x60\\])', r'\\\1', file).replace("\\", "\\\\").replace("%", "%%")
    return ('[Desktop Entry]\nType=Application\nName=Wakey\nTerminal=false\n'
            f'{MARKER}\nExec="{quoted}"\n')


def default_address():
    for addr in QNetworkInterface.allAddresses():
        if not addr.isLoopback():
            try:
                return storage.endpoint(addr.toString() + ":8788")
            except ValueError:
                pass
    return ""


def profile(name, address, actions):
    if not isinstance(name, str) or not re.fullmatch(r"[A-Za-z0-9_-]{1,48}", name):
        raise ValueError("bad_id")
    if not isinstance(actions, list) or not actions or any(a not in ACTIONS for a in actions):
        raise ValueError("power_disabled")
    try:
        listen = storage.endpoint(address)
    except (ValueError, AttributeError):
        raise ValueError("bad_ip") from None
    return {"id": name, "listen": listen, "allow": actions}


def key(path):
    if path.is_symlink():
        raise ValueError("key")
    data = path.read_text().strip()
    if not re.fullmatch("[0-9a-fA-F]{64}", data) or int(data, 16) == 0:
        raise ValueError("key")
    return data


class Desktop(QObject):
    changed = Signal()
    notice = Signal(str)

    def __init__(self, dashboard, directory, panel, portable=False):
        super().__init__(dashboard)
        self.dashboard = dashboard
        self.directory = directory
        self.config = directory / "agent.json"
        self.keyfile = directory / "control.key"
        self.file = directory / "startup.json"
        self.autostart = (Path(os.getenv("XDG_CONFIG_HOME") or Path.home() / ".config")
                          / "autostart/io.github.infinifar.Wakey.desktop")
        self.bin = panel.parents[1] / "bin"
        self.program = Path(os.getenv("APPIMAGE", "")) if portable else self.bin / "wakey-panel"
        self.proc = QProcess(self)
        self.proc.setWorkingDirectory(str(directory))
        self.proc.setInputChannelMode(QProcess.InputChannelMode.ManagedInputChannel)
        self.proc.setProgram(str(self.bin / "wakey-agent"))
        self.proc.stateChanged.connect(lambda _: self.changed.emit())
        self.proc.errorOccurred.connect(lambda _: None if self.stopping else self.error())
        self.proc.finished.connect(self.finished)
        self.stopping = self.real = False
        self.invalid = self.bad_prefs = False
        self.saved = None
        self.prefs = dict(agent=False, bridge=False)
        try:
            if self.config.exists():
                self.saved = self.read_profile()
        except (TypeError, ValueError, OSError):
            self.invalid = True
        try:
            if self.file.exists():
                prefs = json.loads(self.file.read_bytes())
                if not isinstance(prefs, dict) or not all(type(prefs.get(k)) is bool for k in ("agent", "bridge")):
                    raise ValueError("startup")
                self.prefs = prefs
                self.recheck()
        except (ValueError, OSError):
            self.bad_prefs = True
            self.prefs = dict(agent=False, bridge=False)

    def read_profile(self):
        if self.config.is_symlink():
            raise ValueError("config")
        data = json.loads(self.config.read_bytes())
        if not isinstance(data, dict) or set(data) != {"id", "listen", "allow"}:
            raise ValueError("config")
        return profile(data["id"], data["listen"], data["allow"])

    def stamp(self):
        if not self.saved or self.read_profile() != self.saved:
            raise ValueError("config")
        # The Rust agent checks these same bytes again immediately before binding.
        return list(hashlib.blake2s(bytes.fromhex(key(self.keyfile)) + self.config.read_bytes()).digest())

    def store(self, prefs):
        if self.bad_prefs:
            raise ValueError("startup")
        private_write(self.file, json.dumps(prefs) + "\n")
        self.prefs = prefs

    def recheck(self):
        if "approval" in self.prefs:
            try:
                if self.prefs["agent"] and self.prefs["approval"] == self.stamp():
                    return
            except (OSError, ValueError):
                pass
            self.store(dict(agent=self.prefs["agent"], bridge=self.prefs["bridge"]))

    @Property("QVariantMap", constant=True)
    def initial(self):
        return self.saved or dict(id="desk", listen=default_address(), allow=["lock"])

    @Property("QVariantMap", notify=changed)
    def state(self):
        try:
            login = self.autostart.read_text() == entry(self.program)
        except (OSError, ValueError):
            login = False
        return dict(login=login, agent=self.prefs["agent"], bridge=self.prefs["bridge"],
                    live="approval" in self.prefs, invalid=self.invalid or self.bad_prefs,
                    ready=bool(self.saved and self.keyfile.is_file()),
                    running=self.proc.state() != QProcess.ProcessState.NotRunning, real=self.real)

    def error(self, reason="failed"):
        self.notice.emit(self.dashboard.strings.get(reason, self.dashboard.strings["failed"]))
        self.changed.emit()

    @Slot(str, bool)
    def toggle(self, name, on):
        try:
            if name == "login":
                if self.autostart.exists():
                    saved = self.autostart.read_text()
                    if MARKER not in saved.splitlines() or self.autostart.is_symlink():
                        raise ValueError("startup")
                    if not on and saved == entry(self.program):
                        self.autostart.unlink()
                if on:
                    if not self.program.is_file() or not os.access(self.program, os.X_OK):
                        raise ValueError("startup")
                    private_write(self.autostart, entry(self.program))
            else:
                prefs = self.prefs.copy()
                if name == "live" and on and prefs["agent"]:
                    prefs["approval"] = self.stamp()
                elif name == "live" and not on:
                    prefs.pop("approval", None)
                elif name in ("agent", "bridge"):
                    if on and name == "agent":
                        self.stamp()
                    if on and name == "bridge" and not self.dashboard.devices:
                        raise ValueError("no_device")
                    prefs[name] = on
                    if name == "agent" and not on:
                        prefs.pop("approval", None)
                else:
                    raise ValueError("startup")
                self.store(prefs)
            self.changed.emit()
        except (OSError, ValueError) as error:
            self.error(str(error))

    @Slot(str, str, "QVariantList", result=bool)
    def save(self, name, address, actions):
        try:
            if self.invalid or self.bad_prefs or self.state["running"]:
                raise ValueError("failed")
            updated = profile(name, address, actions)
            current = self.read_profile() if self.config.exists() else None
            if current != self.saved:
                raise ValueError("failed")
            self.directory.mkdir(mode=0o700, parents=True, exist_ok=True)
            if not self.keyfile.exists():
                fd = os.open(self.keyfile, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
                with os.fdopen(fd, "w") as f:
                    f.write(secrets.token_hex(32) + "\n")
            key(self.keyfile)
            if updated != self.saved:
                private_write(self.config, json.dumps(updated, indent=2) + "\n")
                self.saved = updated
            self.recheck()
            self.notice.emit(self.dashboard.strings["saved"])
            self.changed.emit()
            return True
        except (OSError, ValueError) as error:
            self.error(str(error))
            return False

    @Slot()
    def copyKey(self):
        try:
            value = key(self.keyfile)
            board = QGuiApplication.clipboard()
            board.setText(value)
            self.notice.emit(self.dashboard.strings["copied"])
            QTimer.singleShot(60000, lambda: board.clear() if board.text() == value else None)
        except (OSError, ValueError):
            self.error()

    @Slot(bool)
    def start(self, real, resume=False):
        if self.state["running"]:
            return
        try:
            self.stamp()
            self.recheck()
            self.real = real and (not resume or "approval" in self.prefs)
            mode = ("--resume" if resume else "--enable") if self.real else "--dry-run"
            self.proc.setArguments([mode, "--panel"])
            self.proc.start()
        except (ValueError, OSError):
            self.error()

    def restore(self):
        if self.invalid or self.bad_prefs:
            self.error()
        if self.prefs["agent"]:
            self.start("approval" in self.prefs, resume=True)
        if self.prefs["bridge"]:
            self.dashboard.startService()

    def finished(self):
        self.real = False
        if not self.stopping:
            self.error()
        self.changed.emit()

    @Slot()
    def stop(self):
        if self.state["running"]:
            self.stopping = True
            self.proc.terminate()
            if not self.proc.waitForFinished(1200):
                self.proc.kill()
                self.proc.waitForFinished(1000)
            self.stopping = False
