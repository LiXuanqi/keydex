//! A nonactivating panel keeps the user's application in front and temporarily
//! accepts keyboard input. All AppKit calls run on the process main thread.
use crate::{
    catalog::Document,
    viewer::{self, Item},
};
use objc2::{
    MainThreadOnly,
    rc::{Retained, autoreleasepool},
};
use objc2_app_kit::*;
use objc2_foundation::{
    MainThreadMarker, NSDate, NSDefaultRunLoopMode, NSPoint, NSRect, NSSize, NSString,
};

const W: f64 = 710.;
const H: f64 = 490.;
const ROWS: usize = 8;
const STEP: f64 = 44.;

fn rect(x: f64, top: f64, w: f64, h: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, H - top - h), NSSize::new(w, h))
}

fn rounded(view: &NSView, color: &NSColor, radius: f64) {
    view.setWantsLayer(true);
    if let Some(layer) = view.layer() {
        layer.setCornerRadius(radius);
        layer.setBackgroundColor(Some(&color.CGColor()));
    }
}

fn label(
    parent: &NSView,
    text: &str,
    frame: NSRect,
    size: f64,
    color: &NSColor,
) -> Retained<NSTextField> {
    let field = NSTextField::labelWithString(&NSString::from_str(text), parent.mtm());
    field.setFrame(frame);
    field.setTextColor(Some(color));
    field.setFont(Some(&NSFont::systemFontOfSize(size)));
    field.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
    field.setMaximumNumberOfLines(1);
    parent.addSubview(&field);
    field
}

fn icon(parent: &NSView, name: &str, frame: NSRect, color: &NSColor) {
    let view = NSImageView::initWithFrame(NSImageView::alloc(parent.mtm()), frame);
    let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(
        &NSString::from_str(name),
        None,
    );
    view.setImage(image.as_deref());
    view.setContentTintColor(Some(color));
    parent.addSubview(&view);
}

fn surface(parent: &NSView, frame: NSRect, color: &NSColor, radius: f64) {
    let view = NSView::initWithFrame(NSView::alloc(parent.mtm()), frame);
    rounded(&view, color, radius);
    parent.addSubview(&view);
}

fn draw(parent: &NSView, rows: &[&Item], selected: usize, offset: usize) {
    let main = NSColor::labelColor();
    let hint = NSColor::secondaryLabelColor();
    let accent = NSColor::controlAccentColor();
    let warning = NSColor::systemOrangeColor();
    let tint = accent.colorWithAlphaComponent(0.13);
    let neutral = main.colorWithAlphaComponent(0.075);
    let count = if rows.is_empty() {
        "0 results".into()
    } else {
        format!("{} of {}", selected + 1, rows.len())
    };
    label(parent, &count, rect(W - 195., 24., 92., 20.), 13., &hint)
        .setAlignment(NSTextAlignment::Right);
    for (i, (x, name)) in [(24., "APP"), (151., "ACTION"), (W - 128., "SHORTCUT")]
        .into_iter()
        .enumerate()
    {
        let field = label(parent, name, rect(x, 76., 102., 16.), 11., &hint);
        field.setFont(Some(&NSFont::boldSystemFontOfSize(11.)));
        if i == 2 {
            field.setAlignment(NSTextAlignment::Right)
        }
    }
    if rows.is_empty() {
        label(
            parent,
            "No matching shortcuts",
            rect(0., 225., W, 28.),
            18.,
            &main,
        )
        .setAlignment(NSTextAlignment::Center);
        label(
            parent,
            "Try an app name, an action or a key.",
            rect(0., 257., W, 22.),
            14.,
            &hint,
        )
        .setAlignment(NSTextAlignment::Center);
    }
    for (pos, item) in rows.iter().skip(offset).take(ROWS).enumerate() {
        let top = 96. + pos as f64 * STEP;
        let active = offset + pos == selected;
        if active {
            surface(parent, rect(10., top, W - 20., STEP - 2.), &tint, 9.);
            surface(parent, rect(11., top + 10., 3., 22.), &accent, 1.5);
        }
        let mut right = W - 24.;
        for cap in item.caps.iter().rev() {
            let width = (cap.chars().count() as f64 * 8. + 16.).clamp(28., 94.);
            right -= width;
            surface(parent, rect(right, top + 8., width, 26.), &neutral, 6.);
            label(
                parent,
                cap,
                rect(right + 1., top + 12., width - 2., 19.),
                13.,
                &main,
            )
            .setAlignment(NSTextAlignment::Center);
            right -= 5.;
        }
        label(
            parent,
            &item.app,
            rect(24., top + 13., 113., 19.),
            13.,
            if active { &accent } else { &hint },
        );
        let x = if item.conflict {
            icon(
                parent,
                "exclamationmark.triangle.fill",
                rect(151., top + 13., 16., 16.),
                &warning,
            );
            174.
        } else {
            151.
        };
        label(
            parent,
            &item.title,
            rect(x, top + 11., (right - x - 8.).max(10.), 22.),
            15.,
            &main,
        );
    }
    if let Some(item) = rows.get(selected) {
        label(
            parent,
            &item.detail,
            rect(24., 459., 420., 20.),
            12.,
            if item.conflict { &warning } else { &hint },
        );
    }
}

