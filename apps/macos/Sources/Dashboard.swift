import SwiftUI
import ServiceManagement

struct Dashboard: View {
    @ObservedObject var model: Model
    @Environment(\.colorScheme) private var system

    var body: some View {
        let preference = model.appearance
        let scheme: ColorScheme = preference == .system ? system : (preference == .dark ? .dark : .light)
        Home(m: model, c: Palette(dark: scheme == .dark))
            .environment(\.colorScheme, scheme)
    }
}

private struct Home: View {
    @ObservedObject var m: Model
    let c: Palette
    @State private var confirmLive = false
    @State private var confirmStartup = false
    @State private var confirmRemove = false

    private var local: Bool { m.page == .computer }
    private var current: ServiceState { local ? m.agent : m.bridge }
    private var blocked: String? { local ? m.agentError : m.bridgeError }
    private func t(_ zh: String, _ en: String) -> String { m.t(zh, en) }

    var body: some View {
        VStack(spacing: 21) {
            header
            Group {
                if m.page == .settings { settings }
                else {
                    HStack(spacing: 22) {
                        overview.frame(width: 316)
                        if local { agentPanel } else { bridgePanel }
                    }
                    .disabled(m.busy || blocked != nil)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            footer
        }
        .padding(.horizontal, 24).padding(.vertical, 19)
        .frame(minWidth: 910, minHeight: 620)
        .background(c.canvas)
        .foregroundColor(c.ink)
        .font(.system(size: 14))
        .buttonStyle(PressStyle())
        .tint(c.primary)
        .alert(t("操作失败", "Operation failed"), isPresented: Binding(
            get: { m.failure != nil }, set: { if !$0 { m.failure = nil } }
        )) {
            Button(t("好", "OK")) { m.failure = nil }
        } message: { Text(m.failure ?? "") }
        .alert(t("启用真实远程操作？", "Allow real remote actions?"), isPresented: $confirmLive) {
            Button(t("取消", "Cancel"), role: .cancel) {}
            Button(t("确认启动", "Start"), role: .destructive) { m.save(.computer, start: true) }
        } message: {
            Text(t("配对设备将能执行勾选的操作。关机或重启可能导致未保存的数据丢失。",
                   "Paired clients can perform the selected actions. Shutdown and restart can discard unsaved work."))
        }
        .alert(t("每次启动都允许真实操作？", "Allow remote actions on every launch?"), isPresented: $confirmStartup) {
            Button(t("取消", "Cancel"), role: .cancel) {}
            Button(t("确认授权", "Allow"), role: .destructive) { m.setStartup(live: true) }
        } message: {
            Text(m.computer.id + " · " + m.computer.allow.joined(separator: ", ") + "\n" +
                 t("持有控制密钥的设备可执行上述操作，关机或重启可能导致未保存的数据丢失。",
                   "Paired devices can perform these actions. Unsaved work may be lost."))
        }
        .alert(t("移除此设备？", "Remove this device?"), isPresented: $confirmRemove) {
            Button(t("取消", "Cancel"), role: .cancel) {}
            Button(t("移除", "Remove"), role: .destructive) {
                let old = m.selected
                m.selected = 0
                m.devices.remove(at: old)
                m.notice(t("保存后生效", "Save to apply"))
            }
        } message: { Text(m.devices[m.selected].id) }
    }

    private var header: some View {
        HStack(spacing: 10) {
            if m.page == .settings {
                iconButton("arrow.left", t("返回", "Back")) { m.back() }
                    .keyboardShortcut(.cancelAction)
                Text(t("设置", "Settings")).font(.system(size: 23, weight: .medium))
                Spacer()
            } else {
                Image(nsImage: NSApp.applicationIconImage).resizable().frame(width: 46, height: 46)
                Text("Wakey").font(.system(size: 25, weight: .medium, design: .rounded))
                Spacer()
                HStack(spacing: 0) {
                    tab(.computer, "desktopcomputer", t("本机控制", "This Mac"))
                    tab(.bridge, "network", t("唤醒桥接", "Wake bridge"))
                }.padding(4).background(c.card, in: Capsule())
                Spacer()
            }
            Button(m.chinese ? "EN" : "中") { m.chinese.toggle() }
                .frame(width: 42, height: 40).background(c.card, in: Capsule())
                .help(t("切换到英语", "Switch to Chinese"))
            Menu {
                Button(t("跟随系统", "System")) { m.appearance = .system }
                Button(t("浅色", "Light")) { m.appearance = .light }
                Button(t("深色", "Dark")) { m.appearance = .dark }
            } label: {
                Image(systemName: m.appearance == .system ? "circle.lefthalf.filled" : (c.dark ? "moon" : "sun.max"))
                    .font(.system(size: 17)).frame(width: 40, height: 40).background(c.card, in: Circle())
            }.menuStyle(.borderlessButton).menuIndicator(.hidden).fixedSize().help(t("外观", "Appearance"))
            iconButton("folder", t("打开配置目录", "Show configuration folder")) {
                NSWorkspace.shared.open(m.directory)
            }
            if m.page != .settings {
                iconButton("slider.horizontal.3", t("设置", "Settings")) { m.showSettings() }
                    .keyboardShortcut(",", modifiers: .command)
            }
        }
    }

    private func tab(_ page: Page, _ icon: String, _ title: String) -> some View {
        Button {
            withAnimation(.easeInOut(duration: 0.16)) { m.page = page }
        } label: {
            Label(title, systemImage: icon)
                .font(.system(size: 14, weight: .medium))
                .foregroundColor(m.page == page ? c.primary : c.muted)
                .frame(width: 138, height: 40)
                .background(m.page == page ? c.selected : .clear, in: Capsule())
        }
    }

    private func iconButton(_ icon: String, _ title: String, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Image(systemName: icon).font(.system(size: 17))
                .frame(width: 40, height: 40).background(c.card, in: Circle())
        }.help(title).accessibilityLabel(title)
    }

    private func pill(_ title: String, primary: Bool = false, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Text(title).font(.system(size: 14, weight: .medium))
                .foregroundColor(primary ? c.onPrimary : c.primary)
                .padding(.horizontal, 20).frame(height: primary ? 44 : 36)
                .background(primary ? c.primary : c.selected, in: Capsule())
        }
    }

