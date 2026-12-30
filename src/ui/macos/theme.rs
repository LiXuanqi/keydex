use objc2::rc::Retained;
use objc2_app_kit::{NSColor, NSFont};
use objc2_foundation::{NSPoint, NSRect, NSSize};

pub const W: f64 = 726.;
pub const H: f64 = 502.;
pub const ROWS: usize = 8;
pub const STEP: f64 = 44.;
pub const TOP: f64 = 96.;
pub const FOOT: f64 = TOP + STEP * ROWS as f64 + 6.;
pub const MARGIN: f64 = 24.;
pub const ACTION: f64 = 162.;
pub const SEARCH_SIZE: f64 = 20.;
pub const BODY: f64 = 15.;
pub const SMALL: f64 = 13.;
pub const NOTE: f64 = 12.;
pub const HEADER: f64 = 11.;
pub const CAP_HEIGHT: f64 = 26.;

pub struct Theme {
    pub text: Retained<NSColor>,
    pub hint: Retained<NSColor>,
    pub accent: Retained<NSColor>,
    pub warning: Retained<NSColor>,
    pub background: Retained<NSColor>,
    pub line: Retained<NSColor>,
    pub selected: Retained<NSColor>,
    pub keycap: Retained<NSColor>,
}

impl Theme {
    pub fn system() -> Self {
        let text = NSColor::labelColor();
        let accent = NSColor::controlAccentColor();
        Self {
            selected: accent.colorWithAlphaComponent(0.13),
            keycap: text.colorWithAlphaComponent(0.075),
            text,
            accent,
            hint: NSColor::secondaryLabelColor(),
            warning: NSColor::systemOrangeColor(),
            background: NSColor::windowBackgroundColor(),
            line: NSColor::separatorColor(),
        }
    }
}

pub fn bold(size: f64) -> Retained<NSFont> {
    NSFont::boldSystemFontOfSize(size)
}
pub fn rect(x: f64, top: f64, w: f64, h: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, H - top - h), NSSize::new(w, h))
}
