"""Exercise the fnOS dashboard in an offline Chromium page with synthetic data."""
from pathlib import Path
import shutil
from urllib.parse import urlparse

from playwright.sync_api import sync_playwright, expect

ROOT = Path(__file__).resolve().parents[1]
UI = ROOT / "deploy/fnos/app/ui"
PREFIX = "/app/wakey"
NEIGHBOR = dict(ip="192.168.2.14", mac="02:AC:7B:3F:4A:12", interface="br0", broadcast="192.168.3.255")


def exercise(browser):
    page = browser.new_page(viewport=dict(width=1060, height=865), color_scheme="light")
    page.set_default_timeout(4000)
    errors, wakes = [], []
    page.on("pageerror", lambda exc: errors.append(str(exc)))
    state = dict(revision="0", devices=[])
    offline = False

    def respond(route):
        req = route.request
        path = urlparse(req.url).path.removeprefix(PREFIX)
        if path in ("", "/app.css", "/app.js", "/icon.png"):
            file = ROOT / "docs/images/launcher.png" if path == "/icon.png" else UI / (path[1:] or "index.html")
            return route.fulfill(path=file, headers={"Content-Security-Policy": "default-src 'self'"})
        assert req.headers.get("x-wakey-ui") == "1"
        if path == "/api/state":
            return route.fulfill(status=503) if offline else route.fulfill(json=state)
        if path == "/api/neighbors":
            return route.fulfill(json=[NEIGHBOR])
        if path == "/api/devices" and req.method == "PUT":
            update = req.post_data_json
            assert update["revision"] == state["revision"]
            state.update(devices=update["devices"], revision=str(int(state["revision"]) + 1))
            return route.fulfill(json=state)
        if path == "/api/token" and req.method == "POST":
            return route.fulfill(json={"token": "ab" * 32})
        if path.startswith("/api/devices/") and path.endswith("/wake") and req.method == "POST":
            wakes.append(path)
            return route.fulfill(status=204)
        errors.append(path)
        return route.abort()

    page.route("**/*", respond)
    page.goto("https://wakey.test" + PREFIX)
    expect(page.locator("#empty")).to_be_visible()
    page.click("#neighbors .row")
    expect(page.locator("#mac")).to_have_value(NEIGHBOR["mac"])
    expect(page.locator("#destination")).to_have_value("192.168.3.255:9")
    page.fill("#id", "studio")
    page.click("#form [type=submit]")
    expect(page.locator("#switch")).to_be_disabled()
    expect(page.locator("#neighbors .row")).to_be_disabled()
    page.click("#manual")
    page.fill("#mac", "02:AB:CD:EF:01:23")
    page.fill("#id", "desk")
    page.click("#form [type=submit]")
    expect(page.locator("#selected")).to_have_text("desk")
    page.click("#switch")
    expect(page.locator("#selected")).to_have_text("studio")
    expect(page.locator("#target-mac")).to_have_text(NEIGHBOR["mac"])
    page.click("#wake")
    expect(page.locator("#toast")).to_contain_text("studio")
    assert wakes == ["/api/devices/studio/wake"]
    page.click("#theme")
    expect(page.locator("html")).to_have_attribute("data-theme", "dark")
    page.click("#pair")
    page.click("#reveal")
    expect(page.locator("#token")).to_have_value("ab" * 32)
    page.keyboard.press("Escape")
    expect(page.locator("#token")).to_have_value("")

    offline = True
    page.click("#reload")
    expect(page.locator("#retry")).to_be_visible()
    assert page.locator("#dashboard").evaluate("el => el.inert")
    offline = False
    page.click("#retry")
    expect(page.locator("#error")).to_be_hidden()
    expect(page.locator("#selected")).to_have_text("studio")
    for width in (1024, 720, 390, 320):
        page.set_viewport_size(dict(width=width, height=740))
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth"), width
    page.click("#edit")
    page.fill("#id", "office")
    page.click("#form [type=submit]")
    expect(page.locator("#selected")).to_have_text("office")
    page.on("dialog", lambda dialog: dialog.accept())
    for _ in range(2):
        page.click("#edit")
        page.click("#remove")
        expect(page.locator("#editor")).to_be_hidden()
    page.click("#wake")
    expect(page.locator("#editor")).to_be_visible()
    assert len(wakes) == 1 and not errors, errors


if __name__ == "__main__":
    with sync_playwright() as p:
        browser = p.chromium.launch(executable_path=shutil.which("chromium") or shutil.which("google-chrome"))
        try:
            exercise(browser)
            print("OK: fnOS selection, wake target, LAN fill, token, recovery, responsive layout and empty state")
        finally:
            browser.close()
