//! Tooltip: a short hint on the inverted Depth surface, with an arrow and an optional keycap.
//! A [`TooltipGroup`] shares one surface between neighbouring triggers, so it glides from one
//! to the next instead of closing and reopening.

use std::rc::Rc;
use std::time::Duration;

use rune::{
    Anim, BoolHandler, Color, Curve, Easing, El, Side, Spring, SpringPair, StateAccess, Transition, Tx, Vec2, col, el,
    row, text,
};
use rune_headless::{self as headless, FloatingPlacement, Placement, trigger_key};

use crate::theme::{Finish, Theme, black, css, ease, inset, medium, mix, shadow, tabular, white};

/// The gap between a trigger and its tooltip. The arrow spans it.
const GAP: f32 = 4.0;
/// The widest a tooltip grows before its text wraps (Tailwind's `max-w-xs`).
const MAX_WIDTH: f32 = 320.0;

/// The side of its trigger a tooltip opens on. It flips when it doesn't fit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TooltipSide {
    #[default]
    Top,
    Right,
    Bottom,
    Left,
}

impl TooltipSide {
    pub(crate) fn placement(self) -> Placement {
        match self {
            TooltipSide::Top => Placement::Top,
            TooltipSide::Right => Placement::Right,
            TooltipSide::Bottom => Placement::Bottom,
            TooltipSide::Left => Placement::Left,
        }
    }

    /// How a tooltip enters and leaves: it fades and scales from 0.97 about the edge that faces
    /// the trigger, and on the way in also drifts 2 points away from the trigger. Give the
    /// element [`tooltip_motion`] too, which sets the timing.
    pub(crate) fn transition(self) -> Transition {
        let (origin, (dx, dy)) = match self {
            TooltipSide::Top => (Vec2::new(0.5, 1.0), (0.0, 2.0)),
            TooltipSide::Bottom => (Vec2::new(0.5, 0.0), (0.0, -2.0)),
            TooltipSide::Left => (Vec2::new(1.0, 0.5), (2.0, 0.0)),
            TooltipSide::Right => (Vec2::new(0.0, 0.5), (-2.0, 0.0)),
        };
        let shrink = Transition::scale_anchor(0.97, origin);
        // The springs are what a caller without `tooltip_motion` falls back to.
        Transition::asymmetric(shrink.combined(Transition::offset(dx, dy)), shrink)
            .springs(SpringPair::new(Spring::new(0.15, 0.0), Spring::new(0.1, 0.0)))
    }

    fn of(placement: Placement) -> TooltipSide {
        match placement.split().0 {
            Side::Top => TooltipSide::Top,
            Side::Bottom => TooltipSide::Bottom,
            Side::Left => TooltipSide::Left,
            Side::Right => TooltipSide::Right,
        }
    }
}

/// A tooltip takes 150 ms to arrive and 100 ms to leave, on Notra's ease-out.
pub(crate) const TOOLTIP_ENTER_MS: f32 = 150.0;
pub(crate) const TOOLTIP_EXIT_MS: f32 = 100.0;
/// A shared tooltip takes 200 ms to glide to the next trigger.
const TOOLTIP_GLIDE_MS: f32 = 200.0;

/// The timing of [`TooltipSide::transition`]: Notra's `transition-[opacity,scale,translate]
/// duration-150 ease-[cubic-bezier(0.23,1,0.32,1)]`, `data-ending-style:duration-100`.
pub(crate) fn tooltip_motion(surface: El) -> El {
    surface.transition_motion(css(TOOLTIP_ENTER_MS, ease::OUT), css(TOOLTIP_EXIT_MS, ease::OUT))
}

/// The colour of the tooltip's surface at its darkest: the page's text colour, so the tooltip
/// inverts with the theme as the secondary button does.
fn tooltip_fill(t: &Theme) -> Color {
    t.c.foreground
}

