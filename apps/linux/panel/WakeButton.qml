import QtQuick
import QtQuick.Controls

// The Android dashboard's 12-lobe shape, in two independently moving layers.
Button {
    id: wake
    required property color primary
    required property color container
    required property color onPrimary
    required property bool busy
    property string glyph: "wake"
    implicitWidth: 188
    implicitHeight: 188
    padding: 0
    focusPolicy: Qt.StrongFocus
    Accessible.name: text
    containmentMask: QtObject {
        function contains(p: point): bool {
            const x = p.x - wake.width / 2
            const y = p.y - wake.height / 2
            return x * x + y * y <= wake.width * wake.width / 4
        }
    }
    scale: down ? 0.94 : (hovered && enabled ? 1.04 : 1)
    Behavior on scale { NumberAnimation { duration: 135; easing.type: Easing.OutCubic } }

    component Flower: Canvas {
        id: petals
        required property color fill
        onFillChanged: requestPaint()
        onPaint: {
            const ctx = getContext("2d")
            ctx.clearRect(0, 0, width, height)
            ctx.beginPath()
            for (let degree = 0; degree < 360; ++degree) {
                const a = degree * Math.PI / 180
                const radius = Math.min(width, height) * (0.475 + 0.022 * Math.cos(12 * a))
                const x = width / 2 + radius * Math.cos(a)
                const y = height / 2 + radius * Math.sin(a)
                if (degree === 0) ctx.moveTo(x, y)
                else ctx.lineTo(x, y)
            }
            ctx.closePath()
            ctx.fillStyle = fill
            ctx.fill()
        }
    }
    background: Item {
        opacity: wake.enabled || wake.busy ? 1 : 0.45
        Flower {
            anchors.fill: parent
            fill: wake.container
            rotation: wake.busy ? 45 : wake.hovered ? 6 : 0
            Behavior on rotation { NumberAnimation { duration: 260; easing.type: Easing.OutCubic } }
        }
        Flower {
            anchors.centerIn: parent
            width: parent.width * 140 / 170
            height: width
            fill: wake.primary
            rotation: wake.busy ? -45 : wake.hovered ? -6 : 0
            Behavior on rotation { NumberAnimation { duration: 260; easing.type: Easing.OutCubic } }
        }
        Rectangle {
            visible: wake.visualFocus
            anchors.fill: parent
            anchors.margins: -4
            radius: width / 2
            color: "transparent"
            border.width: 2
            border.color: wake.primary
        }
    }
    contentItem: Item {
        Column {
            anchors.centerIn: parent
            spacing: 4
            Icon {
                id: spinner
                anchors.horizontalCenter: parent.horizontalCenter
                name: wake.busy ? "reload" : wake.glyph
                ink: wake.onPrimary
                width: Math.min(46, wake.width * 0.255)
                height: width
                weight: 2.5
                NumberAnimation on rotation {
                    running: wake.busy
                    from: 0; to: 360; duration: 900; loops: Animation.Infinite
                    onStopped: spinner.rotation = 0
                }
            }
            Text {
                text: wake.text
                color: wake.onPrimary
                width: wake.width * 0.67
                font.bold: true
                font.pixelSize: Math.min(17, wake.width / 9)
                minimumPixelSize: 11
                fontSizeMode: Text.Fit
                horizontalAlignment: Text.AlignHCenter
                textFormat: Text.PlainText
            }
        }
    }
}
