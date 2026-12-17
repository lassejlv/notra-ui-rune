//! Badge: Notra's status and trend badges, a small tinted label for a state or a change.

use rune::{Color, El, Icon, LoopSpec, Tx, el, icon, row, text};
use rune_headless::{self as headless, Acts};

use crate::icons;
use crate::theme::{Theme, css, ease, medium};

/// What a badge says about the thing it labels. The status tones tint the background and
/// darken (or, on dark, lighten) the text so it reads on that tint.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    /// The primary colour as a fill.
    Default,
    /// A neutral state: superseded, skipped, cancelled.
    #[default]
    Secondary,
    /// Secondary with muted text, such as a "New" marker beside a nav item.
    Muted,
    /// A failure.
    Destructive,
    /// A successful outcome.
    Success,
    /// Work in progress.
    Warning,
    /// Merged or shipped.
    Merged,
    /// Queued work.
    Info,
    /// A hairline border and no fill.
    Outline,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeSize {
    /// 16 points tall, 10-point text.
    Sm,
    /// 20 points tall, 12-point text.
    #[default]
    Default,
    /// 24 points tall, 14-point text. Status badges use this.
    Md,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeShape {
    #[default]
    Pill,
    /// 6-point corners. Status and trend badges use this.
    Rounded,
}

/// Whether a change is good news, not which way the number went: a better ranking can be `Up`
/// even when its delta is negative.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgeTrend {
    Up,
    Down,
    Flat,
}

/// The text colour of a status badge on its tint: `tone` at a lightness that reads on a 10 to
/// 20% wash of itself, darker on light and lighter on dark, as Notra's `--badge-*` tokens are.
pub(crate) fn badge_ink(t: &Theme, tone: Color) -> Color {
    let [_, a, b, alpha] = tone.to_oklab();
    let (lightness, cap) = if t.dark { (0.76, 0.16) } else { (0.46, 0.2) };
    let chroma = (a * a + b * b).sqrt();
    let k = if chroma > cap { cap / chroma } else { 1.0 };
    Color::from_oklab_mapped([lightness, a * k, b * k, alpha])
}

/// The background of a status badge: a wash of `tone`.
pub(crate) fn badge_tint(t: &Theme, tone: Color) -> Color {
    tone.alpha(if t.dark { 0.2 } else { 0.1 })
}

/// The neutral badge fill: the secondary colour on light, a tenth of the text colour on dark.
pub(crate) fn badge_neutral(t: &Theme) -> Color {
    if t.dark { t.c.foreground.alpha(0.1) } else { t.c.secondary }
}

/// A compact status pill or tag.
///
/// ```
/// use notra_ui::{Badge, BadgeVariant, Theme};
///
/// let t = Theme::notra(false);
/// let _el = Badge::status("Active").variant(BadgeVariant::Success).build(&t);
/// ```
#[must_use]
pub struct Badge {
    label: String,
    variant: BadgeVariant,
    size: BadgeSize,
    shape: BadgeShape,
    glyph: Option<&'static Icon>,
    square: bool,
    spin: bool,
    plain: bool,
    normal_weight: bool,
    muted_text: bool,
    remove: Option<(String, Acts)>,
    remove_disabled: bool,
}

impl Badge {
    /// A badge in the default size and pill shape.
    pub fn new(label: impl Into<String>) -> Badge {
        Badge {
            label: label.into(),
            variant: BadgeVariant::default(),
            size: BadgeSize::default(),
            shape: BadgeShape::default(),
            glyph: None,
            square: false,
            spin: false,
            plain: false,
            normal_weight: false,
            muted_text: false,
            remove: None,
            remove_disabled: false,
        }
    }

    /// A status badge: medium, with rounded corners. Give it a variant for the state and
    /// optionally an icon; keep durations outside the badge.
    pub fn status(label: impl Into<String>) -> Badge {
        Badge::new(label).size(BadgeSize::Md).shape(BadgeShape::Rounded)
    }

