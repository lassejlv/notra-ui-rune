//! Toast: Notra's Sonner toasts, a stack of short messages on the Depth surface with a tinted
//! status icon.
//!
//! The app owns the stack: keep a [`ToastStack`] in state, show toasts with [`toast_show`], step
//! its timers from `poll` with [`toast_tick`], and draw one [`Toast`] per entry inside a
//! [`ToastRegion`] pushed into the window's overlay layer.
//!
//! Tell each toast its place with [`Toast::stacked_in`] and the stack behaves as Sonner's does:
//! the newest toast in front, up to two more peeking out behind it, and all of them laid out one
//! above the other while the pointer is on the stack. A toast arrives from the edge in 400 ms,
//! leaves in 200 ms, and every move in between takes 400 ms on the CSS `ease` curve.

use rune::{Anim, Color, Easing, Edge, El, Icon, LoopSpec, Transition, Tx, col, icon, row, text};
use rune_headless::{self as headless, Acts};

pub use rune_headless::toast::{
    ToastEffect, ToastEntry, ToastEvent, ToastPage, ToastPlacement, ToastStack, ToastStackState, ToastTimer,
};

use super::alert::alert_chip;
use super::button::{Button, ButtonSize, ButtonVariant};
use crate::icons;
use crate::theme::{Finish, Surface, Theme, black, css, ease, inset, medium, mix, shadow, white};

/// What a toast reports. It picks the icon and its tint; the surface stays neutral.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastKind {
    /// A plain message with no icon.
    #[default]
    Default,
    Success,
    Info,
    Warning,
    /// A failure. Announced at once, as an alert.
    Error,
    /// Work in progress, with a turning icon.
    Loading,
}

/// The corner of the window a [`ToastRegion`] sits in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastPosition {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    #[default]
    BottomRight,
}

/// Sonner moves, resizes and fades its toasts over 400 ms on the CSS `ease` curve.
const MOVE: Anim = css(400.0, ease::EASE);
/// Sonner takes a closed toast out of the page 200 ms into that same 400 ms move. This is the
/// first half of the `ease` curve stretched over those 200 ms, so the toast leaves as it does
/// there and is gone when Sonner drops it.
const LEAVE: Anim = css(200.0, Easing::cubic(0.35, 0.087, 0.455, 0.662));
/// How far each toast behind the front one rises above it in a collapsed stack: Notra's gap.
const PEEK: f32 = 8.0;
/// How much smaller each toast behind the front one is drawn.
const SHRINK: f32 = 0.05;
/// How many toasts of a stack show at once.
const VISIBLE: usize = 3;

type ToastButton = Box<dyn FnOnce(&Theme) -> El>;
type ToastHook = Box<dyn FnOnce(headless::Toast) -> headless::Toast>;
type ToastRegionHook = Box<dyn FnOnce(headless::ToastRegion) -> headless::ToastRegion>;

/// A single toast notification displayed inside a [`ToastRegion`].
///
/// ```
/// use notra_ui::{Theme, Toast, ToastKind};
///
/// let t = Theme::notra(false);
/// let _el = Toast::new("saved", "Saved").kind(ToastKind::Success).build(&t);
/// ```
#[must_use]
pub struct Toast {
    key: String,
    title: String,
    description: Option<String>,
    kind: ToastKind,
    glyph: Option<&'static Icon>,
    action: Option<ToastButton>,
    cancel: Option<ToastButton>,
    close: Option<Acts>,
    width: f32,
    from: Edge,
    hover: Option<ToastHook>,
    slot: Option<(usize, usize, bool)>,
}

impl Toast {
    /// A toast keyed `key` (its entry's key or id, so it keeps its identity as the stack
    /// changes) that says `title`.
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Toast {
        Toast {
            key: key.into(),
            title: title.into(),
            description: None,
            kind: ToastKind::Default,
            glyph: None,
            action: None,
            cancel: None,
            close: None,
            width: 356.0,
            from: Edge::Bottom,
            hover: None,
            slot: None,
        }
    }

