import AppKit

let output = URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true)
let space = CGColorSpace(name: CGColorSpace.sRGB)!

func color(_ rgb: Int, alpha: CGFloat = 1) -> CGColor {
    let channels = [16, 8, 0].map { CGFloat((rgb >> $0) & 255) / 255 }
    return CGColor(colorSpace: space, components: channels + [alpha])!
}

func tile() -> CGPath {
    let path = CGMutablePath()
    path.move(to: CGPoint(x: 512, y: 100))
    for quarter in 0..<4 {
        var rotation = CGAffineTransform(translationX: 512, y: 512)
        rotation = rotation.rotated(by: CGFloat(quarter) * .pi / 2)
        path.addLine(to: CGPoint(x: 142, y: -412), transform: rotation)
        path.addCurve(to: CGPoint(x: 412, y: -142),
                      control1: CGPoint(x: 346, y: -412),
                      control2: CGPoint(x: 412, y: -346), transform: rotation)
    }
    path.closeSubpath()
    return path
}

func render(pixels: Int) -> Data {
    let context = CGContext(data: nil, width: pixels, height: pixels, bitsPerComponent: 8,
                            bytesPerRow: 0, space: space,
                            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    let scale = CGFloat(pixels) / 1024
    context.scaleBy(x: scale, y: scale)

    let background = tile()
    context.saveGState()
    context.setShadow(offset: CGSize(width: 0, height: -14 * scale),
                      blur: 24 * scale, color: color(0x002B25, alpha: 0.30))
    context.addPath(background)
    context.setFillColor(color(0x007963))
    context.fillPath()
    context.restoreGState()

    context.addPath(background)
    context.clip()
    let colors = [color(0x16A78C), color(0x007963), color(0x005448)]
    let gradient = CGGradient(colorsSpace: space, colors: colors as CFArray, locations: nil)!
    context.drawLinearGradient(gradient, start: CGPoint(x: 360, y: 924),
                               end: CGPoint(x: 664, y: 100), options: [.drawsBeforeStartLocation, .drawsAfterEndLocation])
    context.addPath(background)
    context.setStrokeColor(color(0xC2FFEC, alpha: 0.34))
    context.setLineWidth(10)
    context.strokePath()

    for (index, tint) in [0xC9FFED, 0xEDFFF9, 0xFFFFFF].enumerated() {
        let rect = CGRect(x: 256 + index * 192, y: 288, width: 128, height: 192 + index * 128)
        context.addPath(CGPath(roundedRect: rect, cornerWidth: 32, cornerHeight: 32, transform: nil))
        context.setFillColor(color(tint))
        context.fillPath()
    }
    let bitmap = NSBitmapImageRep(cgImage: context.makeImage()!)
    return bitmap.representation(using: .png, properties: [:])!
}

for points in [16, 32, 128, 256, 512] {
    for scale in [1, 2] {
        let suffix = scale == 1 ? "" : "@2x"
        let file = output.appendingPathComponent("icon_\(points)x\(points)\(suffix).png")
        try render(pixels: points * scale).write(to: file)
    }
}
