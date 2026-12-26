import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ApplicationWindow {
    id: win
    LayoutMirroring.enabled: Qt.application.layoutDirection === Qt.RightToLeft
    LayoutMirroring.childrenInherit: true
    width: 984
    height: 654
    minimumWidth: 720
    minimumHeight: 500
    visible: true
    title: "Wakey"
    readonly property var c: bridge.colors
    readonly property var w: bridge.words
    readonly property var devices: bridge.profiles
    readonly property bool compact: width < 840 || height < 613
    readonly property color surface: c.lighter_background
    readonly property color tint: Qt.tint(surface, Qt.alpha(c.accent, 0.18))
    readonly property color onAccent: {
        const color = Qt.color(c.accent)
        const linear = channel => channel <= 0.04045 ? channel / 12.92 : Math.pow((channel + 0.055) / 1.055, 2.4)
        const luminance = 0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
        return luminance > 0.20 ? "#07122c" : "#ffffff"
    }
    readonly property color emphasis: Qt.tint(c.accent, Qt.alpha(c.bright_foreground, 0.25))
    property bool settings: false
    property string chosenId: ""
    readonly property var device: devices.find(d => d.id === chosenId) || devices[0] || null
    property string notice: ""
    color: c.background
    font.pixelSize: 13

    component Caption: Text {
        color: win.c.foreground
        font.pixelSize: 13
        elide: Text.ElideRight
        textFormat: Text.PlainText
    }

    component Tool: Button {
        id: tool
        property string glyph
        property bool filled: false
        property color ink: filled ? win.onAccent : win.c.bright_foreground
        implicitWidth: 38
        implicitHeight: 38
        padding: 9
        focusPolicy: Qt.StrongFocus
        background: Rectangle {
            radius: width / 2
            color: tool.filled ? win.c.accent : tool.hovered || tool.down ? win.tint : "transparent"
            opacity: tool.down ? 0.72 : 1
            border.width: tool.visualFocus ? 1 : 0
            border.color: win.c.accent
        }
        contentItem: Icon { name: tool.glyph; ink: tool.ink }
        Accessible.name: text
        ToolTip.visible: hovered
        ToolTip.text: text
    }

    component KeyButton: Button {
        id: keyButton
        property bool primary: false
        padding: 12
        background: Rectangle {
            radius: height / 2
            color: keyButton.primary ? win.c.accent : win.c.selection
            opacity: !keyButton.enabled ? 0.35 : keyButton.hovered ? 0.82 : 1
            border.width: keyButton.visualFocus ? 2 : 0
            border.color: win.c.bright_foreground
        }
        contentItem: Caption {
            text: keyButton.text
            horizontalAlignment: Text.AlignHCenter
            color: keyButton.primary ? win.onAccent : win.c.bright_foreground
            font.bold: true
        }
    }

    Shortcut { sequence: "Ctrl+N"; enabled: !win.settings && !confirm.visible && !add.visible && !restart.visible; onActivated: add.open() }
    Shortcut { sequence: "Ctrl+R"; onActivated: bridge.reload() }
    Shortcut { sequence: "Ctrl+Q"; onActivated: win.close() }
    Connections {
        target: desktop
        function onNotice(text) { win.notice = text; noticeTimer.restart() }
    }
    Connections {
        target: bridge
        function onReport(text) { win.notice = text; noticeTimer.restart() }
    }
    Timer { id: noticeTimer; interval: 6500; onTriggered: win.notice = "" }

    component Notice: Caption {
        text: win.notice || c.name
        font.pixelSize: 12
        font.bold: !!win.notice
        Layout.fillWidth: true
        color: win.notice ? win.emphasis : c.foreground
        Accessible.name: text
        ToolTip.visible: truncated && noticeHover.hovered
        ToolTip.text: text
        HoverHandler { id: noticeHover }
    }

    component Surface: Rectangle {
        color: win.surface
        radius: compact ? 21 : 27
        Layout.fillWidth: true
    }

    component Section: Caption {
        font.bold: true
        font.pixelSize: compact ? 15 : 17
        color: c.bright_foreground
        Layout.fillWidth: true
    }

    component Datum: ColumnLayout {
        required property string title
        required property string value
        spacing: compact ? 2 : 4
        Layout.preferredWidth: 1
        Layout.fillWidth: true
        Caption { text: parent.title; font.pixelSize: 12; Layout.fillWidth: true; horizontalAlignment: Text.AlignLeft }
        Caption {
            text: parent.value || "—"
            font.family: bridge.mono
            font.pixelSize: compact ? 12 : 14
            color: c.bright_foreground
            font.bold: true
            Layout.fillWidth: true
            horizontalAlignment: Text.AlignLeft
            ToolTip.visible: truncated && detailHover.hovered
            ToolTip.text: text
            HoverHandler { id: detailHover }
        }
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: compact ? 16 : 26
        spacing: compact ? 12 : 21
        RowLayout {
            spacing: 10
            Tool {
                objectName: "back"
                visible: win.settings
                glyph: mirrored ? "forward" : "back"
                text: w.back
                onClicked: { win.settings = false; win.notice = "" }
            }
            Image {
                visible: !win.settings
                source: logo
                Layout.preferredWidth: 42
                Layout.preferredHeight: 42
                sourceSize: Qt.size(42 * Screen.devicePixelRatio, 42 * Screen.devicePixelRatio)
                smooth: true
            }
            Caption { text: win.settings ? w.settings : "Wakey"; color: c.bright_foreground; font.pixelSize: 25; font.bold: true; font.letterSpacing: -0.9 }
            Item { Layout.fillWidth: true; visible: !compact || !win.notice }
            Notice { visible: compact && !!win.notice; horizontalAlignment: Text.AlignHCenter }
            Tool { visible: !win.settings && !bridge.online && !win.device; glyph: "play"; ink: c.accent; text: "systemctl --user start wakey"; onClicked: bridge.startService() }
            Tool { glyph: "folder"; text: "~/.config/wakey"; onClicked: bridge.openConfig() }
            Tool { visible: !win.settings; glyph: "reload"; text: "Ctrl+R"; onClicked: bridge.reload() }
            Tool {
                objectName: "settings"
                visible: !win.settings
                glyph: "settings"
                text: w.settings
                onClicked: { win.settings = true; win.notice = "" }
            }
            Tool { visible: !win.settings && !!win.device; glyph: "add"; filled: true; text: w.no_device + " · Ctrl+N"; onClicked: add.open() }
        }
        Settings {
            visible: win.settings
            Layout.fillWidth: true
            Layout.fillHeight: true
            host: win
        }
        Item {
            visible: !win.settings && !win.device
            Layout.fillWidth: true
            Layout.fillHeight: true
            ColumnLayout {
                anchors.centerIn: parent
                width: parent.width - 40
                spacing: 24
                WakeButton {
                    objectName: "firstDevice"
                    Layout.alignment: Qt.AlignHCenter
                    Layout.preferredHeight: compact ? 176 : 208
                    Layout.preferredWidth: Layout.preferredHeight
                    primary: c.accent
                    container: Qt.tint(c.background, Qt.alpha(c.accent, 0.49))
                    onPrimary: win.onAccent
                    busy: false
                    glyph: "add"
                    text: w.no_device
                    onClicked: add.open()
                }
                Caption {
                    text: [w.device_id, w.target_mac, w.broadcast].join("   ·   ")
                    Layout.fillWidth: true
                    horizontalAlignment: Text.AlignHCenter
                    wrapMode: Text.Wrap
                    font.pixelSize: 15
                }
            }
        }
        RowLayout {
            visible: !win.settings && !!win.device
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: compact ? 14 : 24
            ColumnLayout {
                Layout.preferredWidth: Math.min(350, win.width * 0.325)
                Layout.fillWidth: false
                Layout.fillHeight: true
                spacing: compact ? 12 : 18
                Item {
                    Layout.fillWidth: true
                    Layout.preferredHeight: Math.min(244, win.height * (compact ? 0.315 : 0.34))
                    WakeButton {
                        id: wake
                        objectName: "wake"
                        anchors.centerIn: parent
                        width: Math.min(parent.height - 12, parent.width - 12, 214)
                        height: width
                        primary: c.accent
                        container: Qt.tint(c.background, Qt.alpha(c.accent, 0.49))
                        onPrimary: win.onAccent
                        busy: bridge.busy
                        enabled: !busy && !!win.device && bridge.online
                        text: busy ? w.sending : w.wake
                        onClicked: bridge.submit(win.device.id, "wake", "")
                    }
                }
                Surface {
                    Layout.fillHeight: true
                    ColumnLayout {
                        anchors.fill: parent
                        anchors.margins: compact ? 10 : 14
                        spacing: compact ? 6 : 12
                        RowLayout {
                            Layout.leftMargin: 7
                            Layout.topMargin: 4
                            Layout.rightMargin: 5
                            Section { text: w.choose_device; font.pixelSize: compact ? 14 : 16 }
                            Rectangle {
                                implicitWidth: count.implicitWidth + 19
                                implicitHeight: 24
                                radius: 12
                                color: win.tint
                                Caption { id: count; anchors.centerIn: parent; text: win.devices.length; font.bold: true; color: win.emphasis }
                            }
                        }
                        ListView {
                            id: deviceList
                            objectName: "deviceList"
                            Layout.fillWidth: true
                            Layout.fillHeight: true
                            spacing: 4
                            clip: true
                            model: win.devices
                            currentIndex: Math.max(0, win.devices.findIndex(d => d.id === win.device?.id))
                            ScrollBar.vertical: ScrollBar {}
                            delegate: Button {
                                id: row
                                required property var modelData
                                readonly property bool selected: win.device?.id === modelData.id
                                width: ListView.view.width
                                height: compact ? 51 : 58
                                padding: 13
                                text: modelData.id
                                Accessible.name: text
                                Accessible.selected: selected
                                onClicked: { win.chosenId = modelData.id; win.notice = "" }
                                background: Rectangle {
                                    color: row.selected ? win.tint : row.hovered ? c.selection : "transparent"
                                    radius: compact ? 16 : 19
                                    border.width: row.visualFocus ? 2 : 0
                                    border.color: c.accent
                                }
                                contentItem: RowLayout {
                                    spacing: 13
                                    Icon { name: "display"; ink: row.selected ? win.emphasis : c.foreground; implicitWidth: 22; implicitHeight: 22 }
                                    ColumnLayout {
                                        spacing: 2
                                        Caption { text: row.modelData.id; Layout.fillWidth: true; font.bold: true; font.pixelSize: 15
                                            color: row.selected ? win.emphasis : c.bright_foreground }
                                        Caption { text: row.modelData.control ? row.modelData.control.split(":")[0] : "WoL"
                                            font.pixelSize: 11; font.family: bridge.mono; Layout.fillWidth: true }
                                    }
                                    Icon { name: "check"; visible: row.selected; ink: win.emphasis; implicitWidth: 18; implicitHeight: 18 }
                                }
                            }
                        }
                    }
                }
            }
            ColumnLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: compact ? 9 : 12
                RowLayout {
                    spacing: compact ? 10 : 14
                    Layout.preferredHeight: compact ? 104 : 130
                    Repeater {
                        model: 2
                        Surface {
                            id: tile
                            required property int index
                            readonly property bool first: index === 0
                            Layout.preferredWidth: 1
                            Layout.fillHeight: true
                            ColumnLayout {
                                anchors.fill: parent
                                anchors.margins: compact ? 11 : 18
                                spacing: compact ? 1 : 3
                                RowLayout {
                                    Icon {
                                        name: tile.first ? "display" : bridge.online ? "signal" : "noSignal"
                                        ink: tile.first ? c.bright_foreground : bridge.online ? win.emphasis : c.red
                                        implicitWidth: 26; implicitHeight: 26
                                    }
                                    Item { Layout.fillWidth: true }
                                    Tool {
                                        implicitWidth: 30; implicitHeight: 30; padding: 5
                                        objectName: tile.first ? "switchDevice" : "checkBridge"
                                        visible: !tile.first || win.devices.length > 1
                                        glyph: tile.first ? "swap" : bridge.online ? "reload" : "play"
                                        text: tile.first ? w.switch_device : bridge.online ? w.check : "systemctl --user start wakey"
                                        onClicked: {
                                            if (tile.first) {
                                                const index = (deviceList.currentIndex + 1) % win.devices.length
                                                win.chosenId = win.devices[index].id
                                                win.notice = ""
                                            } else if (bridge.online) bridge.refresh()
                                            else bridge.startService()
                                        }
                                    }
                                }
                                Item { Layout.fillHeight: true }
                                Caption { text: tile.first ? w.selected_device : w.bridge_status; Layout.fillWidth: true }
                                Caption {
                                    text: win.device?.id || "—"
                                    visible: tile.first
                                    font.pixelSize: compact ? 19 : 23
                                    horizontalAlignment: Text.AlignLeft
                                    font.bold: true
                                    color: c.bright_foreground
                                    Layout.fillWidth: true
                                    ToolTip.visible: truncated && nameHover.hovered
                                    ToolTip.text: text
                                    HoverHandler { id: nameHover }
                                }
                                Rectangle {
                                    visible: !tile.first
                                    implicitWidth: Math.min(tile.width - 38, statusText.implicitWidth + 24)
                                    implicitHeight: compact ? 24 : 28
                                    radius: height / 2
                                    color: Qt.alpha(bridge.online ? c.accent : c.red, 0.15)
                                    Caption {
                                        id: statusText
                                        text: bridge.online ? w.online : w.offline
                                        anchors.centerIn: parent
                                        width: parent.width - 18
                                        horizontalAlignment: Text.AlignHCenter
                                        font.pixelSize: 13
                                        font.bold: true
                                        color: bridge.online ? win.emphasis : c.red
                                    }
                                }
                            }
                        }
                    }
                }
                Section { text: w.power_controls; Layout.topMargin: compact ? 2 : 7 }
                RowLayout {
                    Layout.fillWidth: true
                    spacing: compact ? 8 : 12
                    Repeater {
                        model: ["shutdown", "restart", "sleep", "lock"]
                        Button {
                            id: control
                            required property string modelData
                            Layout.fillWidth: true
                            Layout.preferredWidth: 1
                            Layout.preferredHeight: compact ? 72 : 88
                            padding: 5
                            enabled: !!win.device?.control && bridge.online && !bridge.busy
                            text: w[modelData]
                            objectName: modelData
                            opacity: enabled ? 1 : 0.46
                            Accessible.name: text
                            ToolTip.visible: hovered && controlLabel.truncated
                            ToolTip.text: text
                            onClicked: {
                                confirm.verb = modelData
                                confirm.targetId = win.device.id
                                confirm.endpoint = win.device.control
                                confirm.open()
                            }
                            background: Rectangle {
                                radius: compact ? 20 : 24
                                color: control.hovered ? win.tint : win.surface
                                border.width: control.visualFocus ? 2 : 0
                                border.color: c.accent
                                scale: control.down ? 0.96 : 1
                                Behavior on scale { NumberAnimation { duration: 120 } }
                            }
                            contentItem: Column {
                                spacing: compact ? 4 : 7
                                topPadding: Math.max(0, (height - implicitContentHeight) / 2)
                                readonly property real implicitContentHeight: controlIcon.height + controlLabel.height + spacing
                                Icon { id: controlIcon; anchors.horizontalCenter: parent.horizontalCenter; name: control.modelData
                                    width: 26; height: 26; ink: c.bright_foreground; weight: 2 }
                                Caption {
                                    id: controlLabel
                                    text: control.text
                                    width: parent.width
                                    horizontalAlignment: Text.AlignHCenter
                                    font.pixelSize: compact ? 13 : 14
                                    fontSizeMode: Text.HorizontalFit
                                    minimumPixelSize: 11
                                    font.weight: Font.Medium
                                    color: c.bright_foreground
                                }
                            }
                        }
                    }
                }
                Section { text: w.network; Layout.topMargin: compact ? 2 : 7 }
                Surface {
                    Layout.fillHeight: true
                    Layout.minimumHeight: compact ? 136 : 174
                    ColumnLayout {
                        anchors.fill: parent
                        anchors.margins: compact ? 10 : 17
                        spacing: compact ? 4 : 9
                        RowLayout {
                            Icon { name: "network"; ink: c.bright_foreground }
                            Item { Layout.fillWidth: true }
                            Rectangle {
                                color: win.tint
                                radius: height / 2
                                implicitHeight: compact ? 24 : 28
                                implicitWidth: networkLabel.implicitWidth + 26
                                Caption { id: networkLabel; text: "Wake-on-LAN"; color: win.emphasis; anchors.centerIn: parent; font.pixelSize: 12; font.bold: true }
                            }
                        }
                        GridLayout {
                            Layout.fillHeight: true
                            Layout.fillWidth: true
                            columns: 2
                            columnSpacing: 14
                            rowSpacing: compact ? 4 : 9
                            Datum { title: w.target_mac; value: win.device?.mac || "" }
                            Datum { title: w.broadcast; value: win.device?.destination || "" }
                            Datum { title: w.bridge; value: bridge.endpoint }
                            Datum { title: "Wakey Agent"; value: win.device?.control || "" }
                        }
                    }
                }
            }
        }
        RowLayout {
            spacing: 8
            visible: !compact
            Repeater {
                model: [c.accent, c.green, c.red]
                Rectangle { required property string modelData; color: modelData; height: 9; width: 9; radius: 5; visible: !win.notice }
            }
            Notice {}
        }
    }
    component FormField: TextField {
        Layout.fillWidth: true
        color: win.c.bright_foreground
        placeholderTextColor: win.c.foreground
        padding: 10
        background: Rectangle {
            color: win.c.dark_background
            radius: 14
            border.color: parent.activeFocus ? win.c.accent : win.c.muted
        }
    }
    Popup {
        id: add
        objectName: "add"
        anchors.centerIn: Overlay.overlay
        modal: true
        width: 440
        padding: 22
        property string issue: ""
        onOpened: { issue = ""; label.forceActiveFocus() }
        background: Rectangle { color: win.surface; radius: 28 }
        contentItem: ColumnLayout {
            spacing: compact ? 7 : 11
            Caption { text: w.no_device; font.bold: true; font.pixelSize: 19; color: c.bright_foreground }
            FormField { id: label; objectName: "label"; placeholderText: w.device_id + " · studio" }
            FormField { id: mac; objectName: "mac"; placeholderText: w.target_mac + " · 02:AB:CD:EF:01:23" }
            FormField { id: address; objectName: "address"; placeholderText: w.broadcast + " · 192.168.1.255" }
            RowLayout {
                Caption { text: w.port }
                FormField { id: port; objectName: "port"; text: "9"; validator: IntValidator { bottom: 1; top: 65535 } }
            }
            Switch {
                id: paired
                objectName: "paired"
                Layout.fillWidth: true
                text: w.power_controls
                padding: 0
                indicator: Rectangle {
                    x: paired.mirrored ? 0 : paired.width - width
                    y: (paired.height - height) / 2
                    implicitWidth: 49; implicitHeight: 28
                    radius: 14
                    color: paired.checked ? c.accent : c.muted
                    border.width: paired.visualFocus ? 2 : 0
                    border.color: c.bright_foreground
                    Rectangle {
                        width: 20; height: 20; radius: 10; y: 4
                        x: paired.checked !== paired.mirrored ? 25 : 4
                        color: paired.checked ? win.onAccent : win.surface
                        Behavior on x { NumberAnimation { duration: 135 } }
                    }
                }
                contentItem: Caption { text: paired.text; horizontalAlignment: Text.AlignLeft; verticalAlignment: Text.AlignVCenter }
            }
            FormField { id: endpoint; objectName: "endpoint"; visible: paired.checked; placeholderText: "Wakey Agent · 192.168.1.20:8788" }
            Caption { text: add.issue; visible: !!add.issue; Layout.fillWidth: true; color: c.red; wrapMode: Text.Wrap; elide: Text.ElideNone }
            RowLayout {
                Layout.alignment: Qt.AlignRight
                KeyButton { text: w.cancel; onClicked: add.close() }
                KeyButton {
                    text: w.save
                    objectName: "save"
                    primary: true
                    enabled: !paired.checked || !!endpoint.text.trim()
                    onClicked: {
                        add.issue = bridge.addDevice(label.text.trim(), mac.text.trim(), address.text.trim(),
                            port.text.trim(), paired.checked ? endpoint.text.trim() : "")
                        if (add.issue) return
                        win.chosenId = label.text.trim()
                        label.clear(); mac.clear(); address.clear(); endpoint.clear()
                        port.text = "9"; paired.checked = false
                        add.close()
                        restart.open()
                    }
                }
            }
        }
    }
    Popup {
        id: restart
        objectName: "restart"
        anchors.centerIn: Overlay.overlay
        modal: true
        padding: 22
        background: Rectangle { color: win.surface; radius: 28 }
        contentItem: ColumnLayout {
            spacing: 16
            Caption { text: "systemctl --user restart wakey.service"; color: c.bright_foreground }
            RowLayout {
                Layout.alignment: Qt.AlignRight
                KeyButton { text: w.cancel; onClicked: restart.close() }
                KeyButton { text: w.restart + " · " + w.bridge; primary: true
                    onClicked: { bridge.restartService(); restart.close() } }
            }
        }
    }
    Popup {
        id: confirm
        objectName: "confirm"
        property string verb: ""
        property string targetId: ""
        property string endpoint: ""
        anchors.centerIn: Overlay.overlay
        modal: true
        width: 435
        padding: 24
        onClosed: secret.clear()
        onOpened: secret.forceActiveFocus()
        background: Rectangle { color: win.surface; radius: 28 }
        contentItem: ColumnLayout {
            spacing: 16
            Caption { text: (w[confirm.verb] || "") + " · " + confirm.targetId
                font.pixelSize: 19; font.bold: true; color: c.bright_foreground; Layout.fillWidth: true }
            Caption { text: confirm.endpoint; color: c.accent }
            Caption { text: w.power_warning; wrapMode: Text.Wrap; elide: Text.ElideNone; Layout.fillWidth: true }
            TextField {
                id: secret
                objectName: "secret"
                Layout.fillWidth: true
                placeholderText: w.control_key
                placeholderTextColor: win.c.foreground
                color: win.c.bright_foreground
                echoMode: TextInput.Password
                padding: 12
                background: Rectangle { color: win.c.dark_background; radius: 14; border.color: win.c.accent }
            }
            RowLayout {
                Layout.alignment: Qt.AlignRight
                KeyButton { text: w.cancel; onClicked: confirm.close() }
                KeyButton { text: w[confirm.verb] || ""; primary: true; objectName: "authorize"
                    enabled: /^[a-fA-F0-9]{64}$/.test(secret.text) && win.device?.id === confirm.targetId &&
                        win.device?.control === confirm.endpoint && bridge.online && !bridge.busy
                    onClicked: {
                        bridge.submit(confirm.targetId, confirm.verb, secret.text)
                        confirm.close()
                    }
                }
            }
        }
    }
}
