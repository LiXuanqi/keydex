use super::theme::*;
use crate::ui::{search::Item, state::Palette};
use objc2::{MainThreadOnly, rc::Retained};
use objc2_app_kit::*;
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

type Label = Retained<NSTextField>;

fn surface(parent: &NSView, frame: NSRect, color: &NSColor, radius: f64) -> Retained<NSView> {
    let view = NSView::initWithFrame(NSView::alloc(parent.mtm()), frame);
    view.setWantsLayer(true);
    if let Some(layer) = view.layer() {
        layer.setCornerRadius(radius);
        layer.setBackgroundColor(Some(&color.CGColor()));
    }
    parent.addSubview(&view);
    view
}

fn label(parent: &NSView, text: &str, frame: NSRect, size: f64, color: &NSColor) -> Label {
    let field = NSTextField::labelWithString(&NSString::from_str(text), parent.mtm());
    field.setFrame(frame);
    field.setTextColor(Some(color));
    field.setFont(Some(&NSFont::systemFontOfSize(size)));
    field.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
    field.setMaximumNumberOfLines(1);
    parent.addSubview(&field);
    field
}

fn weight(field: &NSTextField, size: f64, weight: f64) {
    field.setFont(Some(&NSFont::systemFontOfSize_weight(size, weight)));
}

fn symbol(view: &NSImageView, name: &str) {
    let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(
        &NSString::from_str(name),
        None,
    );
    view.setImage(image.as_deref());
}

fn icon(parent: &NSView, name: &str, frame: NSRect, color: &NSColor) -> Retained<NSImageView> {
    let view = NSImageView::initWithFrame(NSImageView::alloc(parent.mtm()), frame);
    symbol(&view, name);
    view.setSymbolConfiguration(Some(
        &NSImageSymbolConfiguration::configurationWithPointSize_weight(
            frame.size.height - 3.,
            MEDIUM,
        ),
    ));
    view.setContentTintColor(Some(color));
    parent.addSubview(&view);
    view
}

fn group_icon(group: &str) -> &'static str {
    match group {
        "Focus" => "scope",
        "Launch" => "arrow.up.forward.app",
        "Move" => "arrow.up.and.down.and.arrow.left.and.right",
        "Move & follow" => "arrow.right.square",
        "Resize" => "arrow.up.left.and.arrow.down.right",
        "Send" => "paperplane",
        "Switch" => "arrow.left.arrow.right",
        "Windows" => "macwindow",
        _ => "app",
    }
}

struct Cap {
    base: Retained<NSView>,
    text: Label,
}

impl Cap {
    fn new(parent: &NSView, t: &Theme) -> Self {
        let base = surface(parent, NSRect::ZERO, &t.keycap, 6.);
        let text = label(parent, "", NSRect::ZERO, SMALL, &t.text);
        weight(&text, SMALL, MEDIUM);
        text.setAlignment(NSTextAlignment::Center);
        Self { base, text }
    }
    fn style(&self, t: &Theme, active: bool) {
        let (fill, edge, text) = if active {
            (&t.active_key, &t.active_edge, &t.accent)
        } else {
            (&t.keycap, &t.edge, &t.text)
        };
        if let Some(layer) = self.base.layer() {
            layer.setBackgroundColor(Some(&fill.CGColor()));
            layer.setBorderWidth(1.);
            layer.setBorderColor(Some(&edge.CGColor()));
        }
        self.text.setTextColor(Some(text));
    }
    fn place(&self, value: Option<&String>, right: &mut f64, top: f64) {
        self.base.setHidden(value.is_none());
        self.text.setHidden(value.is_none());
        if let Some(value) = value {
            self.text.setStringValue(&NSString::from_str(value));
            self.text.sizeToFit();
            let w = (self.text.frame().size.width.ceil() + 16.).clamp(29., 98.);
            *right -= w;
            self.base.setFrame(rect(*right, top + 9., w, 26.));
            self.text
                .setFrame(rect(*right + 1., top + 13., w - 2., 19.));
            *right -= 5.;
        }
    }
}

struct Slot<'a> {
    group: Label,
    glyph: Retained<NSImageView>,
    line: Retained<NSView>,
    action: Label,
    alert: Retained<NSImageView>,
    caps: Vec<Cap>,
    item: Option<&'a Item>,
    selected: bool,
}

