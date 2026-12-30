//! A nonactivating panel keeps the user's application in front and temporarily
//! accepts keyboard input. All AppKit calls run on the process main thread.
use super::{events, render::View, theme::*};
use crate::ui::state::Palette;
use objc2::{MainThreadOnly, rc::autoreleasepool};
use objc2_app_kit::*;
use objc2_foundation::{MainThreadMarker, NSPoint, NSRect, NSSize, NSString};

pub fn show(mut state: Palette<'_>) -> Result<(), String> {
    autoreleasepool(|_| open(&mut state))
}
fn open(state: &mut Palette<'_>) -> Result<(), String> {
    let mtm = MainThreadMarker::new().ok_or("Keydex requires the main thread")?;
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
    let mut view = View::new(&root);
    view.update(state);
    panel.makeKeyAndOrderFront(None);
    if !panel.makeFirstResponder(Some(&view.search)) {
        return Err("Could not focus Keydex search".into());
    }
    events::run(&app, &panel, state, &mut view);
    panel.orderOut(None);
    Ok(())
}
