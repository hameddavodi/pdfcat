# PDFCat: a lightweight PDF reader for macOS

PDFCat is a tiny, fast, native PDF reader for Mac, written in Rust.
The download is 272 KB. The whole app is 656 KB on disk.

It does three things: select and copy text, highlight in yellow, green or pink, and sign a PDF with a PNG signature. It also opens password-protected PDFs.

[Download PDFCat.app](https://github.com/hameddavodi/pdfcat/releases/latest)

## How light is it

| What | Size |
|---|---|
| Download (zip) | 272 KB |
| App on disk | 656 KB |
| Program file | 541 KB |
| Source code | 1 Rust file, 441 lines |
| Rust crates | 5 (the objc2 family) |
| Time to open a PDF | about 0.5 seconds |

Measured on an Apple Silicon Mac with macOS 27.

## Why it is so small

- No bundled PDF engine. PDFCat uses PDFKit, the PDF engine that is already part of macOS.
- No Electron, no web view, no browser inside the app.
- No background process, no updater, no telemetry, no account.
- Native macOS window and toolbar, so the system draws the interface.
- Rust, with only the small objc2 crates that talk to macOS.

## A small PDF reader with only what you need

- Select text and copy it
- Highlight text in three colors
- Add a signature from a PNG file
- Open PDFs that need a password
- Save, or save as a new file
