# PDFCat

A very small PDF reader for macOS.

- Select and copy text.
- Highlight text in yellow, green or pink.
- Place a PNG signature on a page.
- Opens PDFs that need a password.

It uses Apple's PDFKit through the objc2 Rust crates.

## Install

```
./scripts/install.sh
```

This builds the app, copies it to `~/Applications/PDFCat.app` and makes it the default PDF app.
macOS shows a dialog to confirm the new default app: click "Use PDFCat".

## Keys

- Cmd+O: open a PDF
- Cmd+S: save
- Cmd+Shift+S: save as a new file
- Cmd+C: copy the selected text
