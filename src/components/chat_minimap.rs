//! Chat Minimap: a rail of short lines that maps a conversation, one line per turn. The line
//! under the pointer grows, its neighbours grow a little less, and a card previews the turn.

use std::rc::Rc;

use rune::{
    Align, Color, Easing, El, Side, StateAccess, TextStyle, Transition, Tx, TxHandler, Vec2, col, el, icon, row, text,
};
use rune_headless as headless;

use crate::icons;
use crate::theme::{Theme, css, ease, medium, shadow};

/// Which side of the thread the rail sits on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChatMinimapSide {
    /// On the thread's left edge: lines start at the left and the preview opens to the right.
    #[default]
    Right,
    /// On the thread's right edge: lines end at the right and the preview opens to the left.
    Left,
}

/// One turn of the conversation.
#[derive(Clone, Debug)]
pub struct ChatMinimapTurn {
    id: String,
    title: String,
    description: Option<String>,
}

impl ChatMinimapTurn {
    /// A turn with a stable `id` and the `title` its preview card and its line's name show.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> ChatMinimapTurn {
        ChatMinimapTurn { id: id.into(), title: title.into(), description: None }
    }

    /// The preview card's text, cut after two lines.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

type HoverHandler = Rc<dyn Fn(StateAccess<'_>, usize, bool, &mut Tx)>;
type SelectHandler = Rc<dyn Fn(StateAccess<'_>, usize, &mut Tx)>;

/// The rail. The app keeps which turns are in view and which line the pointer is on:
///
/// ```
/// use notra_ui::{ChatMinimap, ChatMinimapTurn, Theme};
///
/// struct App { active: usize, hovered: Option<usize> }
///
/// fn rail(s: &App, t: &Theme, layer: &mut Vec<rune::El>) -> rune::El {
///     let turns = (0..8).map(|i| ChatMinimapTurn::new(format!("turn-{i}"), format!("Turn {i}")));
///     ChatMinimap::new("map", turns)
///         .active(s.active)
///         .hovered(s.hovered)
///         .on_hover(|s: &mut App, i, over| {
///             if over { s.hovered = Some(i) } else if s.hovered == Some(i) { s.hovered = None }
///         })
///         .on_select(|s: &mut App, i, _| s.active = i)
///         .build(t, layer)
/// }
/// ```
#[must_use]
pub struct ChatMinimap {
    key: String,
    turns: Vec<ChatMinimapTurn>,
    active: Vec<usize>,
    hovered: Option<usize>,
    side: ChatMinimapSide,
    nav: bool,
    on_hover: Option<HoverHandler>,
    on_select: Option<SelectHandler>,
}

impl ChatMinimap {
    /// A rail keyed `key` with one line per turn.
    pub fn new(key: impl Into<String>, turns: impl IntoIterator<Item = ChatMinimapTurn>) -> ChatMinimap {
        ChatMinimap {
            key: key.into(),
            turns: turns.into_iter().collect(),
            active: Vec::new(),
            hovered: None,
            side: ChatMinimapSide::Right,
            nav: false,
            on_hover: None,
            on_select: None,
        }
    }

    /// The turn that is current, by index.
    pub fn active(mut self, index: usize) -> Self {
        self.active = vec![index];
        self
    }

    /// Every turn in view, by index: a scroll spy lights them all.
    pub fn active_many(mut self, indexes: impl IntoIterator<Item = usize>) -> Self {
        self.active = indexes.into_iter().collect();
        self
    }

    /// The line the pointer is on, from the app's state. It grows and its preview card opens.
    pub fn hovered(mut self, index: Option<usize>) -> Self {
        self.hovered = index;
        self
    }

    pub fn side(mut self, side: ChatMinimapSide) -> Self {
        self.side = side;
        self
    }

    /// Show previous and next buttons at the rail's ends. They stay hidden until the pointer or
    /// the keyboard reaches them, and step from the first active turn through `on_select`.
    pub fn nav(mut self, nav: bool) -> Self {
        self.nav = nav;
        self
    }

    /// Called with a line's index when the pointer arrives on it (`true`) or leaves it (`false`).
    /// Set the hovered index on arrival, and clear it on leave only if it is still that index:
    /// the pointer reaches the next line before it is reported gone from the last.
    pub fn on_hover<S: 'static>(mut self, f: impl Fn(&mut S, usize, bool) + 'static) -> Self {
        self.on_hover = Some(Rc::new(move |s, i, over, _| {
            if let Some(s) = s.cast::<S>() {
                f(s, i, over);
            }
        }));
        self
    }

    /// Called with a turn's index when its line is pressed: scroll the thread to it
    /// (`tx.scroll_into_view(..)`).
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        self.on_select = Some(Rc::new(move |s, i, tx| {
            if let Some(s) = s.cast::<S>() {
                f(s, i, tx);
            }
        }));
        self
    }

    /// The key of the line at `index` in a rail keyed `key`.
    pub fn item_key(key: &str, id: &str) -> String {
        format!("{key}-item-{id}")
    }

    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.c;
        let left = self.side == ChatMinimapSide::Left;
        let count = self.turns.len();
        let first_active = self.active.iter().copied().min();
        let mut rail = col().key(self.key.clone()).role("navigation").label("Conversation turns");
        rail = if left { rail.items_end() } else { rail.items_start() };

        if self.nav {
            let target = first_active.map_or(0, |i| i.saturating_sub(1));
            rail = rail.child(self.nav_button(t, "previous", "Previous turn", first_active != Some(0), target));
        }
        for (i, turn) in self.turns.iter().enumerate() {
            let active = self.active.contains(&i);
            // The hovered line is longest and the two on each side fall off. Only the hovered
            // and the active lines take the foreground colour; the neighbours grow and stay muted.
            let distance = self.hovered.map(|h| h.abs_diff(i));
            let width: f32 = match distance {
                Some(0) => 24.0,
                Some(1) => 20.0,
                Some(2) => 16.0,
                _ => 12.0,
            };
            let ink = if active || distance == Some(0) { c.foreground } else { c.muted_foreground.alpha(0.4) };
            // Notra: `transition-[width] duration-200 ease-out` on the line and `transition-colors`
            // (150 ms) on the button that colours it.
            let line = el()
                .key("line")
                .size(width, 2.0)
                .fill(ink)
                .motion(t.motion.fast)
                .frame_motion(css(200.0, ease::OUT))
                .a11y_hidden();
            let item_key = Self::item_key(&self.key, &turn.id);
            let mut item = row().key(item_key.clone()).size(32.0, 8.0).px(4.0).center_y();
            item = if left { item.justify_end() } else { item };
            item = item.child(line).focus_ring(2.0, 0.0, c.ring.alpha(0.5));
            if let Some(h) = &self.on_hover {
                let h = h.clone();
                // The lines answer the pointer at once, as CSS `:hover` does; only the preview
                // card waits (see `preview_card`).
                item =
                    item.on_hover_change_handler(rune::BoolHandler::from_erased(move |s, over, tx| h(s, i, over, tx)));
            }
            let mut button = headless::Button::new(item).label(turn.title.clone()).pressed(active);
            if let Some(d) = &turn.description {
                button = button.description(d.clone());
            }
            if let Some(f) = &self.on_select {
                let f = f.clone();
                button = button.on_press(TxHandler::from_erased(move |s, tx| f(s, i, tx)));
            }
            let built = button.build();
            rail = rail.child(if active { built.current(rune::Current::True) } else { built });

            if self.hovered == Some(i) {
                layer.push(preview_card(t, &self.key, turn, left).anchored(
                    item_key,
                    if left { Side::Left } else { Side::Right },
                    Align::Center,
                    8.0,
                ));
            }
        }
        if self.nav {
            let target = first_active.map_or(0, |i| (i + 1).min(count.saturating_sub(1)));
            let more = first_active.is_some_and(|i| i + 1 < count) || (first_active.is_none() && count > 0);
            rail = rail.child(self.nav_button(t, "next", "Next turn", more, target));
        }
        rail
    }

    fn nav_button(&self, t: &Theme, which: &str, label: &str, enabled: bool, target: usize) -> El {
        let c = &t.c;
        let glyph = if which == "previous" { &icons::CHEVRON_SHALLOW_UP } else { &icons::CHEVRON_SHALLOW_DOWN };
        let mut e = row().key(format!("{}-{which}", self.key)).size(32.0, 20.0).px(4.0).center_y();
        if self.side == ChatMinimapSide::Left {
            e = e.justify_end();
        }
        // Hidden until the pointer or keyboard focus is on it.
        let e = e
            .child(
                icon(glyph, 10.0)
                    .color(c.muted_foreground)
                    .group_opacity(0.0, 1.0)
                    // `transition-opacity duration-150`.
                    .group_motion(css(150.0, ease::IN_OUT), css(150.0, ease::IN_OUT))
                    .a11y_hidden(),
            )
            .hover_group()
            .help(label.to_owned())
            .focus_ring(2.0, 0.0, c.ring.alpha(0.5));
        let mut button = headless::Button::new(e).label(label).disabled(!enabled);
        if let Some(f) = &self.on_select {
            let f = f.clone();
            button = button.on_press(TxHandler::from_erased(move |s, tx| f(s, target, tx)));
        }
        button.build()
    }
}