/// The tooltip card with its label and keycap, and the arrow behind it on the side that faces
/// the trigger.
pub(crate) fn tooltip_surface(t: &Theme, label: &str, kbd: Option<&str>, side: TooltipSide) -> El {
    // The arrow's centre sits 3 points inside the card's edge: only its tip shows past the card.
    let arrow = match side {
        TooltipSide::Top => row().pin(Some(0.0), None, Some(0.0), Some(-2.0)).h(10.0),
        TooltipSide::Bottom => row().pin(Some(0.0), Some(-2.0), Some(0.0), None).h(10.0),
        TooltipSide::Left => col().pin(None, Some(0.0), Some(-2.0), Some(0.0)).w(10.0),
        TooltipSide::Right => col().pin(Some(-2.0), Some(0.0), None, Some(0.0)).w(10.0),
    };
    el().child(arrow.key("arrow").center().child(tooltip_arrow(t)).a11y_hidden())
        .child(tooltip_body(t, label, kbd, true).key("body"))
}

/// The card alone: the inverted Depth surface with its label and keycap. `wraps` lets a long
/// label break into lines; a card that resizes in flight keeps its label on one line instead.
fn tooltip_body(t: &Theme, label: &str, kbd: Option<&str>, wraps: bool) -> El {
    let c = &t.c;
    let fill = tooltip_fill(t);
    let mut body =
        row().pl(11.0).pr(if kbd.is_some() { 5.0 } else { 11.0 }).py(5.0).gap(6.0).center_y().max_w(MAX_WIDTH);
    body = body.fill(fill).border(1.0, fill.alpha(0.6));
    if t.finish == Finish::Depth {
        body = body.gradient(mix(fill, c.background, 0.10), fill).box_shadow(inset(1.0, 0.0, white(0.22)));
    }
    let label = text(label.to_owned()).key("label").font(t.ty.xs).color(c.background);
    body = t
        .corner(body, 10.0)
        .box_shadow(shadow(1.0, 2.0, 0.0, black(0.16)))
        .box_shadow(shadow(6.0, 16.0, -4.0, black(0.24)))
        .child(if wraps { label.wrap().shrink() } else { label.nowrap() });
    if let Some(keys) = kbd {
        body = body.child(tooltip_keycap(t, keys));
    }
    body
}

/// The arrow: a 10-point square turned 45 degrees, in the card's darkest colour.
fn tooltip_arrow(t: &Theme) -> El {
    el().size(10.0, 10.0).radius(2.0).fill(tooltip_fill(t)).rotate(std::f32::consts::FRAC_PI_4)
}

/// The curve a group's card flies on. Rune blends a matched flight into an anchored element's
/// place twice over (once as the frame's flight and once as the anchor's offset), so the distance
/// left to travel is the square of what the curve leaves. This is `1 - sqrt(1 - ease_out(x))`,
/// which makes the card's travel exactly Notra's ease-out, `cubic-bezier(0.23, 1, 0.32, 1)`.
static GLIDE: [[f32; 2]; 26] = [
    [0.000, 0.0000],
    [0.010, 0.0218],
    [0.020, 0.0439],
    [0.035, 0.0773],
    [0.050, 0.1111],
    [0.070, 0.1563],
    [0.090, 0.2016],
    [0.120, 0.2689],
    [0.150, 0.3343],
    [0.180, 0.3966],
    [0.220, 0.4735],
    [0.260, 0.5426],
    [0.300, 0.6038],
    [0.350, 0.6700],
    [0.400, 0.7264],
    [0.450, 0.7745],
    [0.500, 0.8156],
    [0.560, 0.8573],
    [0.620, 0.8921],
    [0.680, 0.9211],
    [0.740, 0.9451],
    [0.800, 0.9647],
    [0.860, 0.9802],
    [0.920, 0.9918],
    [0.960, 0.9972],
    [1.000, 1.0000],
];

/// The matched id a group's cards share.
fn shared_key(group: &str) -> String {
    headless::tooltip_key(group)
}

/// A keycap inside a tooltip: a tint of the card's own text colour.
fn tooltip_keycap(t: &Theme, keys: &str) -> El {
    let tint = if t.dark { t.c.background.alpha(0.1) } else { white(0.2) };
    row()
        .key("kbd")
        .h(20.0)
        .min_w(20.0)
        .px(6.0)
        .center()
        .radius(4.0)
        .fill(tint)
        .child(text(keys.to_owned()).font(tabular(medium(t.ty.xs)).lh(12.0)).color(t.c.background).a11y_hidden())
}

