use std::cell::RefCell;

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject, Sel};
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel,
};
use objc2_app_kit::*;
use objc2_core_foundation::{CFMutableData, CGPoint, CGRect, CGSize};
use objc2_core_graphics::*;
use objc2_foundation::*;
use objc2_pdf_kit::*;

// PDFView that places a pending signature image on the next click.
define_class!(
    #[unsafe(super(PDFView, NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = RefCell<Option<Retained<CGImage>>>]
    struct SigView;

    impl SigView {
        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, event: &NSEvent) {
            match self.ivars().take() {
                Some(img) => place_signature(self, event, &img),
                None => unsafe { msg_send![super(self), mouseDown: event] },
            }
        }
    }
);

struct Ivars {
    window: Retained<NSWindow>,
    view: Retained<SigView>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl NSApplicationDelegate for Delegate {
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn did_finish_launching(&self, _n: &NSNotification) {
            #[allow(deprecated)]
            NSApplication::sharedApplication(self.mtm()).activateIgnoringOtherApps(true);
        }

        #[unsafe(method(application:openURLs:))]
        fn open_urls(&self, _app: &NSApplication, urls: &NSArray<NSURL>) {
            if let Some(url) = urls.lastObject() {
                self.open_url(&url);
            }
        }

        #[unsafe(method(applicationShouldTerminateAfterLastWindowClosed:))]
        fn quit_after_close(&self, _app: &NSApplication) -> bool {
            true
        }
    }

    impl Delegate {
        #[unsafe(method(open:))]
        fn open(&self, _sender: Option<&AnyObject>) {
            let panel = NSOpenPanel::openPanel(self.mtm());
            #[allow(deprecated)]
            panel.setAllowedFileTypes(Some(&NSArray::from_slice(&[ns_string!("pdf")])));
            if panel.runModal() == NSModalResponseOK
                && let Some(url) = panel.URL()
            {
                self.open_url(&url);
            }
        }

        #[unsafe(method(yellow:))]
        fn yellow(&self, _sender: Option<&AnyObject>) {
            self.highlight(&NSColor::systemYellowColor());
        }

        #[unsafe(method(green:))]
        fn green(&self, _sender: Option<&AnyObject>) {
            self.highlight(&NSColor::systemGreenColor());
        }

        #[unsafe(method(pink:))]
        fn pink(&self, _sender: Option<&AnyObject>) {
            self.highlight(&NSColor::systemPinkColor());
        }

        #[unsafe(method(signature:))]
        fn signature(&self, _sender: Option<&AnyObject>) {
            let view = &self.ivars().view;
            if unsafe { view.document() }.is_none() {
                return;
            }
            let panel = NSOpenPanel::openPanel(self.mtm());
            #[allow(deprecated)]
            panel.setAllowedFileTypes(Some(&NSArray::from_slice(&[ns_string!("png")])));
            if panel.runModal() != NSModalResponseOK {
                return;
            }
            let Some(url) = panel.URL() else { return };
            let Some(image) = NSImage::initWithContentsOfURL(NSImage::alloc(), &url) else { return };
            let cg = unsafe {
                image.CGImageForProposedRect_context_hints(std::ptr::null_mut(), None, None)
            };
            // The next click on the page places it (see SigView::mouse_down).
            *view.ivars().borrow_mut() = cg;
        }

        #[unsafe(method(save:))]
        fn save(&self, _sender: Option<&AnyObject>) {
            let Some(doc) = (unsafe { self.ivars().view.document() }) else { return };
            let Some(url) = (unsafe { doc.documentURL() }) else { return };
            if !unsafe { doc.writeToURL(&url) } {
                NSBeep();
            }
        }
    }
);

impl Delegate {
    fn open_url(&self, url: &NSURL) {
        let Some(doc) = (unsafe { PDFDocument::initWithURL(PDFDocument::alloc(), url) }) else {
            return NSBeep();
        };
        if unsafe { doc.isLocked() } && !ask_password(&doc, self.mtm()) {
            return;
        }
        let Ivars { window, view } = self.ivars();
        unsafe { view.setDocument(Some(&doc)) };
        // Auto-scale zooms around the middle of the view, which hides the top
        // of page 1. Lay out now, then go back to the top.
        unsafe {
            view.layoutDocumentView();
            view.documentView()
                .unwrap()
                .scrollPoint(NSPoint::new(0.0, 0.0));
        }
        if let Some(path) = url.path() {
            window.setTitleWithRepresentedFilename(&path);
        }
    }

