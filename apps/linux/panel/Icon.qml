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
        "add": "M12 4 V20 M4 12 H20",
        "wake": "M12 2 V11 M6.1 5.5 A9 9 0 1 0 17.9 5.5",
        "shutdown": "M3 3 L21 21 M8 3 V8 M16 3 V8 M8 8 H18 L17 13 M6 11 L7 16 L12 19 L15 17 M12 19 V22",
        "restart": "M12 3 A9 9 0 1 1 4 8 M12 3 L15 1 M12 3 L15 6",
        "sleep": "M19 17 A9 9 0 0 1 8 4 A9 9 0 1 0 19 17 Z M14 4 H19 L14 10 H19",
        "lock": "M5 10 H19 V21 H5 Z M8 10 V7 A4 4 0 0 1 16 7 V10 M12 15 V16",
        "display": "M4 4 H20 Q22 4 22 6 V16 H2 V6 Q2 4 4 4 Z M12 16 V20 M8 20 H16",
        "network": "M9 2 H15 V8 H9 Z M12 8 V12 M5 16 V12 H19 V16 M2 16 H8 V22 H2 Z M16 16 H22 V22 H16 Z",
        "folder": "M2 6 Q2 4 4 4 H9 L12 7 H20 Q22 7 22 9 V18 Q22 20 20 20 H4 Q2 20 2 18 Z",
        "reload": "M20 9 A9 9 0 1 0 20 16 M20 3 V9 H14",
        "arrow": "M9 5 L16 12 L9 19",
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