    pub fn kind(mut self, kind: ToastKind) -> Self {
        self.kind = kind;
        self
    }

    /// A second line in smaller muted text.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Replaces the kind's icon.
    pub fn icon(mut self, glyph: &'static Icon) -> Self {
        self.glyph = Some(glyph);
        self
    }

    /// The toast's width in points. 356 unless set.
    pub fn width(mut self, points: f32) -> Self {
        if points.is_finite() && points > 0.0 {
            self.width = points;
        }
        self
    }

    /// The edge the toast arrives from and leaves through. The bottom unless set; use the top
    /// for a region at the top of the window.
    pub fn enter_from(mut self, edge: Edge) -> Self {
        self.from = edge;
        self
    }

    /// The toast's place in a Sonner stack: `index` toasts are in front of it (0 for the
    /// newest) out of `count` in all, and `expanded` says the stack is open, with every toast at
    /// its own height. Collapsed, a toast behind the front one takes the front one's box, rises
    /// 8 points per place, shrinks by a twentieth per place and hides its contents; only three
    /// show. Without this the toast is a plain member of a column.
    pub fn stacked(mut self, index: usize, count: usize, expanded: bool) -> Self {
        self.slot = Some((index, count.max(index + 1), expanded));
        self
    }

    /// [`Toast::stacked`] read from the stack itself, for the entry with this `id`. The stack is
    /// expanded while the pointer is on it or a press on it is held (see [`toast_hover`]).
    pub fn stacked_in<O>(self, stack: &ToastStack<O>, id: u64) -> Self {
        let entries = stack.entries();
        match entries.iter().position(|e| e.id == id) {
            Some(at) => self.stacked(entries.len() - 1 - at, entries.len(), stack.stack().expanded()),
            None => self,
        }
    }