impl<'a> Slot<'a> {
    fn new(root: &NSView, top: f64, t: &Theme) -> Self {
        let group = label(
            root,
            "",
            rect(MARGIN + 24., top + 14., ACTION - MARGIN - 30., 19.),
            SMALL,
            &t.hint,
        );
        weight(&group, SMALL, MEDIUM);
        Self {
            group,
            glyph: icon(root, "app", rect(MARGIN, top + 13., 18., 18.), &t.hint),
            line: surface(
                root,
                rect(MARGIN, top - 0.5, W - 2. * MARGIN, 0.5),
                &t.line,
                0.,
            ),
            action: label(root, "", NSRect::ZERO, BODY, &t.text),
            alert: icon(
                root,
                "exclamationmark.triangle.fill",
                rect(ACTION, top + 13., 18., 18.),
                &t.warning,
            ),
            caps: Vec::new(),
            item: None,
            selected: false,
        }
    }

    fn bind(&mut self, root: &NSView, t: &Theme, top: f64, item: Option<&'a Item>) {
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
            let key = Cap::new(root, t);
            key.style(t, self.selected);
            self.caps.push(key)
        }
        let mut keys = caps.iter().rev();
        for cap in &self.caps {
            cap.place(keys.next(), &mut right, top)
        }
        if let Some(item) = item {
            self.group.setStringValue(&NSString::from_str(&item.group));
            symbol(&self.glyph, group_icon(&item.group));
            let x = ACTION + if item.conflict { 23. } else { 0. };
            self.action
                .setFrame(rect(x, top + 12., (right - x - 8.).max(10.), 22.));
            let title = NSString::from_str(&item.title);
            self.action.setStringValue(&title);
            self.action.setToolTip(Some(&title));
        }
    }

    fn select(&mut self, t: &Theme, selected: bool) {
        if self.selected == selected {
            return;
        }
        self.selected = selected;
        weight(&self.action, BODY, if selected { MEDIUM } else { 0. });
        for cap in &self.caps {
            cap.style(t, selected)
        }
    }
}

fn header(root: &NSView, t: &Theme) -> (Label, Label) {
    icon(root, "magnifyingglass", rect(22., 22., 22., 22.), &t.hint);
    let search = NSTextField::textFieldWithString(&NSString::from_str(""), root.mtm());
    search.setPlaceholderString(Some(&NSString::from_str("Search apps, actions, or keys")));
    search.setBezeled(false);
    search.setBordered(false);
    search.setDrawsBackground(false);
    search.setFocusRingType(NSFocusRingType::None);
    search.setUsesSingleLineMode(true);
    search.setFont(Some(&NSFont::systemFontOfSize(19.)));
    search.setFrame(rect(54., 20., W - 286., 28.));
    root.addSubview(&search);
    let count = label(root, "", rect(W - 238., 25., 106., 19.), SMALL, &t.hint);
    count.setAlignment(NSTextAlignment::Right);
    surface(root, rect(W - 116., 23., 1., 20.), &t.line, 0.);
    icon(root, "keyboard", rect(W - 103., 22., 25., 22.), &t.accent);
    weight(
        &label(root, "Keydex", rect(W - 75., 24., 65., 21.), 14., &t.text),
        14.,
        SEMIBOLD,
    );
    surface(root, rect(0., 65., W, 1.), &t.line, 0.);
    (search, count)
}

fn footer(root: &NSView, t: &Theme) -> Label {
    let bar = surface(root, rect(0., H - FOOTER, W, FOOTER), &t.footer, 0.);
    let at = |x, y, w, h| NSRect::new(NSPoint::new(x, y), NSSize::new(w, h));
    surface(&bar, at(0., FOOTER - 1., W, 1.), &t.line, 0.);
    let detail = label(&bar, "", at(MARGIN, 14., W - 335., 18.), NOTE, &t.hint);
    let mut right = W - MARGIN;
    for (key, action) in [("esc", "Close"), ("tab", "Group"), ("↑ ↓", "Navigate")] {
        let hint = label(&bar, action, NSRect::ZERO, NOTE, &t.hint);
        hint.sizeToFit();
        let width = hint.frame().size.width.ceil();
        right -= width;
        hint.setFrame(at(right, 14., width, 18.));
        right -= 38.;
        let keybox = surface(&bar, at(right, 12., 32., 22.), &t.background, 5.);
        if let Some(layer) = keybox.layer() {
            layer.setBorderColor(Some(&t.edge.CGColor()));
            layer.setBorderWidth(1.);
        }
        let text = label(&bar, key, at(right, 14., 32., 18.), NOTE, &t.text);
        text.setAlignment(NSTextAlignment::Center);
        right -= 15.;
    }
    detail
}

