use super::theme::*;
use crate::ui::{search::Item, state::Palette};
use objc2::{MainThreadOnly, Message, rc::Retained};
use objc2_app_kit::*;
use objc2_foundation::{NSPoint, NSRect, NSString};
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

fn icon(parent: &NSView, name: &str, frame: NSRect, color: &NSColor) -> Retained<NSImageView> {
    let view = NSImageView::initWithFrame(NSImageView::alloc(parent.mtm()), frame);
    let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(
        &NSString::from_str(name),
        None,
    );
    view.setImage(image.as_deref());
    view.setContentTintColor(Some(color));
    parent.addSubview(&view);
    view
}

fn surface(parent: &NSView, frame: NSRect, color: &NSColor, radius: f64) -> Retained<NSView> {
    let view = NSView::initWithFrame(NSView::alloc(parent.mtm()), frame);
    rounded(&view, color, radius);
    parent.addSubview(&view);
    view
}

type Label = Retained<NSTextField>;

struct Cap {
    base: Retained<NSView>,
    text: Label,
}

impl Cap {
    fn new(parent: &NSView, t: &Theme) -> Self {
        let base = surface(parent, NSRect::ZERO, &t.keycap, 6.);
        let text = label(parent, "", NSRect::ZERO, SMALL, &t.text);
        text.setAlignment(NSTextAlignment::Center);
        Self { base, text }
    }
    fn place(&self, value: Option<&String>, right: &mut f64, top: f64) {
        self.base.setHidden(value.is_none());
        self.text.setHidden(value.is_none());
        if let Some(value) = value {
            self.text.setStringValue(&NSString::from_str(value));
            self.text.sizeToFit();
            let w = (self.text.frame().size.width.ceil() + 14.).clamp(28., 98.);
            *right -= w;
            self.base.setFrame(rect(*right, top + 8., w, CAP_HEIGHT));
            self.text
                .setFrame(rect(*right + 1., top + 12., w - 2., 19.));
            *right -= 5.;
        }
    }
}

struct Slot<'a> {
    group: Label,
    action: Label,
    alert: Retained<NSImageView>,
    caps: Vec<Cap>,
    item: Option<&'a Item>,
}

impl<'a> Slot<'a> {
    fn new(root: &NSView, top: f64, t: &Theme) -> Self {
        Self {
            group: label(
                root,
                "",
                rect(MARGIN, top + 13., ACTION - MARGIN - 10., 19.),
                SMALL,
                &t.hint,
            ),
            action: label(root, "", NSRect::ZERO, BODY, &t.text),
            alert: icon(
                root,
                "exclamationmark.triangle.fill",
                rect(ACTION, top + 13., 16., 16.),
                &t.warning,
            ),
            caps: Vec::new(),
            item: None,
        }
    }
    fn bind(
        &mut self,
        root: &NSView,
        t: &Theme,
        top: f64,
        item: Option<&'a Item>,
        show_group: bool,
    ) {
        self.group.setHidden(!show_group);
        if self
            .item
            .zip(item)
            .is_some_and(|(old, new)| std::ptr::eq(old, new))
        {
            return;
        }
        self.item = item;
        self.alert.setHidden(!item.is_some_and(|i| i.conflict));
        self.action.setHidden(item.is_none());
        let mut right = W - MARGIN;
        let caps = item.map_or(&[][..], |i| i.caps.as_slice());
        while self.caps.len() < caps.len() {
            self.caps.push(Cap::new(root, t))
        }
        let mut keys = caps.iter().rev();
        for cap in &self.caps {
            cap.place(keys.next(), &mut right, top)
        }
        if let Some(item) = item {
            self.group.setStringValue(&NSString::from_str(&item.group));
            let x = ACTION + if item.conflict { 23. } else { 0. };
            self.action
                .setFrame(rect(x, top + 11., (right - x - 8.).max(10.), 22.));
            self.action.setStringValue(&NSString::from_str(&item.title));
            self.action
                .setToolTip(Some(&NSString::from_str(&item.title)));
        }
    }
}

pub struct View<'a> {
    root: Retained<NSView>,
    pub search: Label,
    theme: Theme,
    slots: Vec<Slot<'a>>,
    highlight: Retained<NSView>,
    count: Label,
    detail: Label,
    empty: [Label; 2],
    previous: Option<usize>,
}

