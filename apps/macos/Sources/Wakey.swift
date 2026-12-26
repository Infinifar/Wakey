import AppKit
import SwiftUI

@main
@MainActor
enum Wakey {
    static func main() {
        let app = NSApplication.shared
        let delegate = AppDelegate()
        app.delegate = delegate
        app.setActivationPolicy(.regular)
        withExtendedLifetime(delegate) { app.run() }
    }
}

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate, NSMenuDelegate {
    private let preview = CommandLine.arguments.dropFirst().first == "--ui-smoke"
    private lazy var model = Model(preview: preview)
    private var window: NSWindow!
    private var item: NSStatusItem!
    private var monitor: Timer?

    func applicationDidFinishLaunching(_ notification: Notification) {
        let view = NSHostingView(rootView: Dashboard(model: model))
        window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 984, height: 640),
                          styleMask: [.titled, .closable, .miniaturizable, .resizable],
                          backing: .buffered, defer: false)
        window.title = "Wakey"
        window.isReleasedWhenClosed = false
        window.contentView = view
        window.contentMinSize = NSSize(width: 910, height: 620)
        window.setContentSize(NSSize(width: 984, height: 640))
        window.center()
        installMenus()
        show()
        if preview {
            DispatchQueue.main.async { self.smokeTest() }
        } else {
            monitor = Timer.scheduledTimer(timeInterval: 1, target: self, selector: #selector(tick),
                                           userInfo: nil, repeats: true)
        }
    }

    private func installMenus() {
        let main = NSMenu()
        let app = NSMenu(title: "Wakey")
        let edit = NSMenu(title: model.t("编辑", "Edit"))
        for menu in [app, edit] {
            let parent = NSMenuItem()
            parent.submenu = menu
            main.addItem(parent)
        }
        app.addItem(withTitle: model.t("关闭窗口", "Close Window"), action: #selector(NSWindow.performClose(_:)), keyEquivalent: "w")
        app.addItem(withTitle: model.t("退出 Wakey", "Quit Wakey"), action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        edit.addItem(withTitle: model.t("撤销", "Undo"), action: Selector(("undo:")), keyEquivalent: "z")
        edit.addItem(withTitle: model.t("重做", "Redo"), action: Selector(("redo:")), keyEquivalent: "Z")
        edit.addItem(.separator())
        edit.addItem(withTitle: model.t("剪切", "Cut"), action: #selector(NSText.cut(_:)), keyEquivalent: "x")
        edit.addItem(withTitle: model.t("复制", "Copy"), action: #selector(NSText.copy(_:)), keyEquivalent: "c")
        edit.addItem(withTitle: model.t("粘贴", "Paste"), action: #selector(NSText.paste(_:)), keyEquivalent: "v")
        edit.addItem(withTitle: model.t("全选", "Select All"), action: #selector(NSText.selectAll(_:)), keyEquivalent: "a")
        NSApp.mainMenu = main

        item = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
        item.button?.image = NSImage(systemSymbolName: "power.circle.fill", accessibilityDescription: "Wakey")
        item.button?.toolTip = "Wakey"
        let menu = NSMenu()
        menu.delegate = self
        menu.autoenablesItems = false
        item.menu = menu
    }

    func menuNeedsUpdate(_ menu: NSMenu) {
        menu.removeAllItems()
        func add(_ name: String, _ selector: Selector? = nil) -> NSMenuItem {
            let entry = menu.addItem(withTitle: name, action: selector, keyEquivalent: "")
            entry.target = self
            entry.isEnabled = selector != nil
            return entry
        }
        _ = add(model.t("打开 Wakey", "Open Wakey"), #selector(show))
        menu.addItem(.separator())
        let mode = model.agent.active && model.simulate ? model.t("（模拟）", " (simulation)") : ""
        _ = add("Agent · " + model.status(model.agent) + mode)
        _ = add("Bridge · " + model.status(model.bridge))
        for (index, device) in model.devices.enumerated() where !device.mac.isEmpty {
            let action = add(model.t("唤醒 ", "Wake ") + device.id, #selector(wake(_:)))
            action.tag = index
            action.isEnabled = !model.busy && !model.coolingDown
        }
        menu.addItem(.separator())
        _ = add(model.t("设置", "Settings"), #selector(settings))
        _ = add(model.t("退出 Wakey", "Quit Wakey"), #selector(quit))
    }

    @objc private func settings() { model.showSettings(); show() }
    @objc private func quit() { NSApp.terminate(nil) }
    @objc private func tick() { model.poll() }
    @objc private func wake(_ sender: NSMenuItem) {
        if model.devices.indices.contains(sender.tag) { model.wake(model.devices[sender.tag]) }
    }

    @objc private func show() {
        if window.isMiniaturized { window.deminiaturize(nil) }
        window.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
        model.refreshLogin()
    }

    func applicationDidBecomeActive(_ notification: Notification) { model.refreshLogin() }
    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        show()
        return true
    }
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { false }
    func applicationWillTerminate(_ notification: Notification) {
        monitor?.invalidate()
        if !preview { model.quit() }
    }

    // CI always uses a fresh, isolated directory and never registers a login item.
    private func smokeTest() {
        do {
            let out = URL(fileURLWithPath: CommandLine.arguments[2], isDirectory: true)
            try FileManager.default.createDirectory(at: out, withIntermediateDirectories: true)
            let dir = out.appendingPathComponent("config").path
            let loaded = Request(op: "load", directory: dir).send()
            precondition(loaded.computer?.allow == ["lock"] && loaded.hasKey == false)
            let agent = Request(op: "agent", computer: model.computer, start: false, simulate: true).send()
            let bridge = Request(op: "bridge", devices: model.devices, start: false).send()
            precondition(agent.error == nil && bridge.error == nil)
            precondition(Request(op: "status").send().agent?.active == false)
            precondition(Request(op: "quit").send().error == nil)
            precondition(item.button?.image != nil)
            window.close()
            show()
            precondition(window.isVisible && model.page == .computer)
            model.page = .bridge
            model.showSettings()
            precondition(model.page == .settings)
            model.back()
            precondition(model.page == .bridge)
            for (page, theme, file) in [(Page.computer, Appearance.dark, "computer"),
                                         (.bridge, .light, "bridge"), (.settings, .dark, "settings")] {
                model.page = page
                model.appearance = theme
                RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.45))
                let view = window.contentView!
                view.layoutSubtreeIfNeeded()
                view.displayIfNeeded()
                let rep = view.bitmapImageRepForCachingDisplay(in: view.bounds)!
                view.cacheDisplay(in: view.bounds, to: rep)
                let png = rep.representation(using: .png, properties: [:])!
                precondition(png.count > 12000)
                try png.write(to: out.appendingPathComponent("macos-\(file).png"))
            }
            exit(0)
        } catch {
            fputs("Wakey UI smoke test failed: \(error)\n", stderr)
            exit(1)
        }
    }
}