pub struct View<'a> {
    body: Retained<NSView>,
    pub search: Label,
    theme: Theme,
    slots: Vec<Slot<'a>>,
    highlight: Retained<NSView>,
    count: Label,
    detail: Label,
    empty: Retained<NSView>,
    headers: Vec<Label>,
    height: f64,
}

impl<'a> View<'a> {
    pub fn new(root: &NSView) -> Self {
        let t = Theme::system(root);
        let body = surface(root, rect(0., 0., W, H), &t.background, 0.);
        let (search, count) = header(&body, &t);
        let mut headers = Vec::new();
        for (x, name) in [
            (MARGIN, "Group"),
            (ACTION, "Action"),
            (W - 128., "Shortcut"),
        ] {
            let field = label(&body, name, rect(x, 78., 104., 17.), NOTE, &t.hint);
            weight(&field, NOTE, MEDIUM);
            if name == "Shortcut" {
                field.setAlignment(NSTextAlignment::Right)
            }
            headers.push(field);
        }
        let empty = surface(&body, rect(0., 0., W, H), &NSColor::clearColor(), 0.);
        icon(
            &empty,
            "magnifyingglass",
            rect(W / 2. - 16., 100., 32., 32.),
            &t.hint,
        );
        let title = label(
            &empty,
            "No matching shortcuts",
            rect(0., 142., W, 23.),
            16.,
            &t.text,
        );
        title.setAlignment(NSTextAlignment::Center);
        weight(&title, 16., SEMIBOLD);
        label(
            &empty,
            "Try a shorter action name or a key combination.",
            rect(0., 169., W, 21.),
            SMALL,
            &t.hint,
        )
        .setAlignment(NSTextAlignment::Center);
        let highlight = surface(&body, rect(10., TOP, W - 20., STEP - 2.), &t.selected, 9.);
        let slots = (0..ROWS)
            .map(|i| Slot::new(&body, TOP + i as f64 * STEP, &t))
            .collect();
        let detail = footer(root, &t);
        Self {
            body,
            theme: t,
            search,
            highlight,
            slots,
            count,
            detail,
            empty,
            headers,
            height: H,
        }
    }

    pub fn update(&mut self, state: &Palette<'a>) {
        let visible = state.visible();
        let pos = state.selected - state.offset;
        let selected = visible.get(pos);
        let t = &self.theme;
        let height = height(visible.len());
        if height != self.height {
            // Keep the search field stationary while the bottom edge moves.
            if let Some(window) = self.body.window() {
                let mut frame = window.frame();
                frame.origin.y += self.height - height;
                frame.size.height += height - self.height;
                window.setFrame_display(frame, false);
                self.body.setFrameOrigin(NSPoint::new(0., height - H));
                self.height = height;
            }
        }
        self.empty.setHidden(selected.is_some());
        for header in &self.headers {
            header.setHidden(selected.is_none())
        }
        self.highlight.setHidden(selected.is_none());
        self.highlight
            .setFrameOrigin(rect(10., TOP + pos as f64 * STEP, W - 20., STEP - 2.).origin);
        let count = match state.len() {
            0 => "0 results".into(),
            1 => "1 result".into(),
            n => format!("{} of {n}", state.selected + 1),
        };
        self.count.setStringValue(&NSString::from_str(&count));
        let text = selected.map_or("Clear your search to see all shortcuts", |i| {
            i.detail.as_str()
        });
        self.detail.setStringValue(&NSString::from_str(text));
        self.detail.setToolTip(Some(&NSString::from_str(text)));
        self.detail
            .setTextColor(Some(if selected.is_some_and(|i| i.conflict) {
                &t.warning
            } else {
                &t.hint
            }));
        for (i, slot) in self.slots.iter_mut().enumerate() {
            let item = visible.get(i).copied();
            let start = item.is_some_and(|row| i == 0 || row.group != visible[i - 1].group);
            slot.bind(&self.body, t, TOP + i as f64 * STEP, item);
            slot.select(t, i == pos && item.is_some());
            slot.group.setHidden(!start);
            slot.glyph.setHidden(!start);
            slot.line
                .setHidden(!start || i == 0 || i == pos || i == pos + 1);
            if let Some(row) = item.filter(|_| start) {
                let color = if selected.is_some_and(|active| row.group == active.group) {
                    &t.accent
                } else {
                    &t.hint
                };
                slot.group.setTextColor(Some(color));
                slot.glyph.setContentTintColor(Some(color));
            }
        }
    }
}