    /// A primary button at the trailing edge, such as "Undo".
    pub fn action<S: 'static>(mut self, label: impl Into<String>, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let label = label.into();
        self.action =
            Some(Box::new(move |t| Button::new(label).size(ButtonSize::Xs).on_press_tx(f).build(t).key("action")));
        self
    }

    /// A quiet button beside the action, such as "Dismiss".
    pub fn cancel<S: 'static>(mut self, label: impl Into<String>, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let label = label.into();
        self.cancel = Some(Box::new(move |t| {
            Button::new(label).size(ButtonSize::Xs).variant(ButtonVariant::Ghost).on_press_tx(f).build(t).key("cancel")
        }));
        self
    }

    /// Adds a round close button at the toast's top leading corner, shown while the pointer or
    /// keyboard focus is on the toast.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let mut acts = Acts::default();
        acts.press_tx(f);
        self.close = Some(acts);
        self
    }

    /// Called as the pointer comes onto the toast and leaves it.
    pub fn on_hover_change<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        self.hover = Some(Box::new(move |toast| toast.on_hover_change(f)));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.c;
        let (tone, glyph): (Option<Color>, Option<&'static Icon>) = match self.kind {
            ToastKind::Default => (None, None),
            ToastKind::Success => (Some(c.success), Some(&icons::CIRCLE_CHECK)),
            ToastKind::Info => (Some(c.info), Some(&icons::INFO)),
            ToastKind::Warning => (Some(c.warning), Some(&icons::TRIANGLE_ALERT)),
            ToastKind::Error => (Some(c.destructive), Some(&icons::OCTAGON_X)),
            ToastKind::Loading => (None, Some(&icons::LOADER)),
        };
        let glyph = self.glyph.or(glyph);

        let (index, count, expanded) = self.slot.unwrap_or((0, 0, true));
        let behind = index > 0 && !expanded;
        let mut surface = row().w(self.width).padding(13.0).center_y().hover_group();
        // Everything in the toast but its surface: it fades out while the toast is tucked behind
        // the front one, where only the surface shows, and takes no input there.
        let mut body = row().w_full().gap(10.0).center_y().opacity(if behind { 0.0 } else { 1.0 }).opacity_motion(MOVE);
        if behind {
            body = body.inert();
        }
        surface = match t.finish {
            Finish::Depth => {
                let (top, bottom, border) = if t.dark {
                    (c.input, c.muted, c.input)
                } else {
                    (c.background, mix(c.background, c.muted, 0.6), c.border)
                };
                let e = surface.fill(bottom).gradient(top, bottom).border(1.0, border);
                if t.dark {
                    e.box_shadow(inset(1.0, 0.0, white(0.06)))
                        .box_shadow(shadow(1.0, 2.0, 0.0, black(0.4)))
                        .box_shadow(shadow(8.0, 24.0, -8.0, black(0.6)))
                } else {
                    e.box_shadow(inset(1.0, 0.0, white(0.7)))
                        .box_shadow(shadow(1.0, 2.0, 0.0, black(0.06)))
                        .box_shadow(shadow(8.0, 24.0, -8.0, black(0.14)))
                }
            }
            Finish::Flat => surface
                .fill(c.popover)
                .border(1.0, c.border)
                .box_shadow(shadow(1.0, 2.0, 0.0, black(if t.dark { 0.4 } else { 0.06 })))
                .box_shadow(shadow(8.0, 24.0, -8.0, black(if t.dark { 0.6 } else { 0.14 }))),
        };
        surface = t.corner(surface, 14.0);

        if let Some(g) = glyph {
            let mut mark = icon(g, 14.0);
            if self.kind == ToastKind::Loading {
                mark = mark.looping(LoopSpec::rotation(1.0));
            }
            let (ink, fill) = match tone {
                Some(tone) => (tone, tone.alpha(0.12)),
                None => (c.muted_foreground, c.muted),
            };
            body = body.child(alert_chip(t, mark, ink, fill));
        }

        // The toast's name and description say the title and the line under it.
        let mut content = col().key("content").grow(1.0).shrink().min_w(0.0).gap(2.0).a11y_hidden().child(
            text(self.title.clone())
                .key("title")
                .font(medium(t.ty.sm).lh(19.25))
                .color(c.popover_foreground)
                .wrap()
                .w_full(),
        );
        if let Some(d) = self.description.clone() {
            content = content.child(
                text(d).key("description").font(t.ty.compact.lh(17.6)).color(c.muted_foreground).wrap().w_full(),
            );
        }
        body = body.child(content);
        if let Some(cancel) = self.cancel {
            body = body.child(cancel(t));
        }
        if let Some(action) = self.action {
            body = body.child(action(t));
        }
        surface = surface.child(body);
        if let Some(acts) = self.close.filter(|_| !behind) {
            let b = t
                .raised(
                    row().key("close").absolute(-8.0, -8.0).size(20.0, 20.0).center().radius(10.0),
                    Surface::Neutral,
                )
                .group_opacity(0.0, 1.0)
                // Tailwind's default transition: 150 ms on its in-out curve.
                .group_motion(css(150.0, ease::IN_OUT), css(150.0, ease::IN_OUT))
                .child(icon(&icons::X, 10.0).color(c.foreground));
            let b = t.focus_ring(t.raised_hover(b, Surface::Neutral));
            surface = surface
                .child(headless::Button::new(b).label(rune::labels::label(rune::Label::Close)).with_acts(acts).build());
        }

        let mut toast = if self.kind == ToastKind::Error {
            headless::Toast::alert(self.key)
        } else {
            headless::Toast::new(self.key)
        };
        toast = toast.label(self.title).description(self.description.unwrap_or_default()).content(surface);
        if let Some(hover) = self.hover {
            toast = hover(toast);
        }
        // In from the edge and out through it, fading both ways; every later change of place,
        // size, scale or opacity rides the same 400 ms curve. A toast that makes a bottom stack
        // taller (the first one, or one joining an open stack) is carried up by the stack's own
        // growth over that same curve, so it only fades in.
        let carried = self.from == Edge::Bottom && self.slot.is_some() && (count == 1 || expanded);
        let arrive = if carried { Transition::opacity() } else { Transition::move_edge(self.from) };
        let mut e = toast
            .build()
            .transition(Transition::asymmetric(
                arrive.combined(Transition::opacity()),
                Transition::move_edge(self.from).combined(Transition::opacity()),
            ))
            .transition_motion(MOVE, LEAVE)
            .frame_motion(MOVE)
            .offset_motion(MOVE)
            .scale_motion(MOVE)
            .opacity_motion(MOVE);
        if self.slot.is_some() {
            // The newest toast is drawn over the ones behind it wherever the region lists it.
            e = e.paint_order(-(index.min(i16::MAX as usize) as i16));
            if behind {
                let away = if self.from == Edge::Top { 1.0 } else { -1.0 };
                let k = index as f32;
                e = e
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .offset(0.0, away * PEEK * k)
                    .scale(1.0 - SHRINK * k);
            }
            if index >= VISIBLE {
                e = e.opacity(0.0).inert();
            }
        }
        e
    }
}