impl<'a> View<'a> {
    pub fn new(root: &NSView) -> Self {
        let t = Theme::system();
        surface(root, rect(0., 0., W, H), &t.background, 14.);
        icon(root, "magnifyingglass", rect(21., 20., 23., 23.), &t.accent);
        label(
            root,
            "Keydex",
            rect(W - 90., 22., 72., 24.),
            BODY,
            &t.accent,
        )
        .setFont(Some(&bold(BODY)));
        for y in [63., FOOT] {
            surface(root, rect(0., y, W, 1.), &t.line, 0.);
        }
        let count = label(root, "", rect(W - 218., 24., 113., 20.), SMALL, &t.hint);
        count.setAlignment(NSTextAlignment::Right);
        for (x, name) in [
            (MARGIN, "GROUP"),
            (ACTION, "ACTION"),
            (W - 128., "SHORTCUT"),
        ] {
            let field = label(root, name, rect(x, 76., 102., 16.), HEADER, &t.hint);
            field.setFont(Some(&bold(HEADER)));
            if name == "SHORTCUT" {
                field.setAlignment(NSTextAlignment::Right)
            }
        }
        let detail = label(
            root,
            "",
            rect(MARGIN, FOOT + 16., W - 330., 20.),
            NOTE,
            &t.hint,
        );
        label(
            root,
            "↑ ↓  Navigate     ⇥  Group     esc  Close",
            rect(W - 298., FOOT + 16., 274., 20.),
            NOTE,
            &t.hint,
        )
        .setAlignment(NSTextAlignment::Right);
        let search = NSTextField::textFieldWithString(&NSString::from_str(""), root.mtm());
        search.setPlaceholderString(Some(&NSString::from_str("Search shortcuts, apps or keys")));
        search.setBezeled(false);
        search.setBordered(false);
        search.setDrawsBackground(false);
        search.setFocusRingType(NSFocusRingType::None);
        search.setUsesSingleLineMode(true);
        search.setFont(Some(&NSFont::systemFontOfSize(SEARCH_SIZE)));
        search.setFrame(rect(54., 18., W - 275., 30.));
        root.addSubview(&search);
        let empty = [
            label(
                root,
                "No matching shortcuts",
                rect(0., 225., W, 28.),
                SEARCH_SIZE,
                &t.text,
            ),
            label(
                root,
                "Try an app name, an action or a key.",
                rect(0., 257., W, 22.),
                BODY,
                &t.hint,
            ),
        ];
        for field in &empty {
            field.setAlignment(NSTextAlignment::Center)
        }
        let highlight = surface(root, rect(10., TOP, W - 20., STEP - 2.), &t.selected, 9.);
        surface(
            &highlight,
            NSRect::new(
                NSPoint::new(1., 10.),
                objc2_foundation::NSSize::new(3., 22.),
            ),
            &t.accent,
            1.5,
        );
        let slots = (0..ROWS)
            .map(|i| Slot::new(root, TOP + i as f64 * STEP, &t))
            .collect();
        Self {
            root: root.retain(),
            theme: t,
            search,
            highlight,
            slots,
            count,
            detail,
            empty,
            previous: None,
        }
    }

    pub fn update(&mut self, state: &Palette<'a>) {
        let visible = state.visible();
        let pos = state.selected - state.offset;
        let selected = visible.get(pos);
        let t = &self.theme;
        for field in &self.empty {
            field.setHidden(selected.is_some())
        }
        self.highlight.setHidden(selected.is_none());
        self.highlight
            .setFrameOrigin(rect(10., TOP + pos as f64 * STEP, W - 20., STEP - 2.).origin);
        self.count
            .setStringValue(&NSString::from_str(&if selected.is_some() {
                format!("{} of {}", state.selected + 1, state.len())
            } else {
                "0 results".into()
            }));
        let text = selected.map_or("", |i| i.detail.as_str());
        self.detail.setStringValue(&NSString::from_str(text));
        self.detail.setToolTip(Some(&NSString::from_str(text)));
        self.detail
            .setTextColor(Some(if selected.is_some_and(|i| i.conflict) {
                &t.warning
            } else {
                &t.hint
            }));
        if let Some(old) = self.previous.take() {
            self.slots[old].group.setTextColor(Some(&t.hint))
        }
        for (i, slot) in self.slots.iter_mut().enumerate() {
            let item = visible.get(i).copied();
            let start = item.is_some_and(|row| i == 0 || row.group != visible[i - 1].group);
            slot.bind(&self.root, t, TOP + i as f64 * STEP, item, start);
            if start && i <= pos {
                self.previous = Some(i)
            }
        }
        if let Some(index) = self.previous {
            self.slots[index].group.setTextColor(Some(&t.accent))
        }
    }
}
