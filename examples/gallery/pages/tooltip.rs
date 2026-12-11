//! Gallery page: Tooltip.

use notra_ui::{
    Button, ButtonSize, ButtonVariant, Theme, Tooltip, TooltipGroup, TooltipGroupItem, TooltipSide, black, icons,
    shadow,
};
use rune::{El, Icon, row};

use crate::frame::{caption, page, section, specimen};
use crate::{Scene, State};

macro_rules! glyph {
    ($NAME:ident, $name:literal, $body:literal) => {
        static $NAME: Icon = Icon {
            name: concat!("gallery-", $name),
            view: 24.0,
            body: concat!(
                r#"<g fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">"#,
                $body,
                "</g>"
            ),
        };
    };
}

glyph!(BOLD, "bold", r#"<path d="M6 12h9a4 4 0 0 1 0 8H7a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h7a4 4 0 0 1 0 8"/>"#);
glyph!(ITALIC, "italic", r#"<path d="M19 4h-9"/><path d="M14 20H5"/><path d="M15 4 9 20"/>"#);
glyph!(UNDERLINE, "underline", r#"<path d="M6 4v6a6 6 0 0 0 12 0V4"/><path d="M4 20h16"/>"#);
glyph!(
    STRIKE,
    "strikethrough",
    r#"<path d="M16 4H9a3 3 0 0 0-2.83 4"/><path d="M14 12a4 4 0 0 1 0 8H6"/><path d="M4 12h16"/>"#
);
glyph!(
    LINK,
    "link",
    r#"<path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/>"#
);
glyph!(
    LIST,
    "list",
    r#"<path d="M3 5h.01"/><path d="M3 12h.01"/><path d="M3 19h.01"/><path d="M8 5h13"/><path d="M8 12h13"/><path d="M8 19h13"/>"#
);
glyph!(CODE, "code", r#"<path d="m16 18 6-6-6-6"/><path d="m8 6-6 6 6 6"/>"#);

#[derive(Default)]
pub struct Demo {
    /// The toolbar button whose tooltip shows.
    pub tip: Option<String>,
    /// Hold every tooltip of the Sides demo open, for renders.
    pub show_sides: bool,
}

pub const SCENES: &[Scene] = &[("tooltip_open", |s| {
    s.page = "tooltip";
    s.tooltip.tip = Some("bold".to_owned());
    s.tooltip.show_sides = true;
})];

const TOOLS: [(&str, &str, &str, &Icon); 7] = [
    ("bold", "Bold", "⌘B", &BOLD),
    ("italic", "Italic", "⌘I", &ITALIC),
    ("underline", "Underline", "⌘U", &UNDERLINE),
    ("strike", "Strikethrough", "⇧⌘X", &STRIKE),
    ("link", "Insert link", "⌘K", &LINK),
    ("list", "Bulleted list", "⇧⌘8", &LIST),
    ("code", "Inline code", "⌘E", &CODE),
];

pub fn view(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let d = &s.tooltip;

    let mut group = TooltipGroup::new("format")
        .active(d.tip.as_deref())
        .on_active(|s: &mut State, id: Option<&str>| s.tooltip.tip = id.map(str::to_owned));
    for (id, label, keys, glyph) in TOOLS {
        let button = Button::icon_only(glyph, label).variant(ButtonVariant::Ghost).size(ButtonSize::Sm).build(t);
        group = group.item(TooltipGroupItem::new(id, label, button).kbd(keys).describe_trigger(false));
    }
    let toolbar = row()
        .key("toolbar")
        .role("toolbar")
        .label("Formatting")
        .padding(5.0)
        .gap(2.0)
        .radius(12.0)
        .fill(t.c.background)
        .border(1.0, t.c.border)
        .box_shadow(shadow(1.0, 2.0, 0.0, black(0.05)))
        .children(group.build(t, layer));

    let mut sides = row().gap(if d.show_sides { 48.0 } else { 12.0 }).center();
    let mut order = [
        ("top", "Top", TooltipSide::Top),
        ("right", "Right", TooltipSide::Right),
        ("bottom", "Bottom", TooltipSide::Bottom),
        ("left", "Left", TooltipSide::Left),
    ];
    if d.show_sides {
        // Held open for a render, the four tooltips need room: left and right go on the outside.
        order.swap(0, 3);
        order.swap(1, 3);
    }
    for (key, label, side) in order {
        let mut tip = Tooltip::new(format!("side-{key}"), format!("Opens on the {key}"))
            .side(side)
            .trigger(Button::new(label).variant(ButtonVariant::Outline).build(t));
        if d.show_sides {
            tip = tip.open(true);
        }
        sides = sides.child(tip.build(t, layer));
    }

    let single = Tooltip::new("copy-tip", "Copy link")
        .kbd("⌘C")
        .side(TooltipSide::Bottom)
        .trigger(Button::icon_only(&icons::COPY, "Copy link").variant(ButtonVariant::Outline).build(t))
        .describe_trigger(false)
        .build(t, layer);

    page(t, "Tooltip", "A hint on the inverted Depth surface that glides between neighbouring triggers.")
        .child(section(t, "Toolbar").child(specimen(t, toolbar).min_h(150.0)).child(caption(
            t,
            "Hover one button, then slide along: the tooltip moves over and resizes to the next label.",
        )))
        .child(section(t, "Sides").child(specimen(t, sides).min_h(180.0)))
        .child(
            section(t, "On its own").child(specimen(t, single).min_h(150.0)).child(caption(
                t,
                "A single tooltip needs no state: it follows the pointer and keyboard focus by itself.",
            )),
        )
}
