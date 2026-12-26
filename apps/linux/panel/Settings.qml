import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Flickable {
    id: page
    required property var host
    readonly property var c: host.c
    readonly property var w: host.w
    readonly property var stateInfo: desktop.state
    readonly property bool compact: host.compact
    readonly property int gap: compact ? 12 : 20
    readonly property int pad: compact ? 16 : 23
    property var allowed: desktop.initial.allow
    property bool simulation: true
    property bool dirty: false
    clip: true
    contentWidth: width
    contentHeight: cards.height
    boundsBehavior: Flickable.StopAtBounds
    ScrollBar.vertical: ScrollBar {}
    function saveProfile() {
        if (!desktop.save(deviceName.text.trim(), address.text.trim(), allowed)) return false
        dirty = false
        return true
    }
    function confirmLive(automatic) {
        confirm.automatic = automatic
        confirm.open()
    }

    component LabelText: Text {
        color: page.c.foreground
        font.pixelSize: 13
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        lineHeight: 1.14
        Layout.fillWidth: true
    }

    component Heading: RowLayout {
        required property string glyph
        required property string title
        spacing: 12
        Rectangle {
            implicitWidth: 38
            implicitHeight: 38
            radius: 15
            color: page.host.tint
            Icon { anchors.centerIn: parent; name: parent.parent.glyph; ink: page.host.emphasis; width: 22; height: 22 }
        }
        LabelText { text: parent.title; color: page.c.bright_foreground; font.pixelSize: 19; font.bold: true }
    }

    component RowSwitch: Button {
        id: control
        required property bool value
        signal requested(bool on)
        Layout.fillWidth: true
        implicitHeight: Math.max(page.compact ? 36 : 46, contentItem.implicitHeight + 6)
        opacity: enabled ? 1 : 0.48
        Accessible.checked: value
        background: Item {}
        onClicked: requested(!value)
        padding: 0
        indicator: Rectangle {
            x: control.mirrored ? 0 : control.width - width
            y: (control.height - height) / 2
            width: 46; height: 26; radius: 13
            color: control.value ? page.c.accent : page.c.muted
            border.width: control.visualFocus ? 2 : 0
            border.color: page.c.bright_foreground
            Rectangle {
                height: 18; width: 18; radius: 9; y: 4
                x: control.value !== control.mirrored ? 24 : 4
                color: control.value ? page.host.onAccent : page.c.bright_foreground
                Behavior on x { NumberAnimation { duration: 130 } }
            }
        }
        contentItem: LabelText {
            leftPadding: control.mirrored ? 54 : 0
            rightPadding: control.mirrored ? 0 : 54
            verticalAlignment: Text.AlignVCenter
            horizontalAlignment: Text.AlignLeft
            color: page.c.bright_foreground
            font.pixelSize: 14
            text: control.text
        }
    }

    component Pill: Button {
        id: pill
        property bool primary: false
        padding: page.compact ? 8 : 12
        Layout.fillWidth: true
        opacity: enabled ? 1 : 0.45
        background: Rectangle {
            radius: height / 2
            color: pill.primary ? page.c.accent : page.host.tint
            opacity: pill.hovered ? 0.82 : 1
            border.width: pill.visualFocus ? 2 : 0
            border.color: page.c.bright_foreground
        }
        contentItem: LabelText {
            color: pill.primary ? page.host.onAccent : page.host.emphasis
            font.bold: true
            horizontalAlignment: Text.AlignHCenter
            verticalAlignment: Text.AlignVCenter
            text: pill.text
        }
    }

    component Field: TextField {
        Layout.fillWidth: true
        padding: 11
        font.pixelSize: 14
        color: page.c.bright_foreground
        placeholderTextColor: page.c.foreground
        onTextEdited: page.dirty = true
        enabled: !page.stateInfo.running && !page.stateInfo.invalid
        background: Rectangle {
            radius: 14
            color: page.c.dark_background
            border.color: parent.activeFocus ? page.c.accent : page.c.muted
        }
    }

    Row {
        id: cards
        width: parent.width
        spacing: gap
        height: Math.max(page.height, agent.implicitHeight + 2 * pad, launch.implicitHeight + 2 * pad)
        Rectangle {
            width: Math.floor((cards.width - gap) * 0.55)
            height: cards.height
            radius: compact ? 21 : 27
            color: host.surface
            ColumnLayout {
                id: agent
                anchors.fill: parent
                anchors.margins: pad
                spacing: compact ? 7 : 13
                RowLayout {
                    Heading { glyph: "display"; title: "Wakey Agent"; Layout.fillWidth: true }
                    LabelText {
                        text: !stateInfo.running ? w.stopped : stateInfo.real ? w.running : w.simulate
                        color: !stateInfo.running ? c.foreground : stateInfo.real ? c.green : host.emphasis
                        Layout.fillWidth: false
                        font.bold: true
                    }
                }
                LabelText { text: w.agent_hint }
                RowLayout {
                    ColumnLayout {
                        Layout.preferredWidth: 1
                        Layout.fillWidth: true
                        LabelText { text: w.device_id }
                        Field { id: deviceName; objectName: "localId"; text: desktop.initial.id; placeholderText: "desk" }
                    }
                    ColumnLayout {
                        Layout.preferredWidth: 1.55
                        Layout.fillWidth: true
                        LabelText { text: "IPv4 · TCP" }
                        Field { id: address; objectName: "localEndpoint"; text: desktop.initial.listen; placeholderText: "192.168.1.20:8788" }
                    }
                }
                RowLayout {
                    spacing: 8
                    Repeater {
                        model: ["shutdown", "restart", "sleep", "lock"]
                        Button {
                            id: action
                            required property string modelData
                            readonly property bool chosen: allowed.includes(modelData)
                            enabled: !stateInfo.running && !stateInfo.invalid
                            objectName: "allow-" + modelData
                            text: w[modelData]
                            Accessible.name: text
                            Accessible.checked: chosen
                            Layout.fillWidth: true
                            Layout.preferredWidth: 1
                            Layout.preferredHeight: compact ? 61 : 78
                            onClicked: {
                                allowed = chosen ? allowed.filter(id => id !== modelData) : allowed.concat([modelData])
                                page.dirty = true
                            }
                            background: Rectangle {
                                radius: compact ? 16 : 21
                                color: action.chosen ? host.tint : c.dark_background
                                border.color: action.visualFocus || action.hovered ? c.accent : "transparent"
                            }
                            contentItem: Column {
                                topPadding: (height - 44) / 2
                                spacing: 5
                                Icon { anchors.horizontalCenter: parent.horizontalCenter; name: action.modelData
                                    ink: action.chosen ? host.emphasis : c.foreground }
                                LabelText { width: parent.width; text: action.text; color: action.chosen ? host.emphasis : c.foreground
                                    font.bold: action.chosen; horizontalAlignment: Text.AlignHCenter
                                    wrapMode: Text.NoWrap; fontSizeMode: Text.HorizontalFit; minimumPixelSize: 10 }
                            }
                        }
                    }
                }
                RowSwitch {
                    text: w.simulate
                    objectName: "simulation"
                    value: stateInfo.running ? !stateInfo.real : simulation
                    enabled: !stateInfo.running
                    onRequested: on => simulation = on
                }
                LabelText { visible: stateInfo.invalid; text: w.failed + " · agent.json / startup.json"; color: c.red }
                RowLayout {
                    Pill { text: w.save; objectName: "saveAgent"; enabled: !stateInfo.invalid && !stateInfo.running; onClicked: saveProfile() }
                    Pill { text: w.copy; enabled: stateInfo.ready; onClicked: desktop.copyKey() }
                    Pill {
                        primary: true
                        objectName: "runAgent"
                        text: stateInfo.running ? w.stop : w.start
                        enabled: stateInfo.running || !stateInfo.invalid
                        onClicked: {
                            if (stateInfo.running) { desktop.stop(); simulation = true; return }
                            if (!simulation) { confirmLive(false); return }
                            if (saveProfile()) desktop.start(false)
                        }
                    }
                }
            }
        }
        Rectangle {
            width: cards.width - Math.floor((cards.width - gap) * 0.55) - gap
            height: cards.height
            radius: compact ? 21 : 27
            color: host.surface
            ColumnLayout {
                id: launch
                anchors.fill: parent
                anchors.margins: pad
                spacing: compact ? 7 : 13
                Heading { glyph: "settings"; title: w.startup }
                RowSwitch {
                    text: w.login
                    objectName: "login"
                    value: stateInfo.login
                    onRequested: on => desktop.toggle("login", on)
                }
                Rectangle { color: c.muted; Layout.fillWidth: true; height: 1 }
                RowSwitch {
                    text: w.auto_agent
                    objectName: "autoAgent"
                    value: stateInfo.agent
                    enabled: value || (stateInfo.ready && !dirty)
                    onRequested: on => desktop.toggle("agent", on)
                }
                RowSwitch {
                    text: w.auto_live
                    objectName: "autoLive"
                    value: stateInfo.live
                    enabled: value || (stateInfo.agent && !dirty)
                    onRequested: on => on ? confirmLive(true) : desktop.toggle("live", false)
                }
                RowSwitch {
                    text: w.auto_bridge
                    objectName: "autoBridge"
                    value: stateInfo.bridge
                    enabled: value || !!host.device
                    onRequested: on => desktop.toggle("bridge", on)
                }
                LabelText { text: w.startup_hint; Layout.fillHeight: true; verticalAlignment: Text.AlignBottom }
            }
        }
    }
    Popup {
        id: confirm
        objectName: "confirmAgent"
        property bool automatic: false
        anchors.centerIn: Overlay.overlay
        modal: true
        width: Math.min(410, page.width - 32)
        padding: 24
        background: Rectangle { radius: 26; color: page.host.surface }
        contentItem: ColumnLayout {
            spacing: 16
            LabelText { text: confirm.automatic ? w.auto_live : w.power_controls; font.bold: true; font.pixelSize: 18; color: c.bright_foreground }
            LabelText { text: w.confirm_live }
            LabelText { text: deviceName.text + " · " + allowed.map(a => w[a]).join(" · "); color: c.red }
            RowLayout {
                Pill { text: w.cancel; onClicked: confirm.close() }
                Pill {
                    text: confirm.automatic ? w.save : w.start
                    primary: true
                    objectName: "confirmAgentAction"
                    onClicked: {
                        confirm.close()
                        if (confirm.automatic) desktop.toggle("live", true)
                        else if (saveProfile()) desktop.start(true)
                    }
                }
            }
        }
    }
}