    private var overview: some View {
        let keyReady = local ? m.hasKey : m.hasToken
        let title = local
            ? (current.active ? t("停止控制", "Stop") : t("保存并启动", "Save & start"))
            : (m.coolingDown ? t("已发送", "Sent") : t("唤醒", "Wake"))
        return VStack(spacing: 16) {
            FlowerButton(colors: c, text: title, stop: local && current.active) {
                if !local { m.wake(m.devices[m.selected]) }
                else if current.active { m.stop(.computer) }
                else if m.simulate { m.save(.computer, start: true) }
                else { confirmLive = true }
            }
            .disabled(!local && m.coolingDown)
            .frame(maxHeight: .infinity)
            HStack(spacing: 12) {
                summary("desktopcomputer", local ? t("本机设备", "This Mac") : t("所选设备", "Target"),
                        local ? m.computer.id : m.devices[m.selected].id)
                summary(current.active ? "wifi" : "wifi.slash", t("服务状态", "Service"), m.status(current), status: true)
            }.frame(height: 118)
            HStack {
                VStack(alignment: .leading, spacing: 12) {
                    heading("key", local ? t("控制密钥", "Control key") : t("桥接令牌", "Bridge token"))
                    Text(keyReady ? t("点击复制到剪贴板", "Click to copy")
                         : t("首次保存时自动生成", "Created on first save"))
                        .font(.system(size: 13)).foregroundColor(c.muted)
                }
                Spacer()
                iconButton("doc.on.doc", t("复制", "Copy")) { m.copySecret(agent: local) }
                    .disabled(!keyReady).opacity(keyReady ? 1 : 0.45)
            }.padding(.horizontal, 20).frame(height: 102).tile(c.card)
        }
    }

