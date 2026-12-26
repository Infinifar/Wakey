#!/usr/bin/env python3
"""Qt Quick dashboard for the local Wakey user service."""
from concurrent.futures import ThreadPoolExecutor
import http.client
import json
import os
from pathlib import Path
import re
import sys
import xml.etree.ElementTree as ET

from PySide6.QtCore import (QObject, QTimer, Signal, Slot, Property, QUrl, QLocale,
                            QFileSystemWatcher, QProcess)
from PySide6.QtGui import QGuiApplication, QDesktopServices, QIcon
from PySide6.QtQml import QQmlApplicationEngine
from PySide6.QtQuickControls2 import QQuickStyle

import desktop_words
import omarchy
import storage
import startup

HERE = Path(__file__).resolve().parent
CONFIG = Path.home() / ".config/wakey"
ACTIONS = {"lock", "shutdown", "sleep", "restart"}
HEX = re.compile("[0-9a-fA-F]{64}")


def labels():
    # Share the same translations as the mobile client, including RTL locales.
    res = HERE / "res"
    if not res.is_dir():
        res = HERE.parents[1] / "android/app/src/main/res"
    locale = QLocale.system()
    tag = locale.name().split("_")[0]
    if tag == "zh" and locale.script() == QLocale.Script.TraditionalHanScript:
        tag = "b+zh+Hant"
    path = res / f"values-{tag}/strings.xml"
    if not path.is_file():
        path = res / "values/strings.xml"
    return desktop_words.labels(tag) | {it.attrib["name"]: it.text for it in ET.parse(path).getroot().findall("string")}


def read_devices():
    try:
        raw = json.loads((CONFIG / "devices.json").read_text())
        return [{"id": d["id"], "mac": d["mac"], "destination": d["destination"],
                 "control": d.get("control") or ""} for d in raw
                if re.fullmatch(r"[A-Za-z0-9_-]{1,48}", d["id"])]
    except (OSError, ValueError, TypeError, KeyError):
        return []


def call_bridge(port, name, action, key):
    # No HTTP proxies, redirects or retries. Authentication stays on loopback.
    conn = http.client.HTTPConnection("127.0.0.1", port, timeout=8 if action else 2)
    try:
        if not action:
            conn.request("GET", "/healthz")
            reply = conn.getresponse()
            return reply.status == 200 and reply.read(3) == b"ok"
        token = (CONFIG / "bridge.token").read_text().strip()
        if not HEX.fullmatch(token):
            return "denied"
        wake = action == "wake"
        suffix = "wake" if wake else "power/" + action
        conn.request("POST", f"/v1/devices/{name}/{suffix}",
                     None if wake else key.encode("ascii"),
                     {"Authorization": "Bearer " + token, "Content-Type": "application/octet-stream"})
        status = conn.getresponse().status
        if wake and status == 204:
            return "sent"
        if not wake and status in (200, 202):
            return "dry_run" if status == 200 else "power_ok"
        return {401: "denied", 403: "power_disabled", 404: "missing", 409: "power_disabled",
                429: "wait_retry"}.get(status, "failed" if wake else "power_unknown")
    except (OSError, ValueError, http.client.HTTPException):
        return False if not action else ("power_unknown" if action != "wake" else "failed")
    finally:
        conn.close()


