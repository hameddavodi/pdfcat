// Draws the app icon (a simple cat face) and writes AppIcon.icns.
// Run from the repo root: swift scripts/make_icon.swift
import AppKit

func draw(_ px: Int) -> Data {
    let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: px, pixelsHigh: px, bitsPerSample: 8,
                               samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
                               bytesPerRow: 0, bitsPerPixel: 0)!
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
    // All shapes use a 1024 grid.
    let t = NSAffineTransform(); t.scale(by: CGFloat(px) / 1024); t.concat()

    // Background: rounded square with the standard macOS margin.
    NSColor(red: 1.0, green: 0.80, blue: 0.30, alpha: 1).setFill()
    NSBezierPath(roundedRect: NSRect(x: 100, y: 100, width: 824, height: 824), xRadius: 186, yRadius: 186).fill()

    // Head and ears.
    NSColor(white: 0.13, alpha: 1).setFill()
    NSBezierPath(ovalIn: NSRect(x: 252, y: 232, width: 520, height: 440)).fill()
    for x in [CGFloat(268), 756] {
        let ear = NSBezierPath()
        ear.move(to: NSPoint(x: x, y: 760))
        ear.line(to: NSPoint(x: x == 268 ? 276 : 748, y: 500))
        ear.line(to: NSPoint(x: x == 268 ? 470 : 554, y: 640))
        ear.close(); ear.fill()
    }
    // Eyes and nose.
    NSColor(red: 1.0, green: 0.80, blue: 0.30, alpha: 1).setFill()
    NSBezierPath(ovalIn: NSRect(x: 372, y: 428, width: 72, height: 96)).fill()
    NSBezierPath(ovalIn: NSRect(x: 580, y: 428, width: 72, height: 96)).fill()
    let nose = NSBezierPath()
    nose.move(to: NSPoint(x: 480, y: 392)); nose.line(to: NSPoint(x: 544, y: 392)); nose.line(to: NSPoint(x: 512, y: 352))
    nose.close(); nose.fill()
    NSGraphicsContext.current = nil
    return rep.representation(using: .png, properties: [:])!
}

let set = URL(fileURLWithPath: NSTemporaryDirectory()).appendingPathComponent("AppIcon.iconset")
try? FileManager.default.createDirectory(at: set, withIntermediateDirectories: true)
for size in [16, 32, 128, 256, 512] {
    try! draw(size).write(to: set.appendingPathComponent("icon_\(size)x\(size).png"))
    try! draw(size * 2).write(to: set.appendingPathComponent("icon_\(size)x\(size)@2x.png"))
}
let tool = Process()
tool.executableURL = URL(fileURLWithPath: "/usr/bin/iconutil")
tool.arguments = ["-c", "icns", set.path, "-o", "AppIcon.icns"]
try! tool.run(); tool.waitUntilExit()
