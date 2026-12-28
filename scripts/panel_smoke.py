"""Exercise QML on an offscreen Qt platform, without real power or network calls."""
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile

os.environ.update(QT_QPA_PLATFORM="offscreen", QT_QUICK_BACKEND="software")
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "apps/linux/panel"))

from PySide6.QtCore import QObject, Qt
from PySide6.QtTest import QTest
import main


def exercise(directory):
    main.CONFIG = directory
    os.environ["XDG_CONFIG_HOME"] = str(directory)
    state = directory / "state"
    os.environ["XDG_STATE_HOME"] = str(state)
    current = state / "omarchy/current"
    assert main.omarchy.current() == current
    theme = current / "theme"
    theme.mkdir(parents=True)
    (theme / "colors.toml").write_text('accent = "#7aa2f7"')
    requests = []

    def mock_call(port, name, action, key):
        if not action:
            return True
        requests.append((name, action))
        return "dry_run"

    main.call_bridge = mock_call
    app = main.QGuiApplication([])
    backend = main.Dashboard()
    engine = main.create_window(app, backend)
    window = engine.rootObjects()[0]

    def settle():
        for _ in range(100):
            QTest.qWait(20)
            if not (backend.sending or backend.checking):
                return
        raise AssertionError("Backend request did not complete")

    def find(name):
        obj = window.findChild(QObject, name)
        if obj:
            return obj
        def descend(item):
            for child in item.childItems():
                if child.objectName() == name:
                    return child
                match = descend(child)
                if match:
                    return match
        item = descend(window.contentItem())
        assert item is not None, name
        return item

    try:
        QTest.qWait(200)
        settle()
        assert not backend.devices and backend.online
        assert find("firstDevice").property("visible") and not find("wake").property("visible")
        assert not find("lock").property("enabled")
        assert not find("login").property("visible") and find("settings").property("visible")
        find("settings").click()
        QTest.qWait(100)
        assert find("login").property("visible") and not find("settings").property("visible")
        desktop = backend.desktop
        assert not desktop.state["login"] and not desktop.state["live"]
        assert not find("autoAgent").property("enabled")
        assert not find("autoBridge").property("enabled")
        assert find("localId").property("visible")
        # Never register a real login item or start a service.
        desktop.program = directory / 'Wakey test 100% "$".AppImage'
        desktop.program.touch(mode=0o700)
        find("login").click()
        assert desktop.state["login"] and "100%%" in desktop.autostart.read_text()
        find("login").click()
        assert not desktop.autostart.exists()
        find("localEndpoint").setProperty("text", "127.0.0.1:8788")
        find("saveAgent").click()
        assert desktop.state["ready"] and not desktop.state["running"]
        assert desktop.keyfile.stat().st_mode & 0o777 == 0o600
        assert desktop.saved["allow"] == ["lock"]
        find("autoAgent").click()
        find("autoLive").click()
        QTest.qWait(100)
        assert find("confirmAgent").property("visible") and not desktop.state["live"]
        find("confirmAgentAction").click()
        QTest.qWait(150)
        assert desktop.state["live"] and desktop.keyfile.read_text().strip() not in desktop.file.read_text()
        find("allow-restart").click()
        find("saveAgent").click()
        assert not desktop.state["live"] and "restart" in desktop.saved["allow"]
        find("autoAgent").click()
        assert not desktop.state["agent"]
        assert not desktop.save("pc", "0.0.0.0:8788", ["lock"])
        assert not desktop.save("pc", "127.0.0.1:8788", [])
        find("simulation").click()
        find("runAgent").click()
        QTest.qWait(80)
        assert find("confirmAgent").property("visible") and not desktop.state["running"]
        find("confirmAgent").close()
        find("back").click()
        assert not find("login").property("visible") and find("firstDevice").property("visible")
        QTest.qWait(100)
        QTest.keyClick(window, Qt.Key_N, Qt.ControlModifier)
        QTest.qWait(100)
        assert find("add").property("visible")
        for name, value in [("label", "studio"), ("mac", "02:83:41:CA:0A:5A"),
                            ("address", "192.168.1.255"), ("endpoint", "192.168.1.20:8788")]:
            find(name).setProperty("text", value)
        find("paired").setProperty("checked", True)
        find("save").click()
        QTest.qWait(180)
        assert backend.devices[0]["id"] == "studio"
        desktop.toggle("bridge", True)
        assert desktop.state["bridge"]
        desktop.toggle("bridge", False)
        find("restart").close()
        QTest.qWait(150)
        window.resize(720, 500)
        QTest.qWait(120)
        wake = find("wake")
        assert wake.property("visible") and wake.width() >= 136
        assert find("deviceList").width() < window.width() * 0.4
        assert find("lock").width() >= 88
        backend.on_health(False)
        assert not wake.property("enabled") and not find("lock").property("enabled")
        backend.on_health(True)
        wake.click()
        QTest.qWait(100)
        settle()
        assert requests == [("studio", "wake")]
        find("lock").click()
        QTest.qWait(100)
        assert find("confirm").property("visible") and len(requests) == 1
        assert not find("authorize").property("enabled")
        find("secret").setProperty("text", "ab" * 32)
        find("authorize").click()
        QTest.qWait(180)
        settle()
        assert requests[-1] == ("studio", "lock")
        assert not find("secret").property("text")
        assert "ab" * 32 not in (directory / "devices.json").read_text()
        assert backend.addDevice("studio", "02:83:41:CA:0A:5A", "192.168.0.255", "9", "")
        assert not backend.addDevice("office", "02:83:41:CA:0A:12", "192.168.0.255", "9", "")
        settle()
        QTest.qWait(100)
        find("switchDevice").click()
        QTest.qWait(120)
        assert window.property("chosenId") == "office"
        find("settings").click()
        assert not wake.property("visible") and find("localEndpoint").property("text") == "127.0.0.1:8788"
        find("back").click()
        assert window.property("chosenId") == "office"
        assert not find("lock").property("enabled")
        assert wake.property("enabled")
        theme.rename(current / "previous")
        theme.mkdir()
        (theme / "colors.toml").write_text('accent = "#1e66f5"')
        QTest.qWait(520)
        assert backend.theme["accent"] == "#1e66f5"
        assert not window.grabWindow().isNull()
        if os.getenv("WAKEY_TEST_AGENT"):
            # Only dry-run on a private temporary directory and loopback. Never send actions.
            binary = str(Path(os.environ["WAKEY_TEST_AGENT"]).resolve())
            desktop.proc.setProgram(binary)
            with socket.socket() as tmp:
                tmp.bind(("127.0.0.1", 0))
                addr = tmp.getsockname()
            assert desktop.save("pc", "127.0.0.1:" + str(addr[1]), ["lock"])
            desktop.toggle("agent", True)
            desktop.restore()
            for _ in range(100):
                QTest.qWait(30)
                try:
                    with socket.create_connection(addr, timeout=0.1):
                        break
                except OSError:
                    continue
            else:
                raise AssertionError("Dry-run agent failed to start")
            assert desktop.state["running"] and not desktop.real
            assert desktop.proc.arguments() == ["--dry-run", "--panel"]
            # Losing the GUI pipe must also stop a listener after an abnormal exit.
            desktop.proc.closeWriteChannel()
            assert desktop.proc.waitForFinished(2500) and desktop.proc.exitCode() == 0
            desktop.restore()
            assert desktop.proc.waitForStarted(2000)
            desktop.stop()
            assert not desktop.state["running"]
            desktop.toggle("live", True)
            assert desktop.state["live"]
            # Occupy the endpoint so even a matching approval cannot open a listener.
            with socket.socket() as occupied:
                occupied.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
                occupied.bind(addr)
                occupied.listen()
                def rejected_resume(reason):
                    result = subprocess.run([binary, "--resume"], cwd=directory,
                                            capture_output=True, timeout=4, text=True)
                    assert result.returncode and reason in result.stderr, result.stderr
                rejected_resume("cannot bind agent listener")
                desktop.keyfile.write_text("ab" * 32)
                rejected_resume("Changed agent settings")
            desktop.recheck()
            assert not desktop.state["live"]
        print("Qt Quick services, startup, permissions, secret isolation and live theme reload passed")
    finally:
        backend.desktop.stop()
        backend.pool.shutdown(cancel_futures=True)
        window.close()
        del engine


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as work:
        exercise(Path(work))
