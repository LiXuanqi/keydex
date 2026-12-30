use objc2::rc::Retained;
use objc2_app_kit::*;
use objc2_foundation::{NSArray, NSPoint, NSRect, NSSize};

pub const W: f64 = 736.;
pub const ROWS: usize = 8;
pub const STEP: f64 = 45.;
pub const TOP: f64 = 99.;
pub const FOOTER: f64 = 46.;
pub const H: f64 = TOP + STEP * ROWS as f64 + 9. + FOOTER;
pub const MARGIN: f64 = 24.;
pub const ACTION: f64 = 170.;
pub const BODY: f64 = 15.;
pub const SMALL: f64 = 13.;
pub const NOTE: f64 = 12.;
pub const MEDIUM: f64 = 0.23;
pub const SEMIBOLD: f64 = 0.3;

pub fn height(count: usize) -> f64 {
    let slots = if count == 0 { 3 } else { count.min(ROWS) };
    H - (ROWS - slots) as f64 * STEP
}

type Color = Retained<NSColor>;
pub struct Theme {
    pub text: Color,
    pub hint: Color,
    pub accent: Color,
    pub warning: Color,
    pub background: Color,
    pub footer: Color,
    pub line: Color,
    pub selected: Color,
    pub keycap: Color,
    pub edge: Color,
    pub active_key: Color,
    pub active_edge: Color,
}

impl Theme {
    pub fn system(root: &NSView) -> Self {
        // SAFETY: These immutable appearance names are provided by AppKit.
        let dark = unsafe {
            let names = NSArray::from_slice(&[NSAppearanceNameAqua, NSAppearanceNameDarkAqua]);
            root.effectiveAppearance()
                .bestMatchFromAppearancesWithNames(&names)
                .is_some_and(|name| name.isEqualToString(NSAppearanceNameDarkAqua))
        };
        let color = |day: u32, night: u32| {
            let rgb = if dark { night } else { day };
            let channel = |shift: u32| ((rgb >> shift) & 255) as f64 / 255.;
            NSColor::colorWithSRGBRed_green_blue_alpha(channel(16), channel(8), channel(0), 1.)
        };
        Self {
            text: color(0x1c2030, 0xf1f2f8),
            hint: color(0x606678, 0xafb5c7),
            accent: color(0x4f46c6, 0xb9b3ff),
            warning: color(0xa25400, 0xffbd65),
            background: color(0xfdfdff, 0x202128),
            footer: color(0xf5f6f9, 0x262830),
            line: color(0xe5e6ee, 0x393b46),
            selected: color(0xeeedff, 0x383659),
            keycap: color(0xf7f8fb, 0x30323b),
            edge: color(0xd8dbe5, 0x494b58),
            active_key: color(0xfdfcff, 0x484574),
            active_edge: color(0xccc9f5, 0x666299),
        }
    }
}

pub fn rect(x: f64, top: f64, w: f64, h: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, H - top - h), NSSize::new(w, h))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn palette_fits_the_results() {
        assert_eq!(height(1) + STEP, height(2));
        assert_eq!(height(0), height(3));
        assert_eq!(height(53), H);
    }
}
