import AppKit
import ServiceManagement
import SwiftUI

enum Page: CaseIterable { case computer, bridge, settings }
enum Appearance: Int { case system, light, dark }

@MainActor
final class Model: ObservableObject {
    @Published var page: Page = .computer
    private var returnPage: Page = .computer

    func showSettings() {
        if page != .settings { returnPage = page }
        page = .settings
        refreshLogin()
    }

    func back() { page = returnPage }
    @Published var appearance: Appearance = .system {
        didSet { preferences?.set(appearance.rawValue, forKey: "appearance") }
    }
    @Published var chinese = Locale.preferredLanguages.first?.hasPrefix("zh") == true {
        didSet { preferences?.set(chinese, forKey: "chinese") }
    }
    @Published var login: SMAppService.Status = .notRegistered
    @Published private(set) var resumeAgent = false
    @Published private(set) var resumeBridge = false
    @Published private(set) var resumeLive = false
    @Published var computer = Computer()
    @Published var devices = [Device(id: "desk")]
    @Published var selected = 0
    @Published var simulate = true
    @Published var hasKey = false
    @Published var hasToken = false
    @Published var agent = ServiceState()
    @Published var bridge = ServiceState()
    @Published var message = ""
    @Published var failure: String?
    @Published var busy = false
    @Published var coolingDown = false
    let directory = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
        .appendingPathComponent("Wakey", isDirectory: true)
    private(set) var agentError: String?
    private(set) var bridgeError: String?
    private let preferences: UserDefaults?
    private var noticeID = 0
    private var polling = false
    private let queue = DispatchQueue(label: "io.github.infinifar.Wakey.services")

    init(preview: Bool) {
        preferences = preview ? nil : .standard
        if preview {
            chinese = true
            computer = Computer(id: "STUDIO", listen: "192.168.1.20:8788")
            devices = [Device(id: "LEGION16", mac: "02:83:41:CA:0A:5A",
                              destination: "192.168.1.255:9", control: "192.168.1.24:8788")]
            return
        }
        appearance = Appearance(rawValue: preferences?.integer(forKey: "appearance") ?? 0) ?? .system
        chinese = preferences?.object(forKey: "chinese") as? Bool ?? chinese
        refreshLogin()
        let initial = Request(op: "load", directory: directory.path).send()
        agentError = initial.error ?? initial.agentError
        bridgeError = initial.error ?? initial.bridgeError
        if let pc = initial.computer { computer = pc }
        if let list = initial.devices, !list.isEmpty { devices = list }
        hasKey = initial.hasKey == true
        hasToken = initial.hasToken == true
        let settings = Request(op: "startup").send()
        if let error = settings.error { failure = error; return }
        // Existing installations may still have simulation preferences in UserDefaults.
        resumeAgent = settings.resumeAgent ?? (preferences?.bool(forKey: "resumeAgent") == true)
        resumeBridge = settings.resumeBridge ?? (preferences?.bool(forKey: "resumeBridge") == true)
        resumeLive = settings.live == true
        if resumeAgent && agentError == nil {
            perform(Request(op: "resumeAgent")) { response in
                self.agent = ServiceState(endpoint: "")
                self.simulate = response.live != true
                self.resumeLive = !self.simulate
            }
        }
        if resumeBridge && bridgeError == nil {
            perform(Request(op: "resumeBridge")) { _ in self.bridge = ServiceState(endpoint: "") }
        }
    }

    func t(_ zh: String, _ en: String) -> String { chinese ? zh : en }

    func status(_ state: ServiceState) -> String {
        if state.error != nil { return t("启动失败", "Failed") }
        guard let endpoint = state.endpoint else { return t("已停止", "Stopped") }
        return endpoint.isEmpty ? t("启动中", "Starting") : t("运行中", "Running")
    }

    func refreshLogin() {
        if preferences != nil { login = SMAppService.mainApp.status }
    }

    func setLogin(_ enabled: Bool) {
        guard preferences != nil else { return }
        defer { refreshLogin() }
        do {
            if enabled { try SMAppService.mainApp.register() }
            else { try SMAppService.mainApp.unregister() }
        } catch { failure = error.localizedDescription }
    }