    /// A trend badge: rounded, tinted by `trend`, with an arrow (or a dash for `Flat`) before
    /// the value. The caller formats the value.
    pub fn trend(trend: BadgeTrend, label: impl Into<String>) -> Badge {
        let (variant, glyph): (BadgeVariant, &'static Icon) = match trend {
            BadgeTrend::Up => (BadgeVariant::Success, &icons::ARROW_UP_RIGHT),
            BadgeTrend::Down => (BadgeVariant::Destructive, &icons::ARROW_DOWN_RIGHT),
            BadgeTrend::Flat => (BadgeVariant::Secondary, &icons::MINUS),
        };
        let mut b = Badge::new(label).variant(variant).shape(BadgeShape::Rounded).icon(glyph);
        b.muted_text = trend == BadgeTrend::Flat;
        b
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: BadgeSize) -> Self {
        self.size = size;
        self
    }

    pub fn shape(mut self, shape: BadgeShape) -> Self {
        self.shape = shape;
        self
    }

    /// An icon before the label, in the text colour.
    pub fn icon(mut self, glyph: &'static Icon) -> Self {
        self.glyph = Some(glyph);
        self.square = false;
        self
    }

    /// An icon before the label, knocked out of a small filled square: a result mark such as a
    /// tick for success or a cross for failure.
    pub fn square_icon(mut self, glyph: &'static Icon) -> Self {
        self.glyph = Some(glyph);
        self.square = true;
        self
    }

    /// No icon, for a trend badge that only names a state ("New").
    pub fn no_icon(mut self) -> Self {
        self.glyph = None;
        self
    }

    /// Turns the icon, for a state that is still running.
    pub fn spin(mut self, spin: bool) -> Self {
        self.spin = spin;
        self
    }

    /// No background and no padding: an inline readout in the tone's colour.
    pub fn plain(mut self) -> Self {
        self.plain = true;
        self
    }

    /// Regular weight, for a descriptive label that shouldn't compete with the text beside it.
    pub fn normal_weight(mut self) -> Self {
        self.normal_weight = true;
        self
    }

