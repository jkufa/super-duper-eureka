import AppKit

let output = URL(fileURLWithPath: CommandLine.arguments[1], isDirectory: true)
let space = CGColorSpace(name: CGColorSpace.sRGB)!

func render(pixels: Int) -> Data {
    let context = CGContext(data: nil, width: pixels, height: pixels, bitsPerComponent: 8,
                            bytesPerRow: 0, space: space,
                            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    let scale = CGFloat(pixels) / 1024
    context.scaleBy(x: scale, y: scale)

    let tile = CGRect(x: 96, y: 96, width: 832, height: 832)
    context.setFillColor(CGColor(gray: 1, alpha: 1))
    context.fill(tile)
    context.setStrokeColor(CGColor(gray: 0.82, alpha: 1))
    context.setLineWidth(4)
    context.stroke(tile)

    context.setFillColor(CGColor(gray: 0.04, alpha: 1))
    for index in 0..<3 {
        let x = CGFloat(224 + index * 216)
        let y = CGFloat(464 + index * 96)
        context.move(to: CGPoint(x: x, y: 272))
        context.addLine(to: CGPoint(x: x, y: y))
        context.addLine(to: CGPoint(x: x + 144, y: y + 96))
        context.addLine(to: CGPoint(x: x + 144, y: 272))
        context.closePath()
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