/// The landmark the toasts stack in, pinned to a corner of the window. Push what `build`
/// returns into the overlay layer.
#[must_use]
pub struct ToastRegion {
    toasts: Vec<El>,
    position: ToastPosition,
    offset: f32,
    hover: Option<ToastRegionHook>,
}

impl ToastRegion {
    /// An empty region at the bottom right, 24 points in from the window's edges.
    pub fn new() -> ToastRegion {
        ToastRegion { toasts: Vec::new(), position: ToastPosition::default(), offset: 24.0, hover: None }
    }

    pub fn position(mut self, position: ToastPosition) -> Self {
        self.position = position;
        self
    }

    /// Points between the region and the window's edges. 24 unless set.
    pub fn offset(mut self, points: f32) -> Self {
        if points.is_finite() && points >= 0.0 {
            self.offset = points;
        }
        self
    }

    /// Appends one built [`Toast`]. Add them oldest first: the newest sits nearest the edge the
    /// region is pinned to, at the bottom and at the top alike.
    pub fn toast(mut self, toast: El) -> Self {
        self.toasts.push(toast);
        self
    }

    /// Appends several built toasts.
    pub fn toasts(mut self, toasts: impl IntoIterator<Item = El>) -> Self {
        self.toasts.extend(toasts);
        self
    }

    /// Called as the pointer comes onto the stack and leaves it: feed it to [`toast_hover`], so
    /// no toast times out while it is being read.
    pub fn on_hover_change<S: 'static>(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        self.hover = Some(Box::new(move |region| region.on_hover_change(f)));
        self
    }

    pub fn build(self, _t: &Theme) -> El {
        // An anchor spans the window's height at the region's side and never changes, and the
        // region sits at its head or foot. The region's own box grows and shrinks on the toasts'
        // curve, so a toast that keeps its place on screen keeps it exactly while the stack
        // opens, closes or gains a toast.
        let o = Some(self.offset);
        let top = matches!(self.position, ToastPosition::TopLeft | ToastPosition::TopCenter | ToastPosition::TopRight);
        let (left, right) = match self.position {
            ToastPosition::TopLeft | ToastPosition::BottomLeft => (o, None),
            ToastPosition::TopCenter | ToastPosition::BottomCenter => (Some(0.0), Some(0.0)),
            ToastPosition::TopRight | ToastPosition::BottomRight => (None, o),
        };
        // Oldest first puts the newest at the foot of the column; a region at the top of the
        // window wants it at the head.
        let mut toasts = self.toasts;
        if top {
            toasts.reverse();
        }
        // An empty region has no width, and at the right it grows leftwards: toasts hold to its
        // right edge, which stays put, so they never slide in sideways.
        if matches!(self.position, ToastPosition::TopRight | ToastPosition::BottomRight) {
            toasts = toasts.into_iter().map(El::ride_trailing).collect();
        }
        // Inside the anchor the region hugs the corner it is named for.
        let (near, far) = if top { (Some(0.0), None) } else { (None, Some(0.0)) };
        let (start, end) = match self.position {
            ToastPosition::TopLeft | ToastPosition::BottomLeft => (Some(0.0), None),
            ToastPosition::TopCenter | ToastPosition::BottomCenter => (Some(0.0), Some(0.0)),
            ToastPosition::TopRight | ToastPosition::BottomRight => (None, Some(0.0)),
        };
        let mut region = headless::ToastRegion::new().pin(start, near, end, far).gap(PEEK).toasts(toasts);
        if let Some(hover) = self.hover {
            region = hover(region);
        }
        let region = region.build().frame_motion(MOVE);
        let region = match self.position {
            ToastPosition::TopCenter | ToastPosition::BottomCenter => region.items_center(),
            _ => region,
        };
        rune::el().key("toast-anchor").pin(left, o, right, o).child(region)
    }
}

