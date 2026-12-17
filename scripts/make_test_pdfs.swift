// Make test files: swift scripts/make_test_pdfs.swift <outdir>
// Writes normal.pdf, locked.pdf (password "secret") and signature.png.
import AppKit
import UniformTypeIdentifiers

let dir = URL(fileURLWithPath: CommandLine.arguments[1])
try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)

let pages = [
    ["Page one", "The quick brown fox", "jumps over the lazy dog.", "Pack my box with", "five dozen liquor jugs."],
    ["Page two", "Sphinx of black quartz,", "judge my vow.", "How vexingly quick", "daft zebras jump!"],
]

// Draw real vector text (not pictures of text), 24pt, one line per row.
func writePDF(_ name: String, _ info: [CFString: Any]) {
    var box = CGRect(x: 0, y: 0, width: 612, height: 792)
    let ctx = CGContext(dir.appendingPathComponent(name) as CFURL, mediaBox: &box, info as CFDictionary)!
    let font = NSFont.systemFont(ofSize: 24)
    for lines in pages {
        ctx.beginPDFPage(nil)
        for (i, text) in lines.enumerated() {
            let line = CTLineCreateWithAttributedString(NSAttributedString(string: text, attributes: [.font: font]))
            ctx.textPosition = CGPoint(x: 72, y: 700 - CGFloat(i) * 48)
            CTLineDraw(line, ctx)
        }
        ctx.endPDFPage()
    }
    ctx.closePDF()
}

writePDF("normal.pdf", [:])
writePDF("locked.pdf", [kCGPDFContextUserPassword: "secret", kCGPDFContextOwnerPassword: "secret"])

// Signature: 400x150, transparent background, dark blue scribble and name.
let img = CGContext(data: nil, width: 400, height: 150, bitsPerComponent: 8, bytesPerRow: 0,
                    space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
img.setStrokeColor(red: 0.05, green: 0.1, blue: 0.4, alpha: 1)
img.setLineWidth(5)
img.setLineCap(.round)
img.move(to: CGPoint(x: 20, y: 60))
img.addCurve(to: CGPoint(x: 140, y: 70), control1: CGPoint(x: 50, y: 160), control2: CGPoint(x: 90, y: -20))
img.addCurve(to: CGPoint(x: 260, y: 60), control1: CGPoint(x: 180, y: 150), control2: CGPoint(x: 220, y: 0))
img.addCurve(to: CGPoint(x: 380, y: 80), control1: CGPoint(x: 300, y: 130), control2: CGPoint(x: 340, y: 20))
img.strokePath()
let sig = CTLineCreateWithAttributedString(NSAttributedString(string: "Signed", attributes: [
    .font: NSFont.boldSystemFont(ofSize: 36), .foregroundColor: NSColor(red: 0.05, green: 0.1, blue: 0.4, alpha: 1)]))
img.textPosition = CGPoint(x: 140, y: 100)
CTLineDraw(sig, img)
let dest = CGImageDestinationCreateWithURL(dir.appendingPathComponent("signature.png") as CFURL, UTType.png.identifier as CFString, 1, nil)!
CGImageDestinationAddImage(dest, img.makeImage()!, nil)
CGImageDestinationFinalize(dest)
print("wrote normal.pdf, locked.pdf, signature.png to \(dir.path)")