    /// Adds a remove button at the trailing edge, for a chip the user can take out of a list.
    /// `label` names the button for assistive technology, such as "Remove example.com".
    pub fn on_remove<S: 'static>(mut self, label: impl Into<String>, f: impl Fn(&mut S) + 'static) -> Self {
        let mut acts = Acts::default();
        acts.press(f);
        self.remove = Some((label.into(), acts));
        self
    }

    /// [`Self::on_remove`] with the change's [`Tx`].
    pub fn on_remove_tx<S: 'static>(mut self, label: impl Into<String>, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let mut acts = Acts::default();
        acts.press_tx(f);
        self.remove = Some((label.into(), acts));
        self
    }

    /// Dims the remove button and drops its handler.
    pub fn remove_disabled(mut self, disabled: bool) -> Self {
        self.remove_disabled = disabled;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.c;
        let (fill, mut ink, border) = match self.variant {
            BadgeVariant::Default => (c.primary, c.primary_foreground, Color::TRANSPARENT),
            BadgeVariant::Secondary => (badge_neutral(t), c.secondary_foreground, Color::TRANSPARENT),
            BadgeVariant::Muted => (badge_neutral(t), c.muted_foreground, Color::TRANSPARENT),
            BadgeVariant::Destructive => {
                (badge_tint(t, c.destructive), badge_ink(t, c.destructive), Color::TRANSPARENT)
            }
            BadgeVariant::Success => (badge_tint(t, c.success), badge_ink(t, c.success), Color::TRANSPARENT),
            BadgeVariant::Warning => (badge_tint(t, c.warning), badge_ink(t, c.warning), Color::TRANSPARENT),
            BadgeVariant::Merged => (badge_tint(t, c.merged), badge_ink(t, c.merged), Color::TRANSPARENT),
            BadgeVariant::Info => (badge_tint(t, c.info), badge_ink(t, c.info), Color::TRANSPARENT),
            BadgeVariant::Outline => (Color::TRANSPARENT, c.foreground, c.border),
        };
        if self.plain {
            // An inline readout has no fill to sit on, so it takes a colour that reads on the page.
            ink = match self.variant {
                BadgeVariant::Default => c.primary,
                BadgeVariant::Secondary | BadgeVariant::Muted if self.muted_text => c.muted_foreground,
                BadgeVariant::Muted => c.muted_foreground,
                _ => ink,
            };
        }

        let (height, gap, pad, font, glyph) = match self.size {
            BadgeSize::Sm => (16.0, 2.0, 7.0, t.ty.xs3.lh(15.0), 10.0),
            BadgeSize::Default => (20.0, 4.0, 9.0, t.ty.xs, 12.0),
            BadgeSize::Md => (24.0, 6.0, 9.0, t.ty.sm, 14.0),
        };
        let font = if self.normal_weight { font } else { medium(font) };

        let mut e = row().center().gap(gap);
        if self.plain {
            e = e.h(font.line_height);
        } else {
            e = e.h(height).px(pad).fill(fill).motion(t.motion.fast);
            e = match self.shape {
                BadgeShape::Pill => e.radius(height / 2.0),
                BadgeShape::Rounded => e.radius(6.0),
            };
            if border.a > 0.0 {
                e = e.border(1.0, border);
            }
        }

        if let Some(g) = self.glyph {
            if self.square {
                // The mark is cut out of a filled chip: the chip takes the text colour and the
                // glyph the colour of the page behind the badge.
                e = e.child(
                    el().key("icon")
                        .size(glyph, glyph)
                        .center()
                        .radius(2.0)
                        .fill(ink)
                        .child(icon(g, glyph - 2.0).color(c.background))
                        .a11y_hidden(),
                );
            } else {
                let mut i = icon(g, glyph).key("icon").color(ink).a11y_hidden();
                if self.spin {
                    i = i.looping(LoopSpec::rotation(1.0));
                }
                e = e.child(i);
            }
        }
        e = e.child(text(self.label).key("label").font(font).color(ink));

        if let Some((label, acts)) = self.remove {
            let side = (height - 8.0).max(12.0);
            let mut b = row()
                .key("remove")
                .size(side, side)
                .center()
                .radius(side / 2.0)
                .mr(-(pad - 4.0))
                .child(icon(&icons::X, side - 6.0).color(ink));
            if self.remove_disabled {
                b = b.opacity(0.5);
            } else {
                // Notra's badges change colour over 150 ms on its ease-out curve.
                b = b.hover_fill(ink.alpha(0.14)).hover_motion(css(150.0, ease::OUT), css(150.0, ease::OUT));
            }
            let b = t.focus_ring(b);
            e = e.child(headless::Button::new(b).label(label).disabled(self.remove_disabled).with_acts(acts).build());
        }
        e
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime, col};

    #[derive(Default)]
    struct App {
        domains: Vec<&'static str>,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        let mut list = col().padding(20.0).gap(8.0);
        for &d in &s.domains {
            list = list.child(
                Badge::new(d)
                    .on_remove(format!("Remove {d}"), move |s: &mut App| s.domains.retain(|x| *x != d))
                    .build(&t)
                    .key(format!("chip-{d}")),
            );
        }
        list.child(Badge::trend(BadgeTrend::Up, "+12.4%").build(&t).key("trend"))
    }

    #[test]
    fn the_remove_button_takes_its_own_chip_out_and_is_named() {
        let state = App { domains: vec!["usenotra.com", "example.com"] };
        let mut rt = Runtime::new(state, view, (320.0, 200.0), Env::new(false, 2.0));
        rt.frame(0.0);
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Remove example.com"), "the remove button is named: {tree}");

        let (x, y) = rt.find("chip-example.com/remove").expect("the remove button is drawn");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..30 {
            rt.frame(1.0 / 60.0);
        }
        assert_eq!(rt.state.domains, ["usenotra.com"]);
        assert!(rt.find("chip-example.com").is_none());
    }

    #[test]
    fn status_text_reads_on_its_tint_in_both_themes() {
        for dark in [false, true] {
            let t = Theme::notra(dark);
            for tone in [t.c.success, t.c.warning, t.c.info, t.c.merged, t.c.destructive] {
                let ink = badge_ink(&t, tone).to_oklab()[0];
                assert!(if dark { ink > 0.7 } else { ink < 0.5 }, "ink lightness {ink} on dark={dark}");
            }
        }
    }
}