impl Default for ToastRegion {
    fn default() -> Self {
        ToastRegion::new()
    }
}

fn apply<O>(stack: &mut ToastStack<O>, event: ToastEvent<O>, tx: &mut Tx) -> bool {
    let mut closed = false;
    for effect in stack.step(event) {
        match effect {
            ToastEffect::WakeAt(due) => tx.wake_at(due),
            ToastEffect::Closed(_) => closed = true,
            ToastEffect::Pulse(_) => {}
        }
    }
    closed
}

/// Shows a toast and arms its timer: it closes itself after `secs`, or stays until dismissed
/// with `None`. A toast shown again under the same `key` while it is in front updates in place.
pub fn toast_show<O>(stack: &mut ToastStack<O>, key: impl Into<String>, options: O, secs: Option<f64>, tx: &mut Tx) {
    let now = tx.clock();
    apply(stack, ToastEvent::Shown { key: key.into(), options, secs, now }, tx);
}

/// Closes the toast with this id, or every toast with `None`.
pub fn toast_dismiss<O>(stack: &mut ToastStack<O>, id: Option<u64>, tx: &mut Tx) {
    let now = tx.clock();
    apply(stack, ToastEvent::Dismissed { id, now }, tx);
}

/// Tells the stack the pointer came onto it (`true`) or left (`false`): timers wait while it
/// is over the stack.
pub fn toast_hover<O>(stack: &mut ToastStack<O>, over: bool, tx: &mut Tx) {
    let now = tx.clock();
    apply(stack, if over { ToastEvent::PointerOver { now } } else { ToastEvent::PointerLeft { now } }, tx);
}