/// The box a tooltip is placed against: it hugs its trigger, so a parent that stretches its
/// children doesn't move the tooltip away from what it describes.
pub(crate) fn tooltip_anchor(anchor: El) -> El {
    anchor.w_fit().h_fit()
}

/// How a tooltip that needs no app state appears: the hover track can fade and scale but not
/// shift, so a drift is drawn as a scale about a point far enough beyond one edge of the card
/// that the edge moves by the drift.
#[derive(Clone, Copy)]
pub(crate) struct TooltipHover {
    /// The scale the hidden card rests at.
    pub scale: f32,
    /// How far the hidden card sits from its place, in points: positive is nearer the trigger,
    /// negative is further from it.
    pub drift: f32,
    pub enter: Anim,
    pub exit: Anim,
}

impl TooltipHover {
    /// Notra's tooltip: from 0.97 and 2 points nearer its trigger, 150 ms in and 100 ms out.
    pub(crate) fn tooltip() -> TooltipHover {
        TooltipHover {
            scale: 0.97,
            drift: 2.0,
            enter: css(TOOLTIP_ENTER_MS, ease::OUT),
            exit: css(TOOLTIP_EXIT_MS, ease::OUT),
        }
    }
}

/// Mounts `card` as a tooltip that needs no app state: the runtime shows it while the pointer
/// is over `trigger` or the keyboard has focus inside it, and moves it without re-running the
/// view. Returns the trigger in its anchor (`{key}-trigger`) and pushes the surface
/// (`{key}-tooltip`) into `layer`. `card` is called twice.
pub(crate) fn tooltip_on_hover(
    key: &str,
    trigger: Option<El>,
    card: &dyn Fn() -> El,
    placement: Placement,
    gap: f32,
    motion: TooltipHover,
    layer: &mut Vec<El>,
) -> El {
    // One hover group spans the trigger and the surface, so lighting one lights the other.
    //
    // The surface must not light itself, or resting the pointer where a hidden tooltip would be
    // would show it. So the group's member on this side has no area for the pointer to be in:
    // a line along one edge that the visible card hangs from. An invisible copy of the card gives
    // the anchored box its size.
    //
    // The line lies on the edge the card moves towards while hidden, the pivot hangs `reach`
    // points beyond it, and the card hangs back from the pivot to where it belongs. Scaling the
    // pivot by `scale` then moves that edge of the card by exactly `drift`.
    let reach = motion.drift.abs() / (1.0 - motion.scale);
    let facing = match TooltipSide::of(placement) {
        // Above its trigger: the edge that faces it is the bottom one.
        TooltipSide::Top => Side::Bottom,
        TooltipSide::Bottom => Side::Top,
        TooltipSide::Left => Side::Right,
        TooltipSide::Right => Side::Left,
    };
    let towards = if motion.drift >= 0.0 {
        facing
    } else {
        match facing {
            Side::Top => Side::Bottom,
            Side::Bottom => Side::Top,
            Side::Left => Side::Right,
            Side::Right => Side::Left,
        }
    };
    let anchor_key = trigger_key(key);
    let group: Rc<str> = Rc::from(key);
    let (line, pivot, shown) = match towards {
        Side::Bottom => (
            el().pin(Some(0.0), None, Some(0.0), Some(0.0)).h(0.0),
            el().pin(Some(0.0), Some(reach), Some(0.0), None).h(0.0),
            card().pin(Some(0.0), None, Some(0.0), Some(reach)),
        ),
        Side::Top => (
            el().pin(Some(0.0), Some(0.0), Some(0.0), None).h(0.0),
            el().pin(Some(0.0), Some(-reach), Some(0.0), None).h(0.0),
            card().pin(Some(0.0), Some(reach), Some(0.0), None),
        ),
        Side::Right => (
            el().pin(None, Some(0.0), Some(0.0), Some(0.0)).w(0.0),
            el().pin(Some(reach), Some(0.0), None, Some(0.0)).w(0.0),
            card().pin(None, Some(0.0), Some(reach), Some(0.0)),
        ),
        Side::Left => (
            el().pin(Some(0.0), Some(0.0), None, Some(0.0)).w(0.0),
            el().pin(Some(-reach), Some(0.0), None, Some(0.0)).w(0.0),
            card().pin(Some(reach), Some(0.0), None, Some(0.0)),
        ),
    };
    let pivot = pivot
        .scale(motion.scale)
        .group_scale(1.0 / motion.scale)
        .group_opacity(0.0, 1.0)
        .group_motion(motion.enter, motion.exit)
        .child(shown.key("shown"));
    let line = line.hover_group_shared(group.clone()).child(pivot);
    let tip = el().key(headless::tooltip_key(key)).a11y_hidden().child(card().opacity(0.0)).child(line);
    layer.push(FloatingPlacement::new(placement).gap(gap).apply(tip, &anchor_key));
    tooltip_anchor(row().key(anchor_key).hover_group_shared(group).children(trigger))
}

