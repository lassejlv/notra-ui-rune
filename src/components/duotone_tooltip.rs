//! Duotone Tooltip: a larger tooltip in the dualtone frame, with a title and an aside in a shell
//! header over a content card that sits inside the shell's 2-point rim.

use rune::{Anim, BoolHandler, El, Transition, Tx, col, row, spacer, text};
use rune_headless as headless;

use super::tooltip::{TooltipHover, TooltipSide, tooltip_anchor, tooltip_on_hover};
use crate::theme::{Theme, black, css, ease, semibold, shadow, tabular};

/// The gap between the trigger and the tooltip.
const GAP: f32 = 8.0;

enum Body {
    Text(String),
    Custom(Box<dyn Fn() -> El>),
}

/// A tooltip with a header and a content card.
///
/// Like [`Tooltip`](crate::Tooltip) it needs nothing from the app: it shows while the pointer is
/// over the trigger or the keyboard has focus on it. Pass [`DuotoneTooltip::open`] to decide
/// yourself when it shows.
///
/// ```
/// # use notra_ui::{Button, ButtonVariant, DuotoneTooltip, Theme};
/// # let (t, mut layer) = (Theme::notra(false), Vec::new());
/// let summary = DuotoneTooltip::new("summary", "Weekly summary")
///     .aside("Last 7 days")
///     .text("Visits grew 18% compared to the previous week, led by returning readers.")
///     .trigger(Button::new("Hover me").variant(ButtonVariant::Outline).build(&t))
///     .build(&t, &mut layer);
/// ```
/// 150 ms on Notra's ease-out, in and out.
fn duotone_fade() -> Anim {
    css(150.0, ease::OUT)
}

/// A fade from 4 points further from the trigger.
fn duotone_transition(side: TooltipSide) -> Transition {
    let (dx, dy) = match side {
        TooltipSide::Top => (0.0, -4.0),
        TooltipSide::Bottom => (0.0, 4.0),
        TooltipSide::Left => (-4.0, 0.0),
        TooltipSide::Right => (4.0, 0.0),
    };
    Transition::offset(dx, dy).combined(Transition::opacity())
}

#[must_use]
pub struct DuotoneTooltip {
    key: String,
    title: String,
    aside: Option<String>,
    body: Body,
    side: TooltipSide,
    width: f32,
    trigger: Option<El>,
    open: Option<bool>,
    hover: Option<BoolHandler>,
}

impl DuotoneTooltip {
    /// A tooltip headed `title`. Its parts are keyed `{key}-trigger` and `{key}-tooltip`.
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> DuotoneTooltip {
        DuotoneTooltip {
            key: key.into(),
            title: title.into(),
            aside: None,
            body: Body::Text(String::new()),
            side: TooltipSide::Bottom,
            width: 288.0,
            trigger: None,
            open: None,
            hover: None,
        }
    }

    /// Muted text at the header's trailing edge: a period, a count, a unit.
    pub fn aside(mut self, aside: impl Into<String>) -> Self {
        self.aside = Some(aside.into());
        self
    }

    /// The card's content as a paragraph of muted text.
    pub fn text(mut self, body: impl Into<String>) -> Self {
        self.body = Body::Text(body.into());
        self
    }

    /// The card's content as your own element, in place of [`Self::text`]. The closure may run
    /// more than once in a build.
    pub fn content(mut self, content: impl Fn() -> El + 'static) -> Self {
        self.body = Body::Custom(Box::new(content));
        self
    }

    /// The element the tooltip describes.
    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    /// The side of the trigger the tooltip opens on: below unless set.
    pub fn side(mut self, side: TooltipSide) -> Self {
        self.side = side;
        self
    }