/// Closes the toasts whose time is up. Call it from the app's `poll` with the clock it is
/// given, and return its answer: `true` when a toast closed and the view must run again.
pub fn toast_tick<O>(stack: &mut ToastStack<O>, now: f64, tx: &mut Tx) -> bool {
    match stack.next_due() {
        Some(due) if due <= now => apply(stack, ToastEvent::Tick { now }, tx),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime, el};

    #[derive(Default)]
    struct App {
        stack: ToastStack<ToastKind>,
        undone: bool,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        let mut region =
            ToastRegion::new().on_hover_change(|s: &mut App, over, tx| toast_hover(&mut s.stack, over, tx));
        for entry in s.stack.entries() {
            let id = entry.id;
            region = region.toast(
                Toast::new(format!("toast-{id}"), entry.key.clone())
                    .kind(entry.options)
                    .action("Undo", move |s: &mut App, tx| {
                        s.undone = true;
                        toast_dismiss(&mut s.stack, Some(id), tx);
                    })
                    .build(&t),
            );
        }
        crate::root(el().key("page"), [region.build(&t)])
    }

    fn settle(rt: &mut Runtime<App>) {
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
    }

    #[test]
    fn a_toast_shows_is_announced_and_its_action_dismisses_it() {
        let mut rt = Runtime::new(App::default(), view, (640.0, 400.0), Env::new(false, 2.0));
        rt.frame(0.0);
        rt.update(|s, tx| toast_show(&mut s.stack, "Changelog published", ToastKind::Success, None, tx));
        settle(&mut rt);
        assert!(rt.find("toast-1").is_some(), "the toast is drawn");
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Changelog published") && tree.contains("Notifications"), "{tree}");

        let (x, y) = rt.find("toast-1/action").expect("the action is drawn");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(&mut rt);
        assert!(rt.state.undone);
        assert!(rt.state.stack.entries().is_empty());
        assert!(rt.find("toast-1").is_none(), "the toast left the tree");
    }

    fn stacked_view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        let mut region =
            ToastRegion::new().on_hover_change(|s: &mut App, over, tx| toast_hover(&mut s.stack, over, tx));
        for entry in s.stack.entries() {
            let id = entry.id;
            region = region.toast(
                Toast::new(format!("toast-{id}"), entry.key.clone())
                    .kind(entry.options)
                    .stacked_in(&s.stack, id)
                    .build(&t),
            );
        }
        crate::root(el().key("page"), [region.build(&t)])
    }

    /// Advances to `at` seconds in 1 ms steps.
    fn run_to(rt: &mut Runtime<App>, elapsed: &mut f64, at: f64) {
        while *elapsed + 1e-9 < at {
            rt.frame(0.001);
            *elapsed += 0.001;
        }
    }

    #[test]
    fn a_toast_arrives_from_below_on_sonners_curve_and_leaves_in_half_the_time() {
        let mut rt = Runtime::new(App::default(), stacked_view, (640.0, 400.0), Env::new(false, 2.0));
        rt.frame(0.0);
        rt.update(|s, tx| toast_show(&mut s.stack, "Changelog published", ToastKind::Success, None, tx));
        rt.frame(0.0);
        let mut elapsed = 0.0;
        // Sonner: translateY(100%) to 0 and opacity 0 to 1 over 400 ms on `ease`.
        let mut seen = Vec::new();
        for at in [0.1, 0.2, 0.3, 0.4] {
            run_to(&mut rt, &mut elapsed, at);
            let (rect, opacity) = rt.presented("toast-1").expect("the toast is drawn");
            seen.push((rect[1], rect[3], opacity));
        }
        let (rest, height) = (seen[3].0, seen[3].1);
        assert!((seen[3].2 - 1.0).abs() < 0.01, "it lands fully shown: {seen:?}");
        assert!((rest + height - (400.0 - 24.0)).abs() < 0.5, "24 points above the window's foot: {seen:?}");
        for ((y, _, opacity), eased) in seen.iter().zip([0.4085, 0.8024, 0.9605]) {
            let travelled = 1.0 - (y - rest) / height;
            assert!((travelled - eased).abs() < 0.03, "travel {travelled} against ease {eased}: {seen:?}");
            assert!((opacity - eased).abs() < 0.03, "opacity {opacity} against ease {eased}: {seen:?}");
        }

        rt.update(|s, tx| toast_dismiss(&mut s.stack, None, tx));
        rt.frame(0.0);
        let mut elapsed = 0.0;
        run_to(&mut rt, &mut elapsed, 0.1);
        let (rect, opacity) = rt.presented("toast-1").expect("it is still leaving after 100 ms");
        assert!(rect[1] > rest + 1.0 && opacity < 0.95 && opacity > 0.05, "half way out: {rect:?} at {opacity}");
        run_to(&mut rt, &mut elapsed, 0.26);
        assert!(rt.presented("toast-1").is_none(), "gone 200 ms after it was dismissed");
    }

    #[test]
    fn a_collapsed_stack_tucks_older_toasts_behind_the_front_one_and_opens_under_the_pointer() {
        let mut rt = Runtime::new(App::default(), stacked_view, (640.0, 400.0), Env::new(false, 2.0));
        rt.frame(0.0);
        for (title, kind) in
            [("Saved", ToastKind::Default), ("Published", ToastKind::Success), ("Failed", ToastKind::Error)]
        {
            rt.update(move |s, tx| toast_show(&mut s.stack, title, kind, None, tx));
            settle(&mut rt);
        }
        let front = rt.presented("toast-3").expect("front").0;
        let second = rt.presented("toast-2").expect("second").0;
        let third = rt.presented("toast-1").expect("third").0;
        // Sonner: scale(0.95) about the centre and 8 points up, at the front toast's height.
        assert!((second[2] - front[2] * 0.95).abs() < 0.5, "a twentieth narrower: {second:?} vs {front:?}");
        assert!((second[3] - front[3] * 0.95).abs() < 0.5, "at the front toast's height, scaled: {second:?}");
        let centre = |r: [f32; 4]| r[1] + r[3] / 2.0;
        assert!((centre(front) - centre(second) - 8.0).abs() < 0.5, "8 points up: {second:?} vs {front:?}");
        assert!((centre(front) - centre(third) - 16.0).abs() < 0.5 && (third[2] - front[2] * 0.9).abs() < 0.5);
        let hidden = rt.presented("toast-2/content").expect("content").1;
        assert!(hidden < 0.01, "contents behind the front one are hidden: {hidden}");

        // The pointer on the stack opens it: every toast at its own height, 8 points apart.
        let (x, y) = rt.find("toast-3").expect("front");
        rt.pointer_move(x, y);
        let mut elapsed = 0.0;
        rt.frame(0.0);
        assert!(rt.state.stack.stack().expanded());
        run_to(&mut rt, &mut elapsed, 0.2);
        let mid = rt.presented("toast-2").expect("second").0;
        let held = rt.presented("toast-3").expect("front").0;
        assert!((held[1] - front[1]).abs() < 0.5, "the front toast holds still while the stack opens: {held:?}");
        run_to(&mut rt, &mut elapsed, 0.45);
        let open = rt.presented("toast-2").expect("second").0;
        let front = rt.presented("toast-3").expect("front").0;
        assert!((open[2] - front[2]).abs() < 0.5, "full width when open: {open:?}");
        assert!((front[1] - (open[1] + open[3]) - 8.0).abs() < 0.5, "8 points above the front toast: {open:?}");
        // Half way through the 400 ms `ease` move it has covered 80% of the distance.
        let travelled = (centre(second) - centre(mid)) / (centre(second) - centre(open));
        assert!((travelled - 0.8024).abs() < 0.04, "the move follows the curve: {travelled}");
        assert!(rt.presented("toast-2/content").expect("content").1 > 0.99, "contents show when open");
    }

    #[test]
    fn a_timed_toast_closes_itself_but_waits_while_the_pointer_is_on_the_stack() {
        let mut stack: ToastStack<ToastKind> = ToastStack::default();
        let mut tx = Tx::default();
        toast_show(&mut stack, "Saved", ToastKind::Default, Some(4.0), &mut tx);
        assert_eq!(stack.next_due(), Some(4.0));
        assert!(!toast_tick(&mut stack, 2.0, &mut tx), "nothing is due yet");

        toast_hover(&mut stack, true, &mut tx);
        assert_eq!(stack.next_due(), None, "the timer waits while the pointer is over the stack");
        toast_hover(&mut stack, false, &mut tx);
        let due = stack.next_due().expect("the timer runs again");
        assert!(toast_tick(&mut stack, due, &mut tx), "the toast closes when its time is up");
        assert!(stack.entries().is_empty());
    }
}