pub fn show(doc: Document) -> Result<(), String> {
    let mtm = MainThreadMarker::new().ok_or("Keydex requires the main thread")?;
    let items = viewer::items(&doc);
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    app.finishLaunching();
    let screen = NSScreen::mainScreen(mtm)
        .ok_or("No active screen")?
        .visibleFrame();
    let frame = NSRect::new(
        NSPoint::new(
            screen.origin.x + (screen.size.width - W) / 2.,
            screen.origin.y + (screen.size.height - H) / 2.,
        ),
        NSSize::new(W, H),
    );
    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(mtm),
        frame,
        NSWindowStyleMask::Titled
            | NSWindowStyleMask::FullSizeContentView
            | NSWindowStyleMask::NonactivatingPanel,
        NSBackingStoreType::Buffered,
        false,
    );
    panel.setTitle(&NSString::from_str("Keydex"));
    panel.setTitleVisibility(NSWindowTitleVisibility::Hidden);
    panel.setTitlebarAppearsTransparent(true);
    panel.setMovable(false);
    panel.setFloatingPanel(true);
    panel.setHidesOnDeactivate(false);
    panel.setBecomesKeyOnlyIfNeeded(false);
    panel.setLevel(NSFloatingWindowLevel);
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );
    let root = panel.contentView().ok_or("Missing panel content")?;
    surface(
        &root,
        rect(0., 0., W, H),
        &NSColor::windowBackgroundColor(),
        14.,
    );
    let hint = NSColor::secondaryLabelColor();
    let accent = NSColor::controlAccentColor();
    icon(&root, "magnifyingglass", rect(21., 20., 23., 23.), &accent);
    label(&root, "Keydex", rect(W - 90., 22., 72., 24.), 15., &accent)
        .setFont(Some(&NSFont::boldSystemFontOfSize(15.)));
    for y in [63., 447.] {
        surface(&root, rect(0., y, W, 1.), &NSColor::separatorColor(), 0.)
    }
    label(
        &root,
        "↑ ↓   Navigate      esc   Close",
        rect(W - 244., 459., 220., 20.),
        12.,
        &hint,
    )
    .setAlignment(NSTextAlignment::Right);
    let search = NSTextField::textFieldWithString(&NSString::from_str(""), mtm);
    search.setPlaceholderString(Some(&NSString::from_str("Search shortcuts, apps or keys")));
    search.setBezeled(false);
    search.setBordered(false);
    search.setDrawsBackground(false);
    search.setFocusRingType(NSFocusRingType::None);
    search.setUsesSingleLineMode(true);
    search.setFont(Some(&NSFont::systemFontOfSize(20.)));
    search.setFrame(rect(54., 18., W - 255., 30.));
    let list = NSView::initWithFrame(NSView::alloc(mtm), rect(0., 0., W, H));
    root.addSubview(&list);
    root.addSubview(&search);
    let mut query = String::new();
    let mut rows: Vec<_> = items.iter().collect();
    let mut selected: usize = 0;
    let mut offset = 0;
    draw(&list, &rows, 0, 0);
    panel.makeKeyAndOrderFront(None);
    if !panel.makeFirstResponder(Some(&search)) {
        return Err("Could not focus Keydex search".into());
    }
    // Process only events delivered to this panel. The timer lets the loop
    // notice a lost key window even if no more input arrives in this process.
    while panel.isKeyWindow() {
        let keep = autoreleasepool(|_| {
            let deadline = NSDate::dateWithTimeIntervalSinceNow(0.2);
            // SAFETY: Foundation exports this immutable run-loop mode on macOS.
            let mode = unsafe { NSDefaultRunLoopMode };
            let Some(event) = app.nextEventMatchingMask_untilDate_inMode_dequeue(
                NSEventMask::Any,
                Some(&deadline),
                mode,
                true,
            ) else {
                return true;
            };
            let last = selected;
            let last_offset = offset;
            match event.r#type() {
                NSEventType::KeyDown => match event.keyCode() {
                    53 => return false,
                    125 => selected = (selected + 1).min(rows.len().saturating_sub(1)),
                    126 => selected = selected.saturating_sub(1),
                    36 => {}
                    _ => app.sendEvent(&event),
                },
                NSEventType::LeftMouseDown if event.locationInWindow().y < H - 96. => {
                    let pos = ((H - 96. - event.locationInWindow().y) / STEP) as usize;
                    if pos < ROWS && offset + pos < rows.len() {
                        selected = offset + pos
                    }
                }
                NSEventType::ScrollWheel => {
                    if event.scrollingDeltaY() < 0. {
                        selected = (selected + 1).min(rows.len().saturating_sub(1))
                    } else if event.scrollingDeltaY() > 0. {
                        selected = selected.saturating_sub(1)
                    }
                }
                _ => app.sendEvent(&event),
            }
            let current = search.stringValue().to_string().to_lowercase();
            if query != current || selected != last {
                if query != current {
                    query = current;
                    rows = items.iter().filter(|item| item.matches(&query)).collect();
                    selected = 0;
                }
                offset = last_offset
                    .min(selected)
                    .max((selected + 1).saturating_sub(ROWS));
                for child in list.subviews().to_vec() {
                    child.removeFromSuperview()
                }
                draw(&list, &rows, selected, offset);
            }
            app.updateWindows();
            true
        });
        if !keep {
            break;
        }
    }
    panel.orderOut(None);
    Ok(())
}