    /// The tooltip's width: 288 points unless set.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Take control of when the tooltip shows. The app keeps the flag and usually flips it
    /// from [`Self::on_hover`].
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Called with `true` when the pointer enters the trigger or the keyboard focuses it, and
    /// `false` when it leaves. Only a controlled tooltip (one with [`Self::open`]) needs it.
    pub fn on_hover<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.hover = Some(BoolHandler::new(move |s: &mut S, inside, _: &mut Tx| f(s, inside)));
        self
    }

    fn card(&self, t: &Theme) -> El {
        let c = &t.c;
        let mut header = row()
            .key("header")
            .h(36.0)
            .px(10.0)
            .gap(12.0)
            .center_y()
            .child(text(self.title.clone()).key("title").font(semibold(t.ty.sm)).color(c.foreground).truncate());
        if let Some(aside) = &self.aside {
            header = header
                .child(spacer())
                .child(text(aside.clone()).key("aside").font(tabular(t.ty.xs)).color(c.muted_foreground));
        }
        let content = match &self.body {
            Body::Text(body) => text(body.clone()).font(t.ty.xs).color(c.muted_foreground).wrap().w_full(),
            Body::Custom(build) => build(),
        };
        let panel =
            row().key("card").padding(12.0).radius(13.0).fill(c.background).border(1.0, c.border).child(content);
        col()
            .w(self.width)
            .items_stretch()
            .px(3.0)
            .pt(1.0)
            .pb(3.0)
            .radius(16.0)
            .fill(c.shell)
            .border(1.0, c.shell_border)
            .box_shadow(shadow(4.0, 6.0, -1.0, black(0.1)))
            .box_shadow(shadow(2.0, 4.0, -2.0, black(0.1)))
            .child(header)
            .child(panel)
    }

    /// Returns the trigger in its anchor and puts the tooltip's surface into `layer`.
    pub fn build(mut self, t: &Theme, layer: &mut Vec<El>) -> El {
        let description = match &self.body {
            Body::Text(body) if !body.is_empty() => format!("{}. {}", self.title, body),
            _ => self.title.clone(),
        };
        let trigger = self.trigger.take().map(|e| e.description(description.clone()));
        let Some(open) = self.open else {
            let card = || self.card(t);
            // Notra's duotone tooltip is plain CSS: `transition duration-150 ease-out` between
            // `translate-y-1 opacity-0` and its place, the same both ways and without a scale.
            // 4 points away from the trigger, drawn as a scale so close to 1 that it only shifts.
            let motion = TooltipHover { scale: 0.999, drift: -4.0, enter: duotone_fade(), exit: duotone_fade() };
            return tooltip_on_hover(&self.key, trigger, &card, self.side.placement(), GAP, motion, layer);
        };
        let mut tip = headless::Tooltip::new(&self.key)
            .open(open)
            .placement(self.side.placement())
            .gap(GAP)
            .label(description)
            .describe_trigger(false)
            .content(
                self.card(t)
                    .transition(duotone_transition(self.side))
                    .transition_motion(duotone_fade(), duotone_fade())
                    .inert(),
            );
        if let Some(trigger) = trigger {
            tip = tip.trigger(trigger);
        }
        if let Some(hover) = self.hover {
            tip = tip.on_trigger_hover_handler(hover.clone()).on_trigger_focus_handler(hover);
        }
        tooltip_anchor(tip.build(layer))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Button, ButtonVariant};
    use rune::{Cx, Env, Runtime};

    #[derive(Default)]
    struct App {
        shown: bool,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        let mut layer = Vec::new();
        let button = |label: &str| Button::new(label).variant(ButtonVariant::Outline).build(&t);
        let plain = DuotoneTooltip::new("plain", "Weekly summary")
            .aside("Last 7 days")
            .text("Visits grew 18%.")
            .trigger(button("Hover me").key("plain-button"))
            .build(&t, &mut layer);
        let held = DuotoneTooltip::new("held", "Monthly summary")
            .text("Visits fell 2%.")
            .trigger(button("Controlled").key("held-button"))
            .open(s.shown)
            .on_hover(|s: &mut App, inside| s.shown = inside)
            .build(&t, &mut layer);
        crate::root(col().padding(40.0).gap(160.0).items_start().child(plain).child(held), layer)
    }

    fn settle(rt: &mut Runtime<App>) {
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
    }

    fn card_opacity(rt: &Runtime<App>) -> f32 {
        rt.presented("plain-tooltip/shown").expect("the card is in the tree").1
    }

    #[test]
    fn it_shows_under_the_pointer_and_describes_its_trigger() {
        let mut rt = Runtime::new(App::default(), view, (480.0, 520.0), Env::new(false, 2.0));
        rt.frame(0.0);
        assert!(card_opacity(&rt) < 0.01);
        let (x, y) = rt.find("plain-button").unwrap();
        rt.pointer_move(x, y);
        settle(&mut rt);
        assert!(card_opacity(&rt) > 0.99);
        let ([_, _, w, _], _) = rt.presented("plain-tooltip").unwrap();
        assert!((w - 288.0).abs() < 0.5, "the tooltip is 288 points wide, got {w}");
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Weekly summary. Visits grew 18%."), "the trigger is described: {tree}");
    }

    #[test]
    fn a_controlled_one_mounts_while_open() {
        let mut rt = Runtime::new(App::default(), view, (480.0, 520.0), Env::new(false, 2.0));
        rt.frame(0.0);
        assert!(rt.find("held-tooltip").is_none());
        let (x, y) = rt.find("held-button").unwrap();
        rt.pointer_move(x, y);
        settle(&mut rt);
        assert!(rt.state.shown);
        assert!(rt.find("held-tooltip").is_some());
        rt.pointer_move(470.0, 10.0);
        settle(&mut rt);
        assert!(!rt.state.shown);
        assert!(rt.find("held-tooltip").is_none());
    }

    #[test]
    fn it_rises_4_points_into_place_and_fades_in_150_ms_both_ways() {
        // Notra: `transition duration-150 ease-out`, `translate-y-1 opacity-0` while hidden.
        let mut rt = Runtime::new(App::default(), view, (480.0, 520.0), Env::new(false, 2.0));
        rt.frame(0.0);
        let rest = rt.presented("plain-tooltip").expect("the tooltip has a place").0;
        let hidden = rt.presented("plain-tooltip/shown").unwrap().0;
        // It opens below its trigger and waits 4 points further down, at its own size.
        assert!((hidden[1] - rest[1] - 4.0).abs() < 0.15, "hidden {hidden:?}, place {rest:?}");
        assert!((hidden[2] - rest[2]).abs() < 0.5, "it only shifts: {hidden:?}");

        let (x, y) = rt.find("plain-button").unwrap();
        rt.pointer_move(x, y);
        for frame in 1..=9 {
            rt.frame(1.0 / 60.0);
            let (card, opacity) = rt.presented("plain-tooltip/shown").unwrap();
            let p = crate::ease::OUT.eval((frame as f32 / 60.0 / 0.15).min(1.0));
            assert!((opacity - p).abs() < 0.01, "fade at frame {frame}: {opacity}, expected {p}");
            assert!((card[1] - (rest[1] + 4.0 * (1.0 - p))).abs() < 0.15, "rise at frame {frame}: {card:?}");
        }
        rt.pointer_move(470.0, 510.0);
        for frame in 1..=6 {
            rt.frame(1.0 / 60.0);
            let opacity = rt.presented("plain-tooltip/shown").unwrap().1;
            let p = 1.0 - crate::ease::OUT.eval((frame as f32 / 60.0 / 0.15).min(1.0));
            assert!((opacity - p).abs() < 0.01, "fade out at frame {frame}: {opacity}, expected {p}");
        }
    }
}
