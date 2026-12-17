// Check a PDF: swift scripts/check_pdf.swift <file.pdf> [password]
// Per page: text length and start, Highlight annotations, image count.
import PDFKit

let doc = PDFDocument(url: URL(fileURLWithPath: CommandLine.arguments[1]))!
if CommandLine.arguments.count > 2 { doc.unlock(withPassword: CommandLine.arguments[2]) }

// Count image XObjects in a resource dictionary, and look inside Form XObjects
// (a re-rendered page can put the old page, with its images, in a Form).
func countImages(_ resources: CGPDFDictionaryRef?, depth: Int = 0) -> Int {
    var xobjects: CGPDFDictionaryRef?
    guard let resources, depth < 4, CGPDFDictionaryGetDictionary(resources, "XObject", &xobjects), let xobjects else { return 0 }
    var count = 0
    CGPDFDictionaryApplyBlock(xobjects, { _, object, _ in
        var stream: CGPDFStreamRef?
        guard CGPDFObjectGetValue(object, .stream, &stream), let stream, let dict = CGPDFStreamGetDictionary(stream) else { return true }
        var subtype: UnsafePointer<CChar>?
        CGPDFDictionaryGetName(dict, "Subtype", &subtype)
        let kind = subtype.map { String(cString: $0) }
        if kind == "Image" { count += 1 }
        if kind == "Form" {
            var inner: CGPDFDictionaryRef?
            CGPDFDictionaryGetDictionary(dict, "Resources", &inner)
            count += countImages(inner, depth: depth + 1)
        }
        return true
    }, nil)
    return count
}

var highlights = 0, images = 0, chars = 0
for i in 0..<doc.pageCount {
    let page = doc.page(at: i)!
    let text = page.string ?? ""
    let n = countImages(page.pageRef?.dictionary.flatMap { d in
        var r: CGPDFDictionaryRef?
        CGPDFDictionaryGetDictionary(d, "Resources", &r)
        return r
    })
    print("page \(i + 1): text_chars=\(text.count) images=\(n) text=\"\(text.prefix(60).replacingOccurrences(of: "\n", with: " "))\"")
    for a in page.annotations where a.type == "Highlight" {
        let c = a.color.usingColorSpace(.sRGB)!
        print(String(format: "  highlight color=%.2f,%.2f,%.2f bounds=%@", c.redComponent, c.greenComponent, c.blueComponent, NSStringFromRect(a.bounds)))
        highlights += 1
    }
    images += n
    chars += text.count
}
print("highlights=\(highlights) images=\(images) text_chars=\(chars)")
