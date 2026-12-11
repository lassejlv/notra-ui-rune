//! Extra icons for the display components: badges, alerts, toasts and the marketing button.

use rune::Icon;

// The trend arrows (`ARROW_UP_RIGHT`, `ARROW_DOWN_RIGHT`) live in `content.rs`.
line_icon!(CLOCK, "clock", r#"<circle cx="12" cy="12" r="10"/><path d="M12 6v6l4 2"/>"#);
line_icon!(
    /// Eight spokes, for work in progress. Turn it with a rotation loop.
    LOADER_SPOKES,
    "loader-spokes",
    r#"<path d="M12 2v4"/><path d="m16.2 7.8 2.9-2.9"/><path d="M18 12h4"/><path d="m16.2 16.2 2.9 2.9"/><path d="M12 18v4"/><path d="m4.9 19.1 2.9-2.9"/><path d="M2 12h4"/><path d="m4.9 4.9 2.9 2.9"/>"#
);
line_icon!(
    CIRCLE_ALERT,
    "circle-alert",
    r#"<circle cx="12" cy="12" r="10"/><path d="M12 8v4"/><path d="M12 16h.01"/>"#
);
line_icon!(
    OCTAGON_X,
    "octagon-x",
    r#"<path d="m15 9-6 6"/><path d="M2.586 16.726A2 2 0 0 1 2 15.312V8.688a2 2 0 0 1 .586-1.414l4.688-4.688A2 2 0 0 1 8.688 2h6.624a2 2 0 0 1 1.414.586l4.688 4.688A2 2 0 0 1 22 8.688v6.624a2 2 0 0 1-.586 1.414l-4.688 4.688a2 2 0 0 1-1.414.586H8.688a2 2 0 0 1-1.414-.586z"/><path d="m9 9 6 6"/>"#
);
line_icon!(
    ROCKET,
    "rocket",
    r#"<path d="M4.5 16.5c-1.5 1.26-2 5-2 5s3.74-.5 5-2c.71-.84.7-2.13-.09-2.91a2.18 2.18 0 0 0-2.91-.09z"/><path d="m12 15-3-3a22 22 0 0 1 2-3.95A12.88 12.88 0 0 1 22 2c0 2.72-.78 7.5-6 11a22.35 22.35 0 0 1-4 2z"/><path d="M9 12H4s.55-3.03 2-4c1.62-1.08 5 0 5 0"/><path d="M12 15v5s3.03-.55 4-2c1.08-1.62 0-5 0-5"/>"#
);

/// The full ring of the marketing button's spinner. Draw it faint under [`SPINNER_ARC`].
pub static SPINNER_RING: Icon = Icon {
    name: "notra-spinner-ring",
    view: 20.0,
    body: r#"<circle cx="10" cy="10" r="8" fill="none" stroke="currentColor" stroke-width="2.5"/>"#,
};

/// The quarter arc of the marketing button's spinner. Turn it with a rotation loop.
pub static SPINNER_ARC: Icon = Icon {
    name: "notra-spinner-arc",
    view: 20.0,
    body: r#"<path d="M10 2a8 8 0 0 1 8 8" fill="none" stroke="currentColor" stroke-linecap="round" stroke-width="2.5"/>"#,
};
