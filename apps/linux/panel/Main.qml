import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ApplicationWindow {
    id: win
    LayoutMirroring.enabled: Qt.application.layoutDirection === Qt.RightToLeft
    LayoutMirroring.childrenInherit: true
    width: 830
    height: 548
    minimumWidth: 720
    minimumHeight: 500
    visible: true
    title: "Wakey"
    readonly property var c: bridge.colors
    readonly property var w: bridge.words
    readonly property var devices: bridge.profiles
    property string chosenId: ""
    readonly property var device: devices.find(d => d.id === chosenId) || devices[0] || null
    property string notice: ""
    color: c.background
    font.family: bridge.mono
    font.pixelSize: 13

    component Caption: Text {
        color: win.c.foreground
        font.family: bridge.mono
        font.pixelSize: 13
        elide: Text.ElideRight
        textFormat: Text.PlainText
    }

    component Tool: Button {
        id: tool
        property string glyph
        property color ink: win.c.foreground
        implicitWidth: 38
        implicitHeight: 38
        padding: 9
        focusPolicy: Qt.StrongFocus
        background: Rectangle {
            radius: 9
            color: tool.hovered || tool.down ? win.c.selection : "transparent"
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
            radius: 8
            color: keyButton.primary ? win.c.accent : win.c.selection
            opacity: !keyButton.enabled ? 0.35 : keyButton.hovered ? 0.82 : 1
            border.width: keyButton.visualFocus ? 2 : 0
            border.color: win.c.bright_foreground
        }
        contentItem: Caption {
            text: keyButton.text
            horizontalAlignment: Text.AlignHCenter
            color: keyButton.primary ? win.c.background : win.c.bright_foreground
            font.bold: true
        }
    }

    Shortcut { sequence: "Ctrl+N"; enabled: !confirm.visible && !add.visible; onActivated: add.open() }
    Shortcut { sequence: "Ctrl+R"; onActivated: bridge.reload() }
    Shortcut { sequence: "Ctrl+Q"; onActivated: win.close() }
    Connections {
        target: bridge
        function onReport(text) { win.notice = text; noticeTimer.restart() }
    }
    Timer { id: noticeTimer; interval: 6500; onTriggered: win.notice = "" }

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 22
        spacing: 18
        RowLayout {
            spacing: 12
            Image {
                source: logo
                Layout.preferredWidth: 38
                Layout.preferredHeight: 38
                sourceSize: Qt.size(38 * Screen.devicePixelRatio, 38 * Screen.devicePixelRatio)
                smooth: true
            }
            Caption { text: "Wakey"; color: c.bright_foreground; font.pixelSize: 23; font.bold: true }
            Item { Layout.fillWidth: true }
            Rectangle {
                implicitWidth: health.implicitWidth + 26
                implicitHeight: 32
                color: Qt.alpha(statusDot.color, 0.10)
                radius: 16
                Row {
                    id: health
                    anchors.centerIn: parent
                    spacing: 9
                    Rectangle { id: statusDot; width: 8; height: 8; anchors.verticalCenter: parent.verticalCenter
                        radius: 4; color: bridge.online ? c.green : c.red }
                    Caption { text: w.bridge + " · " + (bridge.online ? w.online : w.offline); color: statusDot.color; font.pixelSize: 12 }
                }
            }
            Tool { visible: !bridge.online; glyph: "play"; text: "systemctl --user start wakey"; onClicked: bridge.startService() }
            Tool { glyph: "add"; text: w.no_device + " · Ctrl+N"; onClicked: add.open() }
            Tool { glyph: "reload"; text: "Ctrl+R"; onClicked: bridge.reload() }
            Tool { glyph: "folder"; text: "~/.config/wakey"; onClicked: bridge.openConfig() }
        }
        RowLayout {
            Layout.fillHeight: true
            spacing: 18
            Rectangle {
                Layout.fillHeight: true
                Layout.preferredWidth: 225
                radius: 16
                color: c.dark_background
                ColumnLayout {
                    spacing: 14
                    anchors.fill: parent
                    anchors.margins: 12
                    RowLayout {
                        Layout.fillWidth: true
                        Layout.margins: 6
                        Caption { text: w.choose_device; font.bold: true; Layout.fillWidth: true }
                        Caption { text: win.devices.length; color: c.accent; font.bold: true }
                    }
                    ListView {
                        id: deviceList
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        spacing: 7
                        clip: true
                        model: win.devices
                        ScrollBar.vertical: ScrollBar {}
                        delegate: Button {
                            id: row
                            required property var modelData
                            readonly property bool selected: win.device?.id === modelData.id
                            width: ListView.view.width
                            height: 62
                            padding: 12
                            text: modelData.id
                            onClicked: { win.chosenId = modelData.id; win.notice = "" }
                            background: Rectangle {
                                color: row.selected ? c.selection : row.hovered ? c.lighter_background : "transparent"
                                radius: 10
                                border.width: row.visualFocus ? 1 : 0
                                border.color: c.accent
                            }
                            contentItem: RowLayout {
                                spacing: 12
                                Icon { name: "display"; ink: row.selected ? c.accent : c.foreground; implicitWidth: 21; implicitHeight: 21 }
                                ColumnLayout {
                                    spacing: 4
                                    Caption { text: row.modelData.id; Layout.fillWidth: true; font.bold: true
                                        color: row.selected ? c.accent : c.bright_foreground }
                                    Caption { text: row.modelData.control ? row.modelData.control.split(":")[0] : "WoL"
                                        font.pixelSize: 11; opacity: 0.84 }
                                }
                                Icon { name: "arrow"; visible: row.selected; ink: c.accent; implicitWidth: 14; implicitHeight: 14 }
                            }
                        }
                    }
                    Rectangle { color: c.muted; implicitHeight: 1; Layout.fillWidth: true }
                    RowLayout {
                        Layout.margins: 6
                        spacing: 9
                        Repeater {
                            model: [c.accent, c.green, c.red]
                            Rectangle { required property string modelData; color: modelData; height: 9; width: 9; radius: 5 }
                        }
                        Caption { text: c.name; font.pixelSize: 11; Layout.fillWidth: true }
                    }
                }
            }
            ColumnLayout {
                Layout.fillHeight: true
                Layout.fillWidth: true
                spacing: 15
                visible: win.device !== null
                Rectangle {
                    Layout.fillHeight: true
                    Layout.fillWidth: true
                    color: c.lighter_background
                    radius: 16
                    ColumnLayout {
                        anchors.fill: parent
                        anchors.margins: 24
                        RowLayout {
                            Layout.fillWidth: true
                            ColumnLayout {
                                spacing: 8
                                Caption { text: w.selected_device; font.pixelSize: 12 }
                                Caption { text: win.device?.id ?? ""; color: c.bright_foreground
                                    font.bold: true; font.pixelSize: 25; Layout.fillWidth: true }
                            }
                            Caption { text: "WoL"; font.bold: true; color: c.accent }
                        }
                        Item {
                            Layout.fillHeight: true
                            Layout.fillWidth: true
                            Button {
                                id: wake
                                objectName: "wake"
                                anchors.centerIn: parent
                                width: Math.min(124, parent.height - 8)
                                height: width
                                enabled: bridge.online && !bridge.busy
                                text: w.wake
                                onClicked: bridge.submit(win.device.id, "wake", "")
                                background: Rectangle {
                                    radius: width / 2
                                    color: wake.enabled ? c.accent : c.muted
                                    scale: wake.down ? 0.96 : wake.hovered ? 1.03 : 1
                                    Behavior on scale { NumberAnimation { duration: 135 } }
                                    Repeater {
                                        model: [8, 17]
                                        Rectangle {
                                            required property int modelData
                                            anchors.fill: parent
                                            anchors.margins: -modelData
                                            radius: width / 2
                                            color: "transparent"
                                            border.width: modelData === 8 ? 2 : 1
                                            border.color: Qt.alpha(c.accent, modelData === 8 ? 0.33 : 0.16)
                                        }
                                    }
                                }
                                contentItem: Column {
                                    spacing: 5
                                    topPadding: (height - 60) / 2
                                    Icon { anchors.horizontalCenter: parent.horizontalCenter; name: "wake"; ink: c.background
                                        width: 36; height: 36; weight: 2.3 }
                                    Caption { anchors.horizontalCenter: parent.horizontalCenter; text: bridge.busy ? w.sending : w.wake
                                        font.bold: true; color: c.background; font.pixelSize: 14 }
                                }
                            }
                        }
                        RowLayout {
                            spacing: 12
                            Repeater {
                                model: [w.target_mac, w.broadcast]
                                ColumnLayout {
                                    required property int index
                                    required property string modelData
                                    spacing: 5
                                    Layout.fillWidth: true
                                    Caption { text: modelData; font.pixelSize: 11; opacity: 0.88; Layout.fillWidth: true }
                                    Caption { text: (index === 0 ? win.device?.mac : win.device?.destination) ?? ""
                                        font.bold: true; color: c.bright_foreground; Layout.fillWidth: true }
                                }
                            }
                        }
                    }
                }
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 10
                    Repeater {
                        model: ["shutdown", "restart", "sleep", "lock"]
                        Button {
                            id: control
                            required property string modelData
                            Layout.fillWidth: true
                            Layout.preferredWidth: 1
                            Layout.preferredHeight: 84
                            padding: 8
                            enabled: !!win.device?.control && bridge.online && !bridge.busy
                            text: w[modelData]
                            objectName: modelData
                            opacity: enabled ? 1 : 0.42
                            onClicked: {
                                confirm.verb = modelData
                                confirm.targetId = win.device.id
                                confirm.endpoint = win.device.control
                                confirm.open()
                            }
                            background: Rectangle {
                                radius: 13
                                color: control.hovered ? c.selection : c.lighter_background
                                border.width: control.visualFocus ? 1 : 0
                                border.color: c.accent
                            }
                            contentItem: Column {
                                spacing: 8
                                topPadding: 9
                                Icon { anchors.horizontalCenter: parent.horizontalCenter; name: control.modelData
                                    ink: control.modelData === "shutdown" ? c.red : c.accent }
                                Caption { text: control.text; anchors.horizontalCenter: parent.horizontalCenter
                                    width: parent.width; horizontalAlignment: Text.AlignHCenter; font.pixelSize: 12 }
                            }
                        }
                    }
                }
            }
            ColumnLayout {
                Layout.fillWidth: true
                visible: !win.device
                Caption { text: "Wakey · WoL"; font.pixelSize: 22; font.bold: true; Layout.alignment: Qt.AlignHCenter }
                KeyButton { text: w.no_device; primary: true; onClicked: add.open()
                    Layout.alignment: Qt.AlignHCenter }
            }
        }
        RowLayout {
            spacing: 8
            Icon { name: "network"; ink: c.accent; implicitWidth: 15; implicitHeight: 15 }
            Caption { text: win.notice || (win.device?.control ? w.power_controls + " · " + win.device.control : w.local)
                Layout.fillWidth: true; color: win.notice ? c.accent : c.foreground; font.pixelSize: 12 }
            Caption { text: "127.0.0.1:8787"; font.pixelSize: 12; opacity: 0.8 }
        }
    }
    component FormField: TextField {
        Layout.fillWidth: true
        color: win.c.bright_foreground
        placeholderTextColor: win.c.foreground
        padding: 11
        background: Rectangle {
            color: win.c.dark_background
            radius: 7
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
        background: Rectangle { color: c.background; radius: 14; border.color: c.muted }
        contentItem: ColumnLayout {
            spacing: 12
            Caption { text: w.no_device; font.bold: true; font.pixelSize: 19; color: c.bright_foreground }
            FormField { id: label; objectName: "label"; placeholderText: w.device_id + " · studio" }
            FormField { id: mac; objectName: "mac"; placeholderText: w.target_mac + " · 02:AB:CD:EF:01:23" }
            FormField { id: address; objectName: "address"; placeholderText: w.broadcast + " · 192.168.1.255" }
            RowLayout {
                Caption { text: w.port }
                FormField { id: port; objectName: "port"; text: "9"; validator: IntValidator { bottom: 1; top: 65535 } }
            }
            CheckBox {
                id: paired
                objectName: "paired"
                text: w.power_controls
                palette.windowText: c.foreground
                contentItem: Caption { text: paired.text; leftPadding: paired.indicator.width + 9; verticalAlignment: Text.AlignVCenter }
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
        background: Rectangle { color: c.background; radius: 14; border.color: c.muted }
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
        background: Rectangle { color: c.background; radius: 14; border.color: c.muted }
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
                background: Rectangle { color: win.c.dark_background; radius: 7; border.color: win.c.accent }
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
