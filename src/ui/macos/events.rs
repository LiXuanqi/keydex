use super::{render::View, theme::*};
use crate::ui::state::{Nav, Palette};
use objc2::rc::autoreleasepool;
use objc2_app_kit::*;
use objc2_foundation::{NSDate, NSDefaultRunLoopMode};

// Key codes refer to physical navigation keys, independent of keyboard layout.
fn navigation(event: &NSEvent) -> Option<Nav> {
    let flags = event.modifierFlags();
    let cmd = flags.contains(NSEventModifierFlags::Command);
    match event.keyCode() {
        125 if cmd => Some(Nav::Last),
        126 if cmd => Some(Nav::First),
        125 => Some(Nav::Down),
        126 => Some(Nav::Up),
        116 => Some(Nav::PageUp),
        121 => Some(Nav::PageDown),
        115 => Some(Nav::First),
        119 => Some(Nav::Last),
        48 if flags.contains(NSEventModifierFlags::Shift) => Some(Nav::PreviousGroup),
        48 => Some(Nav::NextGroup),
        _ => None,
    }
}

pub fn run<'a>(app: &NSApplication, panel: &NSPanel, state: &mut Palette<'a>, view: &mut View<'a>) {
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
            let nav = match event.r#type() {
                NSEventType::KeyDown => match event.keyCode() {
                    53 => return false,
                    36 | 76 => return true,
                    _ => navigation(&event),
                },
                NSEventType::LeftMouseDown => {
                    let y = height(state.len()) - event.locationInWindow().y - TOP;
                    (0.0..STEP * ROWS as f64)
                        .contains(&y)
                        .then_some(Nav::Click((y / STEP) as usize))
                }
                NSEventType::ScrollWheel if event.scrollingDeltaY() < 0. => Some(Nav::Down),
                NSEventType::ScrollWheel if event.scrollingDeltaY() > 0. => Some(Nav::Up),
                _ => None,
            };
            let changed = if let Some(nav) = nav {
                state.navigate(nav)
            } else {
                app.sendEvent(&event);
                state.filter(view.search.stringValue().to_string())
            };
            if changed {
                view.update(state)
            }
            app.updateWindows();
            true
        });
        if !keep {
            break;
        }
    }
}
