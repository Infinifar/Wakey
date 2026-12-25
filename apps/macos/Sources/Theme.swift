import SwiftUI

private extension Color {
    init(rgb n: Int) {
        self.init(red: Double(n >> 16) / 255, green: Double(n >> 8 & 255) / 255, blue: Double(n & 255) / 255)
    }
}

struct Palette {
    let dark: Bool
    var canvas: Color { Color(rgb: dark ? 0x0e0e13 : 0xf4f5fc) }
    var card: Color { Color(rgb: dark ? 0x1e1e26 : 0xffffff) }
    var field: Color { Color(rgb: dark ? 0x2b2c36 : 0xedf0f9) }
    var ink: Color { Color(rgb: dark ? 0xf2f1fa : 0x191c30) }
    var muted: Color { Color(rgb: dark ? 0xbac0d2 : 0x515e7b) }
    var primary: Color { Color(rgb: dark ? 0xb6caff : 0x335cb8) }
    var onPrimary: Color { Color(rgb: dark ? 0x082356 : 0xffffff) }
    var ring: Color { Color(rgb: dark ? 0x728ac0 : 0xa6bef6) }
    var selected: Color { Color(rgb: dark ? 0x303e63 : 0xdce6ff) }
    var good: Color { Color(rgb: dark ? 0x84e5bd : 0x126948) }
    var alert: Color { Color(rgb: dark ? 0xffb4ab : 0xaf2627) }
}

extension View {
    func tile(_ color: Color, radius: CGFloat = 26) -> some View {
        background(color, in: RoundedRectangle(cornerRadius: radius, style: .continuous))
    }
}

struct PressStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .contentShape(Rectangle())
            .scaleEffect(configuration.isPressed ? 0.95 : 1)
            .opacity(configuration.isPressed ? 0.8 : 1)
            .animation(.spring(response: 0.26, dampingFraction: 0.65), value: configuration.isPressed)
    }
}

private struct Flower: Shape {
    func path(in rect: CGRect) -> Path {
        var path = Path()
        let size = min(rect.width, rect.height)
        for step in 0..<360 {
            let a = Double(step) * .pi / 180
            let r = size * (0.476 + 0.023 * cos(12 * a))
            let p = CGPoint(x: rect.midX + r * cos(a), y: rect.midY + r * sin(a))
            if step == 0 { path.move(to: p) } else { path.addLine(to: p) }
        }
        path.closeSubpath()
        return path
    }
}

struct FlowerButton: View {
    let colors: Palette
    let text: String
    let stop: Bool
    let action: () -> Void
    @State private var hover = false

    var body: some View {
        Button(action: action) {
            ZStack {
                Flower().fill(stop ? colors.alert.opacity(0.5) : colors.ring)
                    .rotationEffect(.degrees(hover ? 15 : 0))
                Flower().fill(stop ? colors.alert : colors.primary)
                    .scaleEffect(hover ? 0.87 : 0.82)
                VStack(spacing: 10) {
                    Image(systemName: stop ? "stop.fill" : "power")
                        .font(.system(size: 40, weight: .medium))
                    Text(text).font(.system(size: 15, weight: .semibold))
                }
                .foregroundColor(stop ? (colors.dark ? .black : .white) : colors.onPrimary)
            }
            .frame(width: 198, height: 198)
        }
        .buttonStyle(PressStyle())
        .onHover { hover = $0 }
        .animation(.spring(response: 0.38, dampingFraction: 0.75), value: hover)
    }
}