    // One highlight annotation per selected line, on that line's page.
    fn highlight(&self, color: &NSColor) {
        let view = &self.ivars().view;
        let Some(selection) = (unsafe { view.currentSelection() }) else {
            return;
        };
        for line in unsafe { selection.selectionsByLine() } {
            for page in unsafe { line.pages() } {
                let note = unsafe {
                    PDFAnnotation::initWithBounds_forType_withProperties(
                        PDFAnnotation::alloc(),
                        line.boundsForPage(&page),
                        PDFAnnotationSubtypeHighlight,
                        None,
                    )
                };
                unsafe {
                    note.setColor(color);
                    page.addAnnotation(&note);
                }
            }
        }
        unsafe { view.clearSelection() };
    }
}

// Ask until the password is right. Returns false when the user cancels.
fn ask_password(doc: &PDFDocument, mtm: MainThreadMarker) -> bool {
    let mut message = ns_string!("This PDF needs a password.");
    loop {
        let alert = NSAlert::new(mtm);
        alert.setMessageText(message);
        alert.addButtonWithTitle(ns_string!("OK"));
        alert.addButtonWithTitle(ns_string!("Cancel"));
        let field = NSSecureTextField::initWithFrame(
            NSSecureTextField::alloc(mtm),
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(240.0, 24.0)),
        );
        alert.setAccessoryView(Some(&field));
        alert.window().setInitialFirstResponder(Some(&field));
        if alert.runModal() != NSAlertFirstButtonReturn {
            return false;
        }
        if unsafe { doc.unlockWithPassword(&field.stringValue()) } {
            return true;
        }
        message = ns_string!("Wrong password. Try again.");
    }
}

// PDFKit does not reliably save custom-drawn annotations, so we flatten:
// draw the page and the image into a new one-page PDF and swap the pages.
// Text stays vector. Annotations (highlights, links, form fields) are moved
// to the new page as they are. The page is drawn unrotated and the rotation
// is set again on the new page, so all coordinates stay the same.
fn place_signature(view: &SigView, event: &NSEvent, img: &CGImage) {
    let p = view.convertPoint_fromView(event.locationInWindow(), None);
    let (Some(page), Some(doc)) = (unsafe { view.pageForPoint_nearest(p, true) }, unsafe {
        view.document()
    }) else {
        return;
    };
    let q = unsafe { view.convertPoint_toPage(p, &page) };
    let rotation = unsafe { page.rotation() };
    let notes = unsafe { page.annotations() };
    for note in &notes {
        unsafe { page.removeAnnotation(&note) };
    }
    unsafe { page.setRotation(0) };
    let box_ = PDFDisplayBox::MediaBox;
    let media = unsafe { page.boundsForBox(box_) };
    let w = 150.0;
    let h = w * CGImage::height(Some(img)) as f64 / CGImage::width(Some(img)) as f64;

    let data = CFMutableData::new(None, 0).unwrap();
    let consumer = CGDataConsumer::with_cf_data(Some(&data));
    let ctx = unsafe { CGPDFContextCreate(consumer.as_deref(), &media, None) }.unwrap();
    unsafe { CGPDFContextBeginPage(Some(&ctx), None) };
    // drawWithBox moves the box origin to 0,0; undo that.
    CGContext::translate_ctm(Some(&ctx), media.origin.x, media.origin.y);
    unsafe { page.drawWithBox_toContext(box_, &ctx) };
    // Turn the image so it looks upright on a rotated page.
    CGContext::translate_ctm(Some(&ctx), q.x - media.origin.x, q.y - media.origin.y);
    CGContext::rotate_ctm(Some(&ctx), (rotation as f64).to_radians());
    let rect = CGRect::new(CGPoint::new(-w / 2.0, -h / 2.0), CGSize::new(w, h));
    CGContext::draw_image(Some(&ctx), rect, Some(img));
    CGPDFContextEndPage(Some(&ctx));
    CGPDFContextClose(Some(&ctx));

    let new_doc = unsafe {
        PDFDocument::initWithData(PDFDocument::alloc(), &NSData::with_bytes(&data.to_vec()))
    }
    .unwrap();
    let new_page = unsafe { new_doc.pageAtIndex(0) }.unwrap();
    let index = unsafe { doc.indexForPage(&page) };
    unsafe {
        new_page.setRotation(rotation);
        for note in &notes {
            new_page.addAnnotation(&note);
        }
        doc.insertPage_atIndex(&new_page, index);
        doc.removePageAtIndex(index + 1);
    }
}

