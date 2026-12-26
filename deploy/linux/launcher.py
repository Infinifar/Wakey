"""Entry point shared by managed Linux packages and the portable AppImage."""
import os
from pathlib import Path
import secrets
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import main
from PySide6.QtCore import QProcess, QTimer, Slot


def prepare_config():
    """Create credentials on first launch as this user, never as the package manager."""
    main.CONFIG.mkdir(mode=0o700, parents=True, exist_ok=True)
    token = main.CONFIG / "bridge.token"
    try:
        fd = os.open(token, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
    except FileExistsError:
        if token.is_symlink() or not token.is_file():
            raise RuntimeError("Invalid Wakey token file")
        return
    with os.fdopen(fd, "w") as stream:
        stream.write(secrets.token_hex(32) + "\n")


class PortableDashboard(main.Dashboard):
    """An AppImage mount is transient. Only manage the child we started."""

    def __init__(self):
        super().__init__()
        self.child = QProcess(self)
        self.child.setWorkingDirectory(str(main.CONFIG))
        self.child.setProgram(str(HERE.parents[1] / "bin/wakey-bridge"))
        self.child.setProcessChannelMode(QProcess.ProcessChannelMode.ForwardedChannels)
        self.child.started.connect(lambda: QTimer.singleShot(300, self.refresh))
        self.child.finished.connect(self.serviceResult)
        self.child.errorOccurred.connect(lambda _: self.report.emit(self.strings["failed"]))

    def close_bridge(self):
        if self.child.state() != QProcess.ProcessState.NotRunning:
            self.child.terminate()
            if not self.child.waitForFinished(1500):
                self.child.kill()
                self.child.waitForFinished(1000)

    @Slot()
    def startService(self):
        if not self.running and self.child.state() == QProcess.ProcessState.NotRunning:
            self.child.start()

    @Slot()
    def restartService(self):
        if self.running and self.child.state() == QProcess.ProcessState.NotRunning:
            # Never stop a separate systemd unit or a bridge launched by another panel.
            self.report.emit(self.strings["failed"])
            return
        self.close_bridge()
        self.child.start()


def launch():
    if not os.getuid():
        sys.exit("Please launch Wakey as your desktop user.")
    prepare_config()
    portable = "--portable" in sys.argv
    app = main.QGuiApplication(sys.argv)
    panel = PortableDashboard() if portable else main.Dashboard()
    engine = main.create_window(app, panel, launch=True, portable=portable)
    if "--ui-smoke" in sys.argv:
        QTimer.singleShot(400, app.quit)
    status = app.exec()
    if portable:
        panel.close_bridge()
    panel.pool.shutdown(cancel_futures=True)
    del engine
    return status


if __name__ == "__main__":
    sys.exit(launch())
