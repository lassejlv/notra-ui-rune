//! Card: the dualtone cards from the Notra dashboard. A title card for settings and integrations,
//! and a module card for charts and lists.

use rune::{El, Icon, LoopSpec, col, icon, row, text};
use rune_headless as headless;

use super::shimmer::Shimmer;
use crate::icons;
use crate::theme::{Theme, css, ease, medium, tabular};

/// The grey frame of a dualtone surface: fill, border and a 16-point radius. The caller adds
/// its paddings and children.
pub(crate) fn card_shell(t: &Theme, e: El) -> El {
    e.radius(16.0).fill(t.c.shell).border(1.0, t.c.shell_border)
}

/// The raised content card inside a shell: fill, border, a 13-point radius and the card shadow
/// (a short drop on light, an inner top light on dark).
pub(crate) fn card_panel(t: &Theme, e: El) -> El {
    t.panel(e.radius(13.0))
}

/// A card with its heading on the grey shell and its content on the raised card: one setting,
/// one integration.
/// A dualtone card container with heading, body and optional footer.
///
/// ```
/// use notra_ui::{Card, Theme};
/// use rune::text;
///
/// let t = Theme::notra(false);
/// let _el = Card::new("Summary").child(text("All systems operational.")).build(&t);
/// ```
#[must_use]
pub struct Card {
    heading: String,
    icon: Option<&'static Icon>,
    action: Option<El>,
    body: Vec<El>,
    footer: Option<El>,
    disabled: bool,
}

impl Card {
    /// A card titled `heading`.
    pub fn new(heading: impl Into<String>) -> Card {
        Card { heading: heading.into(), icon: None, action: None, body: Vec::new(), footer: None, disabled: false }
    }

    /// An icon before the heading.
    pub fn icon(mut self, glyph: &'static Icon) -> Self {
        self.icon = Some(glyph);
        self
    }

    /// Content at the end of the header row: a badge, a button.
    pub fn action(mut self, e: El) -> Self {
        self.action = Some(e);
        self
    }

    /// Adds `e` to the raised card's content.
    pub fn child(mut self, e: El) -> Self {
        self.body.push(e);
        self
    }

    /// A footer row under a hairline, inside the raised card. Its children sit at both ends.
    pub fn footer(mut self, e: El) -> Self {
        self.footer = Some(e);
        self
    }

    /// Dim the card: its content can't be used right now.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.c;
        let mut lead = row().grow(1.0).min_w(0.0).gap(8.0).center_y();
        if let Some(glyph) = self.icon {
            lead = lead.child(
                row().size(32.0, 32.0).center().child(icon(glyph, 20.0).color(c.muted_foreground).a11y_hidden()),
            );
        }
        lead = lead.child(
            text(self.heading.clone())
                .key("heading")
                .role("heading")
                .level(3)
                .font(medium(t.ty.lg))
                .color(c.foreground)
                .truncate()
                .grow(1.0),
        );
        let mut header = row().key("header").w_full().min_h(40.0).px(17.0).gap(16.0).center_y().child(lead);
        if let Some(action) = self.action {
            header = header.child(row().key("action").gap(8.0).center_y().child(action));
        }

        let mut panel = card_panel(t, col().key("panel").w_full().clip_rounded(13.0));
        panel = panel.child(col().key("content").w_full().px(17.0).py(13.0).children(self.body));
        if let Some(footer) = self.footer {
            panel = panel.child(
                row()
                    .key("footer")
                    .w_full()
                    .px(17.0)
                    .pt(13.0)
                    .pb(13.0)
                    .gap(16.0)
                    .center_y()
                    .justify_between()
                    .border_sides([1.0, 0.0, 0.0, 0.0], c.border.alpha(0.8))
                    .child(footer),
            );
        }
        let e = card_shell(t, col().w_full().px(3.0).pt(1.0).pb(3.0)).label(self.heading).role("group");
        let e = e.child(header).child(panel);
        if self.disabled { e.opacity(0.5).disabled(true) } else { e }
    }
}

/// How a [`CardModule`] is framed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardModuleVariant {
    /// The dualtone frame with a compact header: lists, tables, small charts.
    #[default]
    Table,
    /// The dualtone frame with a taller header that has room for a description.
    Panel,
    /// One plain card, without the shell.
    Flat,
}

/// A card for one metric: a short title with an optional hint, a readout and an action on the
/// shell, and a chart or a list on the raised card.
#[must_use]
pub struct CardModule {
    eyebrow: String,
    description: Option<String>,
    hint: Option<String>,
    readout: Option<String>,
    action: Option<El>,
    body: Vec<El>,
    variant: CardModuleVariant,
    min_h: Option<f32>,
}

impl CardModule {
    /// A module titled `eyebrow`.
    pub fn new(eyebrow: impl Into<String>) -> CardModule {
        CardModule {
            eyebrow: eyebrow.into(),
            description: None,
            hint: None,
            readout: None,
            action: None,
            body: Vec::new(),
            variant: CardModuleVariant::Table,
            min_h: None,
        }
    }

    pub fn variant(mut self, variant: CardModuleVariant) -> Self {
        self.variant = variant;
        self
    }

    /// A line under the title. Shown by the panel variant.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// An info mark beside the title that explains the metric in a tooltip.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Muted text at the end of the header: a period, a count.
    pub fn readout(mut self, readout: impl Into<String>) -> Self {
        self.readout = Some(readout.into());
        self
    }

    /// A control at the end of the header.
    pub fn action(mut self, e: El) -> Self {
        self.action = Some(e);
        self
    }