fn button(
    title: &str,
    action: Sel,
    target: &Delegate,
    mtm: MainThreadMarker,
) -> Retained<NSButton> {
    unsafe {
        NSButton::buttonWithTitle_target_action(
            &NSString::from_str(title),
            Some(target),
            Some(action),
            mtm,
        )
    }
}

fn menu_item(menu: &NSMenu, title: &str, action: Sel, key: &str, target: Option<&Delegate>) {
    let item = unsafe {
        menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str(title),
            Some(action),
            &NSString::from_str(key),
        )
    };
    if let Some(target) = target {
        unsafe { item.setTarget(Some(target)) };
    }
}

fn main() {
    let mtm = MainThreadMarker::new().unwrap();
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);

    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(900.0, 700.0)),
            NSWindowStyleMask::Titled
                | NSWindowStyleMask::Closable
                | NSWindowStyleMask::Miniaturizable
                | NSWindowStyleMask::Resizable,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    unsafe { window.setReleasedWhenClosed(false) };
    window.setTitle(ns_string!("PDFCat"));

    let bar_h = 40.0;
    let view = SigView::alloc(mtm).set_ivars(RefCell::new(None));
    let view: Retained<SigView> = unsafe {
        msg_send![super(view), initWithFrame: NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(900.0, 700.0 - bar_h))]
    };
    unsafe { view.setAutoScales(true) };
    view.setAutoresizingMask(
        NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
    );

    let delegate = Delegate::alloc(mtm).set_ivars(Ivars {
        window: window.clone(),
        view: view.clone(),
    });
    let delegate: Retained<Delegate> = unsafe { msg_send![super(delegate), init] };

    let buttons = [
        button("Open", sel!(open:), &delegate, mtm),
        button("Yellow", sel!(yellow:), &delegate, mtm),
        button("Green", sel!(green:), &delegate, mtm),
        button("Pink", sel!(pink:), &delegate, mtm),
        button("Signature", sel!(signature:), &delegate, mtm),
        button("Save", sel!(save:), &delegate, mtm),
    ];
    // A color dot before the label. The label keeps the normal text color so
    // it stays easy to read in light and dark mode.
    let dot = NSImage::imageWithSystemSymbolName_accessibilityDescription(
        ns_string!("circle.fill"),
        None,
    )
    .unwrap();
    for (b, color) in buttons[1..4].iter().zip([
        NSColor::systemYellowColor(),
        NSColor::systemGreenColor(),
        NSColor::systemPinkColor(),
    ]) {
        let tint =
            NSImageSymbolConfiguration::configurationWithPaletteColors(&NSArray::from_slice(&[
                &*color,
            ]));
        b.setImage(dot.imageWithSymbolConfiguration(&tint).as_deref());
        b.setImagePosition(NSCellImagePosition::ImageLeading);
    }
    let views: Vec<&NSView> = buttons.iter().map(|b| &****b).collect();
    let bar = NSStackView::stackViewWithViews(&NSArray::from_slice(&views), mtm);
    // The stack sizes itself (24 high). 8 above and below centers it in the bar.
    bar.setFrameOrigin(NSPoint::new(0.0, 700.0 - bar_h + 8.0));
    bar.setEdgeInsets(NSEdgeInsets {
        top: 0.0,
        left: 8.0,
        bottom: 0.0,
        right: 8.0,
    });
    bar.setAutoresizingMask(NSAutoresizingMaskOptions::ViewMinYMargin);

    let content = window.contentView().unwrap();
    content.addSubview(&bar);
    content.addSubview(&view);

    // Main menu: Cmd+C only works when an Edit > Copy item sends copy: to the first responder.
    let menubar = NSMenu::new(mtm);
    for (title, items) in [
        ("PDFCat", vec![("Quit PDFCat", sel!(terminate:), "q", None)]),
        (
            "File",
            vec![
                ("Open…", sel!(open:), "o", Some(&*delegate)),
                ("Save", sel!(save:), "s", Some(&*delegate)),
            ],
        ),
        ("Edit", vec![("Copy", sel!(copy:), "c", None)]),
    ] {
        let menu = NSMenu::initWithTitle(NSMenu::alloc(mtm), &NSString::from_str(title));
        for (t, action, key, target) in items {
            menu_item(&menu, t, action, key, target);
        }
        let item = NSMenuItem::new(mtm);
        item.setSubmenu(Some(&menu));
        menubar.addItem(&item);
    }
    app.setMainMenu(Some(&menubar));

    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    window.center();
    window.makeKeyAndOrderFront(None);
    app.run();
}