/// A tooltip on one trigger.
///
/// By default it needs nothing from the app: it shows while the pointer is over the trigger or
/// the keyboard has focus on it, and the runtime fades it without re-running the view.
///
/// ```
/// # use notra_ui::{Button, ButtonVariant, Tooltip, TooltipSide, Theme, icons};
/// # let (t, mut layer) = (Theme::notra(false), Vec::new());
/// let copy = Tooltip::new("copy-tip", "Copy link")
///     .kbd("⌘C")
///     .side(TooltipSide::Bottom)
///     .trigger(Button::icon_only(&icons::COPY, "Copy link").variant(ButtonVariant::Ghost).build(&t))
///     .build(&t, &mut layer);
/// ```
///
/// Pass [`Tooltip::open`] to decide yourself when it shows (after a delay, say): the surface
/// then mounts and unmounts with Notra's scale-and-drift transition, and
/// [`Tooltip::on_hover`] reports the pointer and keyboard focus.
#[must_use]
pub struct Tooltip {
    key: String,
    label: String,
    kbd: Option<String>,
    side: TooltipSide,
    trigger: Option<El>,
    open: Option<bool>,
    describe: bool,
    hover: Option<BoolHandler>,
}

impl Tooltip {
    /// A tooltip that says `label`. Its parts are keyed `{key}-trigger` and `{key}-tooltip`.
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Tooltip {
        Tooltip {
            key: key.into(),
            label: label.into(),
            kbd: None,
            side: TooltipSide::Top,
            trigger: None,
            open: None,
            describe: true,
            hover: None,
        }
    }

    /// The element the tooltip describes.
    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    pub fn side(mut self, side: TooltipSide) -> Self {
        self.side = side;
        self
    }

    /// A keycap after the label, such as "⌘B". It is a hint: bind the key yourself.
    pub fn kbd(mut self, keys: impl Into<String>) -> Self {
        self.kbd = Some(keys.into());
        self
    }

    /// Whether the label is also the trigger's accessible description. On unless turned off;
    /// turn it off when the tooltip only repeats the trigger's own name.
    pub fn describe_trigger(mut self, describe: bool) -> Self {
        self.describe = describe;
        self
    }

    /// Take control of when the tooltip shows. The app keeps the flag and usually flips it
    /// from [`Tooltip::on_hover`].
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Called with `true` when the pointer enters the trigger or the keyboard focuses it, and
    /// `false` when it leaves. Only a controlled tooltip (one with [`Tooltip::open`]) needs it.
    pub fn on_hover<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.hover = Some(BoolHandler::new(move |s: &mut S, inside, _: &mut Tx| f(s, inside)));
        self
    }

    /// Returns the trigger in its anchor and puts the tooltip's surface into `layer`.
    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let trigger = self.trigger.map(|e| if self.describe { e.description(self.label.clone()) } else { e });

        if let Some(open) = self.open {
            let mut tip = headless::Tooltip::new(&self.key)
                .open(open)
                .placement(self.side.placement())
                .gap(GAP)
                .label(self.label.clone())
                .describe_trigger(false)
                .content(
                    tooltip_motion(
                        tooltip_surface(t, &self.label, self.kbd.as_deref(), self.side)
                            .transition(self.side.transition()),
                    )
                    .inert(),
                );
            if let Some(trigger) = trigger {
                tip = tip.trigger(trigger);
            }
            if let Some(hover) = self.hover {
                tip = tip.on_trigger_hover_handler(hover.clone()).on_trigger_focus_handler(hover);
            }
            return tooltip_anchor(tip.build(layer));
        }

        let card = || tooltip_surface(t, &self.label, self.kbd.as_deref(), self.side);
        tooltip_on_hover(&self.key, trigger, &card, self.side.placement(), GAP, TooltipHover::tooltip(), layer)
    }
}