    /// Adds `e` to the card's content.
    pub fn child(mut self, e: El) -> Self {
        self.body.push(e);
        self
    }

    /// The least height of the content card, so modules in a row line up.
    pub fn min_height(mut self, h: f32) -> Self {
        self.min_h = Some(h);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.c;
        let compact = self.variant != CardModuleVariant::Panel;
        let mut title = row().gap(6.0).center_y().child(
            text(self.eyebrow.clone())
                .key("title")
                .role("heading")
                .level(3)
                .font(medium(if compact { t.ty.sm } else { t.ty.base }))
                .color(c.foreground),
        );
        if let Some(hint) = self.hint {
            let mark = row()
                .key("hint")
                .size(14.0, 14.0)
                .radius(3.0)
                .child(icon(&icons::INFO, 14.0).color(c.muted_foreground).group_color(c.foreground).a11y_hidden())
                .hover_group()
                .hover_motion(css(150.0, ease::IN_OUT), css(150.0, ease::IN_OUT))
                .help(hint.clone())
                .cursor(rune::Cursor::Help);
            title = title.child(headless::Button::new(t.focus_ring(mark)).label("More info").description(hint).build());
        }
        let mut lead = col().grow(1.0).min_w(0.0).gap(4.0).child(title);
        if let Some(d) = self.description.filter(|_| !compact) {
            lead = lead.child(text(d).key("description").font(t.ty.sm).color(c.muted_foreground).wrap());
        }
        let mut header = row().key("header").w_full().gap(8.0);
        header = if compact { header.center_y() } else { header.items_start() };
        header = header.child(lead);
        if self.readout.is_some() || self.action.is_some() {
            let mut end = row().key("end").gap(8.0).center_y();
            if let Some(r) = self.readout {
                end = end.child(text(r).key("readout").font(tabular(t.ty.xs)).color(c.muted_foreground));
            }
            if let Some(a) = self.action {
                end = end.child(a);
            }
            header = header.child(end);
        }

        let mut content = col().key("content").w_full().grow(1.0).children(self.body);
        if let Some(h) = self.min_h {
            content = content.min_h(h);
        }
        let e = match self.variant {
            CardModuleVariant::Flat => t
                .lifted(col().w_full().radius(12.0).fill(c.card).border(1.0, t.ink(0.1)).py(17.0).gap(16.0))
                .child(header.px(17.0))
                .child(content.px(17.0)),
            CardModuleVariant::Table => card_shell(t, col().w_full().padding(3.0))
                .child(header.h(36.0).px(17.0))
                .child(card_panel(t, content.padding(17.0))),
            CardModuleVariant::Panel => card_shell(t, col().w_full().padding(3.0))
                .child(header.px(17.0).pt(16.0).pb(16.0))
                .child(card_panel(t, content.padding(25.0))),
        };
        e.label(self.eyebrow).role("group")
    }
}

/// The body of a [`CardModule`] that has nothing to show yet: a muted message in the middle,
/// with a spinner while `busy`.
pub fn card_empty(t: &Theme, message: impl Into<String>, busy: bool) -> El {
    let c = &t.c;
    let mut line = row().gap(8.0).center();
    if busy {
        line = line
            .child(icon(&icons::LOADER, 16.0).color(c.muted_foreground).looping(LoopSpec::rotation(1.0)).a11y_hidden());
    }
    // While busy the message shimmers, as Notra's does; at rest it is plain text.
    let message = message.into();
    line = line.child(if busy {
        Shimmer::new(message).font(t.ty.sm).build(t)
    } else {
        text(message).font(t.ty.sm).color(c.muted_foreground)
    });
    col().key("empty").w_full().grow(1.0).min_h(160.0).center().busy(busy).child(line)
}

/// One row of a list inside a card: a name at the start, a value at the end and a hairline
/// under it unless it is the `last`.
pub fn card_row(t: &Theme, name: impl Into<String>, value: impl Into<String>, last: bool) -> El {
    let c = &t.c;
    let e = row()
        .w_full()
        .h(37.0)
        .center_y()
        .justify_between()
        .gap(12.0)
        .child(text(name.into()).font(medium(t.ty.sm)).color(c.foreground).truncate())
        .child(text(value.into()).font(tabular(t.ty.sm)).color(c.muted_foreground));
    if last { e } else { e.border_sides([0.0, 0.0, 1.0, 0.0], c.border) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    fn view(_: &(), _: &mut Cx<()>) -> El {
        let t = Theme::notra(false);
        col()
            .w_full()
            .padding(20.0)
            .gap(12.0)
            .child(Card::new("Language").child(text("Body")).footer(text("Footer")).build(&t))
            .child(
                CardModule::new("Mention rate")
                    .hint("How often an answer names you.")
                    .readout("Last 7 days")
                    .child(card_row(&t, "ChatGPT", "64%", true))
                    .build(&t),
            )
            .child(CardModule::new("Conversations").child(card_empty(&t, "Collecting answers", true)).build(&t))
    }

    #[test]
    fn cards_name_their_headings_hints_and_rows() {
        let mut rt = Runtime::new((), view, (480.0, 520.0), Env::new(false, 2.0));
        rt.frame(0.0);
        let tree = rt.accessibility_json().to_string();
        for needle in ["Language", "Mention rate", "More info", "How often an answer names you.", "ChatGPT", "64%"] {
            assert!(tree.contains(needle), "{needle} is in the accessibility tree");
        }
        assert!(rt.find("hint").is_some(), "the hint mark is drawn");
        assert!(rt.find("empty").is_some());
    }
}