class Dashboard(QObject):
    changed = Signal()
    report = Signal(str)
    health = Signal(bool)
    finished = Signal(str)

    def __init__(self, port=8787):
        super().__init__()
        self.port = port
        self.pool = ThreadPoolExecutor(max_workers=2)
        self.devices = read_devices()
        self.theme = omarchy.palette()
        self.family = omarchy.monospace()
        self.strings = labels()
        self.running = self.checking = self.sending = False
        self.health.connect(self.on_health)
        self.finished.connect(self.on_result)
        self.watcher = QFileSystemWatcher(self)
        self.watcher.directoryChanged.connect(self.debounce)
        self.watcher.fileChanged.connect(self.debounce)
        self.delay = QTimer(self, singleShot=True, interval=160)
        self.delay.timeout.connect(self.reload)
        self.timer = QTimer(self, interval=5000)
        self.timer.timeout.connect(self.refresh)
        self.timer.start()
        self.service = QProcess(self)
        self.service.finished.connect(self.serviceResult)
        self.service.errorOccurred.connect(lambda _: self.report.emit(self.strings["failed"]))
        self.reload()

    @Property("QVariantList", notify=changed)
    def profiles(self):
        return self.devices

    @Property("QVariantMap", notify=changed)
    def colors(self):
        return self.theme

    @Property(str, notify=changed)
    def mono(self):
        return self.family

    @Property(str, constant=True)
    def endpoint(self):
        return f"127.0.0.1:{self.port}"

    @Property(bool, notify=changed)
    def online(self):
        return self.running

    @Property(bool, notify=changed)
    def busy(self):
        return self.sending

    @Property("QVariantMap", constant=True)
    def words(self):
        return self.strings

    @Slot(int)
    def serviceResult(self, code):
        if code:
            self.report.emit(self.strings["failed"])
        QTimer.singleShot(400, self.refresh)

    @Slot()
    def debounce(self):
        self.delay.start()

    @Slot()
    def reload(self):
        # Omarchy swaps the theme directory atomically. Re-arm the watches after each swap.
        candidates = [CONFIG, CONFIG / "devices.json"]
        for root in omarchy.roots():
            candidates += [root, root / "theme", root / "theme/colors.toml", root / "theme.name"]
        watched = set(self.watcher.directories() + self.watcher.files())
        for item in candidates:
            if item.exists() and str(item) not in watched:
                self.watcher.addPath(str(item))
        family = omarchy.monospace()
        if self.family != family:
            self.family = family
            self.changed.emit()
        self.refresh()

    @Slot()
    def refresh(self):
        theme, devices = omarchy.palette(), read_devices()
        if self.theme != theme or self.devices != devices:
            self.theme, self.devices = theme, devices
            self.changed.emit()
        if not self.checking:
            self.checking = True
            future = self.pool.submit(call_bridge, self.port, "", "", "")
            future.add_done_callback(lambda f: self.health.emit(f.result()))

    @Slot(bool)
    def on_health(self, ok):
        self.checking = False
        if ok != self.running:
            self.running = ok
            self.changed.emit()

    @Slot(str)
    def on_result(self, label):
        self.sending = False
        self.changed.emit()
        self.report.emit(self.strings[label])

    @Slot(str, str, str)
    def submit(self, name, action, key):
        device = next((d for d in self.devices if d["id"] == name), None)
        if self.sending or not self.running or not device:
            return
        if action != "wake" and (action not in ACTIONS or not device["control"] or not HEX.fullmatch(key)):
            return
        self.sending = True
        self.changed.emit()
        future = self.pool.submit(call_bridge, self.port, name, action, key)
        future.add_done_callback(lambda f: self.finished.emit(f.result()))

    @Slot()
    def openConfig(self):
        CONFIG.mkdir(mode=0o700, parents=True, exist_ok=True)
        QDesktopServices.openUrl(QUrl.fromLocalFile(str(CONFIG)))

    @Slot(str, str, str, str, str, result=str)
    def addDevice(self, name, mac, ip, port, target):
        issue = storage.add(CONFIG / "devices.json", name, mac, ip, port, target)
        if issue:
            return self.strings[issue]
        self.reload()
        return ""

    @Slot()
    def restartService(self):
        if self.service.state() == QProcess.ProcessState.NotRunning:
            self.service.start("/usr/bin/systemctl", ["--user", "restart", "wakey.service"])

    @Slot()
    def startService(self):
        if not self.running and self.service.state() == QProcess.ProcessState.NotRunning:
            self.service.start("/usr/bin/systemctl", ["--user", "start", "wakey.service"])


def create_window(app, controller, *, launch=False, portable=False):
    QQuickStyle.setStyle("Basic")
    app.setApplicationName("Wakey")
    app.setDesktopFileName("io.github.infinifar.Wakey")
    icon = HERE / "launcher.png"
    if not icon.exists():
        icon = HERE.parents[2] / "docs/images/launcher.png"
    app.setWindowIcon(QIcon(str(icon)))
    app.setLayoutDirection(QLocale.system().textDirection())
    engine = QQmlApplicationEngine()
    desktop = startup.Desktop(controller, CONFIG, HERE, portable)
    controller.desktop = desktop
    engine.rootContext().setContextProperty("desktop", desktop)
    engine.rootContext().setContextProperty("bridge", controller)
    engine.rootContext().setContextProperty("logo", QUrl.fromLocalFile(str(icon)))
    engine.load(QUrl.fromLocalFile(str(HERE / "Main.qml")))
    if not engine.rootObjects():
        raise RuntimeError("Could not load the Wakey panel")
    app.aboutToQuit.connect(desktop.stop)
    if launch and "--ui-smoke" not in sys.argv:
        QTimer.singleShot(0, desktop.restore)
    return engine


if __name__ == "__main__":
    app = QGuiApplication(sys.argv)
    panel = Dashboard()
    engine = create_window(app, panel, launch=True)
    status = app.exec()
    panel.pool.shutdown(cancel_futures=True)
    del engine
    sys.exit(status)
