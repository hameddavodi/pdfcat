#!/bin/bash
# Build PDFCat.app, install it to ~/Applications and make it the default PDF app.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --release

APP=target/PDFCat.app
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp AppIcon.icns "$APP/Contents/Resources/AppIcon.icns"
cp target/release/pdfcat "$APP/Contents/MacOS/pdfcat"
cp Info.plist "$APP/Contents/Info.plist"
# Ad-hoc signature: Apple Silicon Macs want every app signed.
codesign --force -s - "$APP"

DEST="$HOME/Applications/PDFCat.app"
mkdir -p "$HOME/Applications"
rm -rf "$DEST"
cp -R "$APP" "$DEST"
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "$DEST"

# macOS shows a dialog here: click "Use PDFCat". The call waits for your answer.
echo "Please confirm the dialog to make PDFCat the default PDF app."
swift - "$DEST" <<'EOF'
import AppKit
import UniformTypeIdentifiers
let url = URL(fileURLWithPath: CommandLine.arguments[1])
// Registering takes a moment. Wait until macOS knows PDFCat can open PDFs.
while !NSWorkspace.shared.urlsForApplications(toOpen: .pdf).map(\.path).contains(url.path) { sleep(1) }
let done = DispatchSemaphore(value: 0)
NSWorkspace.shared.setDefaultApplication(at: url, toOpen: .pdf) { error in
    if let error { print("Not changed: \(error.localizedDescription)") }
    done.signal()
}
done.wait()
let app = NSWorkspace.shared.urlForApplication(toOpen: .pdf)!
print("Default PDF app: \(app.path)")
exit(Bundle(url: app)?.bundleIdentifier == "com.pdfcat.app" ? 0 : 1)
EOF