/// Seconds the pointer rests on a line before its card opens, and stays open after it leaves.
const HOVER_OPEN_DELAY: f32 = 0.08;
const HOVER_CLOSE_DELAY: f32 = 0.1;
/// The card's enter and exit animation, in milliseconds.
const OPEN_MS: f32 = 100.0;

/// The card that previews the hovered turn.
///
/// It opens 80 ms after the pointer rests on a line and stays 100 ms after it leaves, so sweeping
/// along the rail keeps one card that moves, as Notra's shared hover card does. It arrives in
/// 100 ms on CSS `ease`: a fade, a zoom from 95% about the edge nearest the rail and an 8 point
/// slide away from the rail. It leaves with the fade and the zoom only.
fn preview_card(t: &Theme, key: &str, turn: &ChatMinimapTurn, left: bool) -> El {
    let c = &t.c;
    let origin = if left { Vec2::new(1.0, 0.5) } else { Vec2::new(0.0, 0.5) };
    let zoom = Transition::scale_anchor(0.95, origin);
    let arrive = zoom.combined(Transition::offset(if left { 8.0 } else { -8.0 }, 0.0));
    let ease_css = css(OPEN_MS, Easing::EASE);
    let mut card = col()
        .key(format!("{key}-card"))
        .w(256.0)
        .padding(12.0)
        .gap(2.0)
        .radius(12.0)
        .fill(c.popover)
        .border(1.0, t.ink(0.1))
        .box_shadow(shadow(10.0, 15.0, -3.0, Color::BLACK.alpha(if t.dark { 0.5 } else { 0.1 })))
        .box_shadow(shadow(4.0, 6.0, -4.0, Color::BLACK.alpha(if t.dark { 0.4 } else { 0.1 })))
        .transition(Transition::asymmetric(arrive, zoom))
        .transition_motion(ease_css, ease_css)
        .enter_delay(HOVER_OPEN_DELAY)
        .exit_delay(HOVER_CLOSE_DELAY)
        .frame_motion(rune::Anim::INSTANT)
        .inert()
        .a11y_hidden()
        .child(text(turn.title.clone()).key("card-title").font(medium(t.ty.sm)).color(c.popover_foreground).truncate());
    if let Some(d) = &turn.description {
        card = card.child(
            text(d.clone())
                .key("card-description")
                .font(TextStyle { line_height: 19.5, ..t.ty.xs })
                .color(c.muted_foreground)
                .max_lines(2)
                .w_full(),
        );
    }
    card
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    #[derive(Default)]
    struct App {
        active: usize,
        hovered: Option<usize>,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        let mut layer = Vec::new();
        let turns = (0..6)
            .map(|i| ChatMinimapTurn::new(format!("t{i}"), format!("Turn {i}")).description(format!("About {i}")));
        let rail = ChatMinimap::new("map", turns)
            .active(s.active)
            .hovered(s.hovered)
            .nav(true)
            .on_hover(|s: &mut App, i, over| {
                if over {
                    s.hovered = Some(i);
                } else if s.hovered == Some(i) {
                    s.hovered = None;
                }
            })
            .on_select(|s: &mut App, i, _| s.active = i)
            .build(&t, &mut layer);
        headless::root(col().padding(40.0).child(rail), layer)
    }

    fn settle(rt: &mut Runtime<App>) {
        for _ in 0..30 {
            rt.frame(1.0 / 60.0);
        }
    }

    #[test]
    fn pressing_a_line_selects_its_turn() {
        let mut rt = Runtime::new(App::default(), view, (400.0, 240.0), Env::new(false, 2.0));
        rt.frame(0.0);
        let (x, y) = rt.find("map-item-t3").expect("the line is drawn");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(&mut rt);
        assert_eq!(rt.state.active, 3);
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Turn 3") && tree.contains("Conversation turns"));
    }

    #[test]
    fn hovering_a_line_opens_its_preview_and_grows_it() {
        let mut rt = Runtime::new(App::default(), view, (400.0, 240.0), Env::new(false, 2.0));
        rt.frame(0.0);
        let (x, y) = rt.find("map-item-t2").unwrap();
        rt.pointer_move(x, y);
        settle(&mut rt);
        assert_eq!(rt.state.hovered, Some(2));
        assert!(rt.find("map-card").is_some(), "the preview card is mounted");
        rt.pointer_move(390.0, 230.0);
        settle(&mut rt);
        assert_eq!(rt.state.hovered, None);
    }

    #[test]
    fn next_steps_from_the_active_turn() {
        let mut rt = Runtime::new(App::default(), view, (400.0, 240.0), Env::new(false, 2.0));
        rt.frame(0.0);
        let (x, y) = rt.find("map-next").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(&mut rt);
        assert_eq!(rt.state.active, 1);
    }

    #[test]
    fn a_hovered_line_grows_at_once_on_notras_200_ms_curve_and_its_card_waits() {
        let mut rt = Runtime::new(App::default(), view, (400.0, 240.0), Env::new(false, 2.0));
        rt.frame(0.0);
        let width = |rt: &Runtime<App>, id: &str| rt.presented(&format!("map-item-{id}/line")).expect("drawn").0[2];
        assert!((width(&rt, "t3") - 12.0).abs() < 0.01);
        let (x, y) = rt.find("map-item-t3").expect("the line is drawn");
        rt.pointer_move(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.hovered, Some(3), "the line answers the pointer without a delay");
        let mut widths = Vec::new();
        let mut card = Vec::new();
        for _ in 0..20 {
            rt.frame(1.0 / 60.0);
            widths.push(width(&rt, "t3"));
            card.push(rt.presented("map-card").map_or(0.0, |p| p.1));
        }
        for (frame, ms) in [(3, 50.0_f32), (6, 100.0)] {
            let got = (widths[frame - 1] - 12.0) / 12.0;
            let want = ease::OUT.eval(ms / 200.0);
            assert!((got - want).abs() < 0.04, "{ms} ms in the line is {got} grown, Notra is {want}; {widths:?}");
        }
        assert!((widths[12] - 24.0).abs() < 0.01, "24 points at 200 ms");
        assert!(
            (width(&rt, "t2") - 20.0).abs() < 0.01 && (width(&rt, "t1") - 16.0).abs() < 0.01,
            "neighbours fall off"
        );
        assert!(card[3] < 0.01, "the card holds for 80 ms: {card:?}");
        assert!(card[12] > 0.99, "then arrives within 100 ms: {card:?}");
    }
}
