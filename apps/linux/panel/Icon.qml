import QtQuick
import QtQuick.Shapes

Item {
    id: glyph
    property string name
    property color ink
    property real weight: 1.8
    implicitWidth: 24
    implicitHeight: 24
    readonly property var lines: ({
        "back": "M20 12 H4 M11 5 L4 12 L11 19",
        "forward": "M4 12 H20 M13 5 L20 12 L13 19",
        "settings": "M3 6 H6 M10 6 H21 M3 12 H14 M18 12 H21 M3 18 H8 M12 18 H21 M6 6 A2 2 0 1 0 10 6 A2 2 0 1 0 6 6 M14 12 A2 2 0 1 0 18 12 A2 2 0 1 0 14 12 M8 18 A2 2 0 1 0 12 18 A2 2 0 1 0 8 18",
        "add": "M12 4 V20 M4 12 H20",
        "wake": "M12 2 V11 M6.1 5.5 A9 9 0 1 0 17.9 5.5",
        "shutdown": "M12 2 V11 M6.1 5.5 A9 9 0 1 0 17.9 5.5",
        "check": "M4 12 L10 18 L21 6",
        "signal": "M2 8 Q12 -1 22 8 M5.5 12 Q12 6 18.5 12 M9 16 Q12 13 15 16 M12 20 V20.2",
        "noSignal": "M2 2 L22 22 M2 8 Q4 6 5 6 M9 4 Q16 2 22 8 M5 12 Q7 10 10 10 M15 10 L19 12 M9 16 Q11 14 14 16 M12 20 V20.2",
        "restart": "M12 3 A9 9 0 1 1 4 8 M12 3 L15 1 M12 3 L15 6",
        "sleep": "M19 17 A9 9 0 0 1 8 4 A9 9 0 1 0 19 17 Z M14 4 H19 L14 10 H19",
        "lock": "M5 10 H19 V21 H5 Z M8 10 V7 A4 4 0 0 1 16 7 V10 M12 15 V16",
        "display": "M4 4 H20 Q22 4 22 6 V16 H2 V6 Q2 4 4 4 Z M12 16 V20 M8 20 H16",
        "network": "M9 2 H15 V8 H9 Z M12 8 V12 M5 16 V12 H19 V16 M2 16 H8 V22 H2 Z M16 16 H22 V22 H16 Z",
        "folder": "M2 6 Q2 4 4 4 H9 L12 7 H20 Q22 7 22 9 V18 Q22 20 20 20 H4 Q2 20 2 18 Z",
        "reload": "M20 9 A9 9 0 1 0 20 16 M20 3 V9 H14",
        "swap": "M3 7 H21 L16 2 M21 17 H3 L8 22",
        "play": "M6 4 L19 12 L6 20 Z"
    })
    Shape {
        width: 24
        height: 24
        scale: glyph.width / 24
        transformOrigin: Item.TopLeft
        ShapePath {
            fillColor: "transparent"
            strokeColor: glyph.ink
            strokeWidth: glyph.weight
            capStyle: ShapePath.RoundCap
            joinStyle: ShapePath.RoundJoin
            PathSvg { path: glyph.lines[glyph.name] || "" }
        }
    }
}