/// One trigger of a [`TooltipGroup`] and what its tooltip says.
pub struct TooltipGroupItem {
    id: String,
    label: String,
    kbd: Option<String>,
    describe: bool,
    trigger: El,
}

impl TooltipGroupItem {
    /// `trigger` with a tooltip that says `label`. `id` is what the group's `active` names.
    pub fn new(id: impl Into<String>, label: impl Into<String>, trigger: El) -> TooltipGroupItem {
        TooltipGroupItem { id: id.into(), label: label.into(), kbd: None, describe: true, trigger }
    }

    /// A keycap after the label.
    pub fn kbd(mut self, keys: impl Into<String>) -> Self {
        self.kbd = Some(keys.into());
        self
    }

    /// Whether the label is also the trigger's accessible description while its tooltip shows.
    /// On unless turned off; turn it off when the tooltip only repeats the trigger's own name.
    pub fn describe_trigger(mut self, describe: bool) -> Self {
        self.describe = describe;
        self
    }
}

type ActiveHandler = Rc<dyn Fn(StateAccess<'_>, Option<&str>, &mut Tx)>;

/// Neighbouring triggers that share one tooltip, a toolbar's buttons for one. Moving from one
/// trigger to the next slides the tooltip over and resizes it to the new label. The app keeps
/// which trigger is active:
///
/// ```
/// # use notra_ui::{Button, ButtonVariant, TooltipGroup, TooltipGroupItem, Theme, icons};
/// # use rune::row;
/// # struct App { tip: Option<String> }
/// # let (t, s, mut layer) = (Theme::notra(false), App { tip: None }, Vec::new());
/// let button = |label: &str| Button::icon_only(&icons::COPY, label).variant(ButtonVariant::Ghost).build(&t);
/// let buttons = TooltipGroup::new("toolbar")
///     .item(TooltipGroupItem::new("copy", "Copy", button("Copy")).kbd("⌘C"))
///     .item(TooltipGroupItem::new("paste", "Paste", button("Paste")).kbd("⌘V"))
///     .active(s.tip.as_deref())
///     .on_active(|s: &mut App, id: Option<&str>| s.tip = id.map(str::to_owned))
///     .build(&t, &mut layer);
/// let toolbar = row().gap(2.0).children(buttons);
/// ```
#[must_use]
pub struct TooltipGroup {
    key: String,
    side: TooltipSide,
    items: Vec<TooltipGroupItem>,
    active: Option<String>,
    on_active: Option<ActiveHandler>,
}

impl TooltipGroup {
    /// A group whose triggers are keyed `{key}-{id}-trigger`, whose cards are keyed
    /// `{key}-{id}-tooltip` and whose arrows are keyed `{key}-{id}-arrow`.
    pub fn new(key: impl Into<String>) -> TooltipGroup {
        TooltipGroup { key: key.into(), side: TooltipSide::Top, items: Vec::new(), active: None, on_active: None }
    }

    pub fn item(mut self, item: TooltipGroupItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = TooltipGroupItem>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn side(mut self, side: TooltipSide) -> Self {
        self.side = side;
        self
    }

    /// The id of the trigger whose tooltip shows.
    pub fn active(mut self, id: Option<&str>) -> Self {
        self.active = id.map(str::to_owned);
        self
    }

    /// Called with the id of the trigger the pointer or the keyboard moved to, or `None` when
    /// it left the group: store it and pass it back through [`Self::active`].
    pub fn on_active<S: 'static>(mut self, f: impl Fn(&mut S, Option<&str>) + 'static) -> Self {
        self.on_active = Some(Rc::new(move |s, id, _| f(s.downcast::<S>(), id)));
        self
    }

    /// Returns the triggers in order, each in its anchor, and pushes the shared surface into
    /// `layer` while one of them is active.
    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> Vec<El> {
        let active = self.active.as_deref().and_then(|id| self.items.iter().find(|i| i.id == id));
        if let Some(item) = active {
            let anchor_key = trigger_key(&[self.key.as_str(), "-", item.id.as_str()].concat());
            // Each trigger has its own card and arrow, and across the group they share matched
            // ids: when the active trigger changes, the new card starts where the old one was and
            // flies to its own place, growing or shrinking to its label on the way, and the arrow
            // flies along under it. Notra moves both over 200 ms on its ease-out
            // (`transition-[top,left] duration-200`); the label swaps at once and the card crops
            // it until it has grown. The card is the matched element itself, so its fill, border
            // and corners travel with the frame instead of being cropped by it.
            let glide: Anim = Curve::tween_proportional(TOOLTIP_GLIDE_MS / 1000.0, Easing::Piecewise(&GLIDE));
            let id = [self.key.as_str(), "-", item.id.as_str()].concat();
            let offset = match self.side {
                TooltipSide::Top => Transition::offset(0.0, 2.0),
                TooltipSide::Bottom => Transition::offset(0.0, -2.0),
                TooltipSide::Left => Transition::offset(2.0, 0.0),
                TooltipSide::Right => Transition::offset(-2.0, 0.0),
            };
            // The arrow spans the gap: its centre 3 points inside the card's edge, 2 points
            // clear of the trigger. It is pushed first, so it draws behind the card.
            let arrow =
                tooltip_motion(
                    tooltip_arrow(t).key([id.as_str(), "-arrow"].concat()).inert().a11y_hidden().transition(
                        Transition::asymmetric(offset.combined(Transition::opacity()), Transition::opacity()),
                    ),
                )
                .matched([shared_key(&self.key).as_str(), "-arrow"].concat())
                .matched_in_place()
                .matched_motion(glide);
            layer.push(FloatingPlacement::new(self.side.placement()).gap(2.0).apply(arrow, &anchor_key));
            let surface = tooltip_motion(
                tooltip_body(t, &item.label, item.kbd.as_deref(), false)
                    .key(headless::tooltip_key(&id))
                    .role("tooltip")
                    .label(item.label.clone())
                    .inert()
                    .transition(self.side.transition()),
            )
            .matched(shared_key(&self.key))
            .matched_in_place()
            .matched_crop()
            .matched_motion(glide);
            layer.push(FloatingPlacement::new(self.side.placement()).gap(GAP).apply(surface, &anchor_key));
        }

        let mut out = Vec::with_capacity(self.items.len());
        for item in self.items {
            let is_active = self.active.as_deref() == Some(item.id.as_str());
            let anchor_key = trigger_key(&[self.key.as_str(), "-", item.id.as_str()].concat());
            let mut trigger = item.trigger;
            if let Some(keys) = &item.kbd {
                trigger = trigger.shortcut_hint(keys.clone());
            }
            if is_active && item.describe {
                trigger = trigger.description(item.label);
            }
            let mut anchor = tooltip_anchor(row().key(anchor_key).child(trigger));
            if let Some(cb) = &self.on_active {
                // A short wait before a trigger reports that the pointer left it bridges the gap to
                // its neighbour, whose enter arrives first. By then this trigger is no longer the
                // active one, and its late leave says nothing.
                let (enter, id) = (cb.clone(), item.id.clone());
                let leave = cb.clone();
                let handler = BoolHandler::from_erased(move |s, inside, tx| {
                    if inside {
                        enter(s, Some(&id), tx);
                    } else if is_active {
                        leave(s, None, tx);
                    }
                });
                anchor = anchor
                    .hover_delays(Duration::ZERO, Duration::from_millis(80))
                    .on_hover_change_handler(handler.clone())
                    .on_focus_within_change_handler(handler);
            }
            out.push(anchor);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Button, ButtonVariant, icons};
    use rune::{Cx, Env, Runtime};

    #[derive(Default)]
    struct App {
        tip: Option<String>,
        shown: bool,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        let mut layer = Vec::new();
        let button = |label: &str| Button::icon_only(&icons::COPY, label).variant(ButtonVariant::Ghost).build(&t);
        let plain =
            Tooltip::new("plain", "Copy link").trigger(button("Copy").key("plain-button")).build(&t, &mut layer);
        let controlled = Tooltip::new("held", "Saved")
            .trigger(button("Save").key("held-button"))
            .open(s.shown)
            .on_hover(|s: &mut App, inside| s.shown = inside)
            .build(&t, &mut layer);
        let group = TooltipGroup::new("bar")
            .item(TooltipGroupItem::new("bold", "Bold", button("Bold")).kbd("⌘B"))
            .item(TooltipGroupItem::new("italic", "Italic", button("Italic")).kbd("⌘I"))
            .active(s.tip.as_deref())
            .on_active(|s: &mut App, id: Option<&str>| s.tip = id.map(str::to_owned))
            .build(&t, &mut layer);
        let body = col()
            .padding(80.0)
            .gap(60.0)
            .items_start()
            .child(plain)
            .child(controlled)
            .child(row().gap(2.0).children(group));
        crate::root(body, layer)
    }

    fn runtime() -> Runtime<App> {
        let mut rt = Runtime::new(App::default(), view, (480.0, 420.0), Env::new(false, 2.0));
        rt.frame(0.0);
        rt
    }

    fn settle(rt: &mut Runtime<App>) {
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
    }

    fn hover(rt: &mut Runtime<App>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element keyed {key:?}"));
        rt.pointer_move(x, y);
        settle(rt);
    }

    /// The presented opacity of the plain tooltip's visible card.
    fn card_opacity(rt: &Runtime<App>) -> f32 {
        rt.presented("plain-tooltip/shown").expect("the card is in the tree").1
    }

    #[test]
    fn a_plain_tooltip_shows_under_the_pointer_without_any_app_state() {
        let mut rt = runtime();
        assert!(card_opacity(&rt) < 0.01, "hidden at rest");
        hover(&mut rt, "plain-button");
        assert!(card_opacity(&rt) > 0.99, "shown while the pointer is on the trigger");

        // The pointer where the hidden tooltip sits doesn't bring it back.
        let ([x, y, w, h], _) = rt.presented("plain-tooltip").expect("the tooltip has a place");
        rt.pointer_move(470.0, 410.0);
        settle(&mut rt);
        assert!(card_opacity(&rt) < 0.01, "hidden again");
        rt.pointer_move(x + w / 2.0, y + h / 2.0);
        settle(&mut rt);
        assert!(card_opacity(&rt) < 0.01, "the tooltip doesn't show itself");
        assert!(rt.accessibility_json().to_string().contains("Copy link"), "the trigger is described");
    }

    #[test]
    fn a_controlled_tooltip_reports_hover_and_mounts_while_open() {
        let mut rt = runtime();
        assert!(rt.find("held-tooltip").is_none());
        hover(&mut rt, "held-button");
        assert!(rt.state.shown);
        assert!(rt.find("held-tooltip").is_some());
        rt.pointer_move(470.0, 410.0);
        settle(&mut rt);
        assert!(!rt.state.shown);
        assert!(rt.find("held-tooltip").is_none());
    }

    /// The eased progress of a `ms` tween on Notra's ease-out, `frame` 60 Hz frames in.
    fn eased(ms: f32, frame: usize) -> f32 {
        crate::ease::OUT.eval(((frame as f32 / 60.0) / (ms / 1000.0)).min(1.0))
    }

    #[test]
    fn a_group_glides_its_card_and_arrow_to_the_next_trigger_in_200_ms() {
        let mut rt = runtime();
        let centre = |r: [f32; 4]| r[0] + r[2] / 2.0;
        hover(&mut rt, "bar-bold-trigger");
        assert_eq!(rt.state.tip.as_deref(), Some("bold"));
        let first = rt.presented("bar-bold-tooltip").expect("the card is drawn").0;
        let first_arrow = rt.presented("bar-bold-arrow").expect("the arrow is drawn").0;

        // Notra: `transition-[top,left] duration-200 ease-[cubic-bezier(0.23,1,0.32,1)]` on the
        // shared positioner and on its arrow.
        let (x, y) = rt.find("bar-italic-trigger").unwrap();
        rt.pointer_move(x, y);
        let mut flight = Vec::new();
        for _ in 0..14 {
            rt.frame(1.0 / 60.0);
            assert!(rt.presented("bar-bold-tooltip").is_none(), "one card, not two");
            let (card, opacity) = rt.presented("bar-italic-tooltip").expect("the next card took over");
            assert_eq!(opacity, 1.0, "it never fades on the way");
            flight.push((centre(card), centre(rt.presented("bar-italic-arrow").expect("its arrow").0)));
        }
        settle(&mut rt);
        assert_eq!(rt.state.tip.as_deref(), Some("italic"), "the late leave of the first trigger says nothing");
        let second = rt.presented("bar-italic-tooltip").expect("it landed").0;
        let second_arrow = rt.presented("bar-italic-arrow").unwrap().0;
        assert!(centre(second) > centre(first) + 20.0, "it moved to the next trigger: {first:?} {second:?}");
        for frame in [1, 2, 4, 8] {
            let p = eased(200.0, frame);
            let (card, arrow) = flight[frame - 1];
            let want = centre(first) + (centre(second) - centre(first)) * p;
            assert!((card - want).abs() < 0.3, "card at frame {frame}: {card}, expected {want}");
            let want = centre(first_arrow) + (centre(second_arrow) - centre(first_arrow)) * p;
            assert!((arrow - want).abs() < 0.3, "arrow at frame {frame}: {arrow}, expected {want}");
        }
        assert!((flight[12].0 - centre(second)).abs() < 0.05, "landed after 200 ms: {flight:?}");

        rt.pointer_move(470.0, 410.0);
        settle(&mut rt);
        assert_eq!(rt.state.tip, None);
        assert!(rt.find("bar-italic-tooltip").is_none());
    }

    #[test]
    fn a_plain_tooltip_scales_from_097_drifts_2_points_and_fades_in_150_ms() {
        // Notra: `transition-[opacity,scale,translate] duration-150`, starting at scale 0.97 and
        // 2 points nearer its trigger; `data-ending-style:duration-100`.
        let mut rt = runtime();
        let (x, y) = rt.find("plain-button").unwrap();
        let rest = rt.presented("plain-tooltip").expect("the tooltip has a place").0;
        let (hidden, opacity) = rt.presented("plain-tooltip/shown").unwrap();
        assert_eq!(opacity, 0.0);
        // It opens above its trigger, so its bottom edge starts 2 points lower.
        assert!((hidden[2] - rest[2] * 0.97).abs() < 0.05, "hidden at 0.97: {hidden:?} of {rest:?}");
        assert!((hidden[1] + hidden[3] - (rest[1] + rest[3]) - 2.0).abs() < 0.05, "2 points nearer: {hidden:?}");

        rt.pointer_move(x, y);
        for frame in 1..=10 {
            rt.frame(1.0 / 60.0);
            let (card, opacity) = rt.presented("plain-tooltip/shown").unwrap();
            let p = eased(150.0, frame);
            assert!((opacity - p).abs() < 0.01, "fade at frame {frame}: {opacity}, expected {p}");
            let bottom = rest[1] + rest[3] + 2.0 * (1.0 - p);
            assert!((card[1] + card[3] - bottom).abs() < 0.05, "drift at frame {frame}: {card:?}, expected {bottom}");
        }
        assert_eq!(rt.presented("plain-tooltip/shown").unwrap().0, rest, "landed on its place");

        rt.pointer_move(470.0, 410.0);
        for frame in 1..=6 {
            rt.frame(1.0 / 60.0);
            let opacity = rt.presented("plain-tooltip/shown").unwrap().1;
            let p = 1.0 - eased(100.0, frame);
            assert!((opacity - p).abs() < 0.01, "fade out at frame {frame}: {opacity}, expected {p}");
        }
    }
}
