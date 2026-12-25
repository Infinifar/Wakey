"""Exercise QML on an offscreen Qt platform, without real power or network calls."""
import os
from pathlib import Path
import sys
import tempfile

os.environ.update(QT_QPA_PLATFORM="offscreen", QT_QUICK_BACKEND="software")
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "apps/linux/panel"))

from PySide6.QtCore import QObject, Qt
from PySide6.QtTest import QTest
import main


def exercise(directory):
    main.CONFIG = directory
    os.environ["XDG_STATE_HOME"] = str(directory)
    current = directory / "omarchy/current"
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
        assert not find("lock").property("enabled")
        assert wake.property("enabled")
        theme.rename(current / "previous")
        theme.mkdir()
        (theme / "colors.toml").write_text('accent = "#1e66f5"')
        QTest.qWait(520)
        assert backend.theme["accent"] == "#1e66f5"
        assert not window.grabWindow().isNull()
        print("Qt Quick device creation, confirmation, secret isolation and live theme reload passed")
    finally:
        backend.pool.shutdown(cancel_futures=True)
        window.close()
        del engine


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as work:
        exercise(Path(work))