    func setStartup(agent: Bool? = nil, bridge: Bool? = nil, live: Bool? = nil) {
        let request = Request(op: "setStartup", computer: live == true ? computer : nil,
            agent: agent ?? resumeAgent, bridge: bridge ?? resumeBridge, live: live ?? resumeLive)
        perform(request) { response in
            self.resumeAgent = response.resumeAgent == true
            self.resumeBridge = response.resumeBridge == true
            self.resumeLive = response.live == true
            self.preferences?.removeObject(forKey: "resumeAgent")
            self.preferences?.removeObject(forKey: "resumeBridge")
            self.notice(self.t("启动设置已保存", "Startup settings saved"))
        }
    }

    func notice(_ text: String) {
        message = text
        noticeID += 1
        let id = noticeID
        DispatchQueue.main.asyncAfter(deadline: .now() + 4) {
            if self.noticeID == id { self.message = "" }
        }
    }

    private var pending = 0

    private func perform(_ request: Request, then: @escaping (Reply) -> Void) {
        guard preferences != nil else { return }
        pending += 1
        busy = true
        queue.async {
            let result = request.send()
            DispatchQueue.main.async {
                self.pending -= 1
                self.busy = self.pending > 0
                if let error = result.error { self.failure = error }
                else { then(result) }
            }
        }
    }

    func save(_ role: Page, start: Bool) {
        let local = role == .computer
        guard (local ? agentError : bridgeError) == nil else { return }
        let request = local
            ? Request(op: "agent", computer: computer, start: start, simulate: simulate)
            : Request(op: "bridge", devices: devices, start: start)
        perform(request) { _ in
            let state = ServiceState(endpoint: start ? "" : nil)
            if local {
                self.hasKey = true
                if self.resumeLive {
                    self.perform(Request(op: "startup")) { self.resumeLive = $0.live == true }
                }
                self.agent = state
            } else {
                self.hasToken = true
                self.bridge = state
            }
            if start { self.poll() }
            else { self.notice(self.t("配置已保存", "Saved")) }
        }
    }

    func stop(_ role: Page) {
        let local = role == .computer
        perform(Request(op: local ? "stopAgent" : "stopBridge")) { _ in
            if local {
                self.agent = ServiceState()
                self.simulate = true
            } else { self.bridge = ServiceState() }
            self.notice(self.t("服务已停止", "Stopped"))
        }
    }

    func poll() {
        guard !polling, agent.active || bridge.active else { return }
        polling = true
        queue.async {
            let result = Request(op: "status").send()
            DispatchQueue.main.async {
                self.polling = false
                if let error = result.error { self.failure = error }
                if let next = result.agent, next != self.agent, self.agent.active {
                    self.agent = next
                    if let error = next.error { self.simulate = true; self.failure = error }
                }
                if let next = result.bridge, next != self.bridge, self.bridge.active {
                    self.bridge = next
                    if let error = next.error { self.failure = error }
                }
            }
        }
    }

    func wake(_ device: Device) {
        guard !coolingDown, !busy else { return }
        perform(Request(op: "wake", device: device)) { _ in
            self.coolingDown = true
            self.notice(self.t("已发送唤醒包", "Wake packet sent") + " · " + device.id)
            DispatchQueue.main.asyncAfter(deadline: .now() + 3) { self.coolingDown = false }
        }
    }

    func copySecret(agent: Bool) {
        perform(Request(op: agent ? "key" : "token")) { response in
            guard let secret = response.secret else { return }
            let board = NSPasteboard.general
            board.clearContents()
            board.setString(secret, forType: .string)
            let change = board.changeCount
            self.notice(self.t("已复制，60 秒后清空", "Copied for 60 seconds"))
            DispatchQueue.main.asyncAfter(deadline: .now() + 60) {
                if board.changeCount == change { board.clearContents() }
            }
        }
    }

    func quit() {
        queue.sync { _ = Request(op: "quit").send() }
    }
}