    private func summary(_ icon: String, _ title: String, _ value: String, status: Bool = false) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            Image(systemName: icon).font(.system(size: 20)).padding(.bottom, 5)
            Text(title).font(.system(size: 13)).foregroundColor(c.muted)
            if status {
                Text(value).font(.system(size: 13, weight: .medium))
                    .padding(.horizontal, 10).frame(height: 24)
                    .foregroundColor(current.active ? c.good : c.muted).background(c.field, in: Capsule())
            } else {
                Text(value.isEmpty ? "—" : value).font(.system(size: 20, weight: .medium))
                    .lineLimit(1).truncationMode(.middle).help(value)
            }
        }.padding(.horizontal, 16).frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading).tile(c.card)
    }

    private func heading(_ icon: String, _ title: String) -> some View {
        HStack(spacing: 9) {
            Image(systemName: icon).foregroundColor(c.primary)
            Text(title)
        }.font(.system(size: 17, weight: .medium))
    }

    private var network: some View {
        HStack {
            heading("point.3.connected.trianglepath.dotted", t("网络信息", "Network details"))
            Spacer()
            if current.active {
                Text(current.endpoint ?? "").font(.system(size: 13)).foregroundColor(c.muted)
            } else {
                pill(t("仅保存", "Save")) { m.save(m.page, start: false) }
            }
        }.frame(height: 36)
    }

    private func field(_ label: String, _ value: Binding<String>, _ hint: String) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(label).font(.system(size: 13)).foregroundColor(c.muted)
            TextField("", text: value, prompt: Text(hint))
                .textFieldStyle(.plain).font(.system(size: 15))
                .accessibilityLabel(label)
                .padding(.horizontal, 13).frame(height: 44).tile(c.field, radius: 15)
                .disabled(current.active)
        }.frame(maxWidth: .infinity)
    }

    private var agentPanel: some View {
        VStack(spacing: 0) {
            VStack(spacing: 20) {
                network
                HStack(spacing: 16) {
                    field(t("设备 ID", "Device ID"), $m.computer.id, "studio")
                    field(t("本机 IP 和端口", "Local IP and port"), $m.computer.listen, "192.168.1.20:8788")
                }
            }.padding(21).tile(c.card)
            Spacer(minLength: 16)
            HStack {
                Text(t("允许的远程操作", "Allowed remote actions")).font(.system(size: 17, weight: .medium))
                Spacer()
                Text("\(m.computer.allow.count) / 4").foregroundColor(c.muted)
            }.padding(.horizontal, 4).padding(.bottom, 14)
            HStack(spacing: 12) {
                permission("shutdown", "power", t("关机", "Shut down"))
                permission("restart", "arrow.counterclockwise", t("重启", "Restart"))
                permission("sleep", "moon", t("睡眠", "Sleep"))
                permission("lock", "lock", t("锁屏", "Lock"))
            }.disabled(m.agent.active)
            Spacer(minLength: 16)
            HStack {
                VStack(alignment: .leading, spacing: 12) {
                    heading(m.simulate ? "checkmark.shield" : "exclamationmark.shield", t("模拟模式", "Simulation"))
                    Text(m.simulate ? t("仅验证配对和请求，不执行电源操作。", "Check pairing without performing actions.")
                         : t("配对设备可以执行勾选的操作。", "Paired devices can perform the selected actions."))
                        .font(.system(size: 13)).foregroundColor(m.simulate ? c.muted : c.alert)
                }
                Spacer()
                Toggle(t("模拟模式", "Simulation"), isOn: $m.simulate)
                    .labelsHidden().toggleStyle(.switch).disabled(m.agent.active)
            }.padding(.horizontal, 22).frame(height: 102).tile(c.card)
        }
    }

    private func permission(_ key: String, _ icon: String, _ title: String) -> some View {
        let enabled = m.computer.allow.contains(key)
        return Button {
            if enabled { m.computer.allow.removeAll { $0 == key } }
            else { m.computer.allow.append(key) }
        } label: {
            VStack(spacing: 11) {
                Image(systemName: icon).font(.system(size: 24)).frame(height: 27)
                Text(title)
            }.frame(maxWidth: .infinity).frame(height: 106)
                .foregroundColor(enabled ? c.primary : c.ink)
                .overlay(alignment: .topTrailing) {
                    if enabled { Image(systemName: "checkmark.circle.fill").foregroundColor(c.primary).padding(11) }
                }
                .tile(enabled ? c.selected : c.card)
        }.accessibilityAddTraits(enabled ? .isSelected : [])
    }

    // Selection can change while SwiftUI is ending an edit. Never retain an
    // array subscript in a TextField binding across removal.
    private func deviceField(_ key: WritableKeyPath<Device, String>) -> Binding<String> {
        let i = m.selected
        return Binding(get: { m.devices.indices.contains(i) ? m.devices[i][keyPath: key] : "" },
                       set: { if m.devices.indices.contains(i) { m.devices[i][keyPath: key] = $0 } })
    }

    private var bridgePanel: some View {
        let i = m.selected
        let control = Binding<String>(get: { m.devices.indices.contains(i) ? m.devices[i].control ?? "" : "" },
            set: { if m.devices.indices.contains(i) { m.devices[i].control = $0.isEmpty ? nil : $0 } })
        return VStack(spacing: 16) {
            VStack(spacing: 14) {
                network
                HStack {
                    Picker(t("设备", "Device"), selection: $m.selected) {
                        ForEach(m.devices.indices, id: \.self) { index in
                            Text(m.devices[index].id).tag(index)
                        }
                    }.labelsHidden().pickerStyle(.menu).controlSize(.large)
                    iconButton("plus", t("添加设备", "Add device")) {
                        var next = m.devices.count + 1
                        while m.devices.contains(where: { $0.id == "desk\(next)" }) { next += 1 }
                        let target = m.devices[i].destination
                        m.devices.append(Device(id: "desk\(next)", destination: target))
                        m.selected = m.devices.count - 1
                    }.disabled(m.bridge.active)
                    iconButton("trash", t("移除设备", "Remove device")) { confirmRemove = true }
                        .disabled(m.devices.count < 2 || m.bridge.active)
                        .opacity(m.devices.count < 2 || m.bridge.active ? 0.35 : 1)
                }
                Spacer(minLength: 0)
                HStack(spacing: 16) {
                    field(t("设备 ID", "Device ID"), deviceField(\.id), "desk")
                    field(t("目标 MAC 地址", "Target MAC address"), deviceField(\.mac), "02:12:34:56:78:90")
                }
                Spacer(minLength: 0)
                HStack(spacing: 16) {
                    field(t("广播地址和端口", "Broadcast IP and port"), deviceField(\.destination), "192.168.1.255:9")
                    field(t("控制地址（可选）", "Control address (optional)"), control, "192.168.1.20:8788")
                }
                Spacer(minLength: 0)
            }.padding(21).tile(c.card)
            HStack {
                VStack(alignment: .leading, spacing: 12) {
                    Text("127.0.0.1:8787").font(.system(size: 16, design: .rounded))
                    Text(t("手机使用你提供的 HTTPS 地址。", "Use your HTTPS endpoint on Android."))
                        .font(.system(size: 13)).foregroundColor(c.muted)
                }
                Spacer()
                if m.bridge.active { pill(t("停止桥接", "Stop bridge"), primary: true) { m.stop(.bridge) } }
                else { pill(t("保存并启动", "Save & start"), primary: true) { m.save(.bridge, start: true) } }
            }.padding(.horizontal, 22).frame(height: 102).tile(c.card)
        }
    }

    private var settings: some View {
        HStack(spacing: 20) {
            VStack(alignment: .leading, spacing: 14) {
                heading("power", t("启动设置", "Startup"))
                Toggle(t("登录 Mac 时打开 Wakey", "Open Wakey at login"), isOn: Binding(
                    get: { m.login == .enabled || m.login == .requiresApproval }, set: { m.setLogin($0) }))
                if m.login == .requiresApproval {
                    pill(t("在系统设置中允许登录项", "Approve in System Settings")) {
                        SMAppService.openSystemSettingsLoginItems()
                    }
                }
                Divider()
                Group {
                    Toggle(t("启动本机控制", "Start Wakey Agent"), isOn: Binding(
                        get: { m.resumeAgent }, set: { m.setStartup(agent: $0) }))
                        .disabled(!m.resumeAgent && (!m.hasKey || m.agentError != nil))
                    Toggle(t("自启时允许真实操作", "Allow real actions on startup"), isOn: Binding(
                        get: { m.resumeLive }, set: { if $0 { confirmStartup = true } else { m.setStartup(live: false) } }))
                        .disabled(!m.resumeAgent)
                    Toggle(t("启动唤醒桥接", "Start wake bridge"), isOn: Binding(
                        get: { m.resumeBridge }, set: { m.setStartup(bridge: $0) }))
                        .disabled(!m.resumeBridge && (!m.hasToken || m.bridgeError != nil))
                }.disabled(m.busy)
                Text(t("服务开关下次打开 Wakey 时生效。默认只模拟操作，修改配置或密钥后需重新授权。",
                       "Changes apply next launch. Agent simulates by default. Changing its settings or key requires new approval."))
                    .foregroundColor(c.muted).lineSpacing(3).fixedSize(horizontal: false, vertical: true)
                Spacer()
                pill(t("打开配置目录", "Open configuration folder")) { NSWorkspace.shared.open(m.directory) }
            }.toggleStyle(.switch).padding(26).frame(maxWidth: .infinity, alignment: .leading).tile(c.card)
            VStack(alignment: .leading, spacing: 18) {
                heading("desktopcomputer", t("本机控制 · Wakey Agent", "This Mac · Wakey Agent"))
                Text(t("允许手机锁屏、睡眠、重启或关闭本机。先用模拟模式配对，将地址和设备 ID 填到桥接端，把控制密钥复制到手机。",
                       "Allow your phone to lock, sleep, restart or shut down this Mac. Test pairing first. Put the ID and address on the bridge and the key on Android."))
                Text(t("执行真实操作时，按系统提示允许自动化。锁屏可能还需要辅助功能权限。",
                       "Allow Automation when prompted. Locking may also require Accessibility."))
                Divider()
                heading("network", t("唤醒桥接", "Wake bridge"))
                Text(t("填入目标 MAC 和广播地址，点击花形按钮即可发送唤醒包。手机连接需启动桥接，使用自己的 HTTPS 入口和桥接令牌。",
                       "Enter the MAC and broadcast address, then click Wake. For Android, start the bridge and use your own HTTPS endpoint and bridge token."))
                Spacer()
                Text(t("关闭窗口后服务继续运行。请从菜单栏退出 Wakey。", "Closing this window keeps services running. Quit from the menu bar."))
            }.foregroundColor(c.muted).lineSpacing(4).padding(26).frame(maxWidth: .infinity, alignment: .leading).tile(c.card)
        }
    }

    private var footer: some View {
        HStack(spacing: 10) {
            Circle().fill(m.agent.active ? c.good : c.muted).frame(width: 8, height: 8)
            Text("Agent · " + m.status(m.agent))
            Circle().fill(m.bridge.active ? c.good : c.muted).frame(width: 8, height: 8).padding(.leading, 9)
            Text("Bridge · " + m.status(m.bridge))
            if m.page != .settings, let error = blocked {
                Text(error).foregroundColor(c.alert).help(error)
            } else {
                Text(m.message.isEmpty ? t("关闭窗口后，Wakey 仍在菜单栏运行。", "Wakey stays in the menu bar when you close this window.") : m.message)
                    .foregroundColor(m.message.isEmpty ? c.muted : c.primary).padding(.leading, 12)
            }
            Spacer()
            Text("v" + (Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? ""))
        }.font(.system(size: 13)).foregroundColor(c.muted).lineLimit(1)
    }
}
