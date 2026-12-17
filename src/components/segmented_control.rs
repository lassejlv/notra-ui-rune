//! Segmented Control: a pill-shaped switch between a few views or modes of the same content,
//! with a raised thumb that slides to the active option.

use rune::{Cursor, El, GridTrack, Spring, Tx, el, row, text};
use rune_headless as headless;

use crate::theme::{Theme, black, css, ease, in_out_spring, shadow};

/// How large a [`SegmentedControl`] draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SegmentedControlSize {
    /// Options 40 points tall in 16 point text, as on Notra's pricing page.
    #[default]
    Default,
    /// Options 28 points tall in 14 point text, so the control is as tall as a default button.
    Sm,
}

type Wire = Box<dyn FnOnce(headless::Segmented) -> headless::Segmented>;

/// A segmented control. The app owns the value: pass the active id and store the new one in
/// `on_select`.
/// A pill-shaped control for switching between a small set of views or modes.
///
/// ```
/// use notra_ui::{SegmentedControl, Theme};
///
/// let t = Theme::notra(false);
/// let _el = SegmentedControl::new("filter")
///     .option("all", "All")
///     .option("open", "Open")
///     .selected("all")
///     .build(&t);
/// ```
#[must_use]
pub struct SegmentedControl {
    key: String,
    label: Option<String>,
    options: Vec<(String, String)>,
    selected: Option<String>,
    size: SegmentedControlSize,
    disabled: bool,
    wire: Option<Wire>,
}

impl SegmentedControl {
    /// A control keyed `key`. Its options are keyed `item-<id>` and its thumb `thumb`.
    pub fn new(key: impl Into<String>) -> SegmentedControl {
        SegmentedControl {
            key: key.into(),
            label: None,
            options: Vec::new(),
            selected: None,
            size: SegmentedControlSize::Default,
            disabled: false,
            wire: None,
        }
    }

    /// Names the group for assistive technology.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Adds an option with a stable `id` and the `label` it shows.
    pub fn option(mut self, id: impl Into<String>, label: impl Into<String>) -> Self {
        self.options.push((id.into(), label.into()));
        self
    }

    /// The id of the active option.
    pub fn selected(mut self, id: &str) -> Self {
        self.selected = Some(id.to_owned());
        self
    }

    /// The size of the options.
    pub fn size(mut self, size: SegmentedControlSize) -> Self {
        self.size = size;
        self
    }

    /// Dim the control and ignore input.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called with the id of the option the user picked.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.wire = Some(Box::new(move |g| g.on_select(move |s: &mut S, _, id| f(s, id))));
        self
    }

    /// [`Self::on_select`] with the change's [`Tx`].
    pub fn on_select_tx<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.wire = Some(Box::new(move |g| g.on_select_tx(move |s: &mut S, _, id, tx| f(s, id, tx))));
        self
    }

    /// Builds the control: a group of toggle buttons, each reporting whether it is pressed.
    pub fn build(self, t: &Theme) -> El {
        let c = &t.c;
        let (h, px, font) = match self.size {
            SegmentedControlSize::Default => (40.0, 20.0, t.ty.base.tracking(-0.16)),
            SegmentedControlSize::Sm => (28.0, 14.0, t.ty.sm),
        };
        let selected = self.selected.as_deref().and_then(|id| self.options.iter().position(|(o, _)| o == id));
        let tracks = vec![GridTrack::auto(); self.options.len().max(1)];

        // One column per option, as wide as its label; the thumb shares the active option's cell.
        let mut track = row()
            .grid_columns(&tracks)
            .gap(4.0)
            .padding(4.0)
            .radius(h / 2.0 + 4.0)
            .fill(c.foreground.alpha(if t.dark { 0.06 } else { 0.05 }));
        if let Some(i) = selected {
            let mut thumb = el().key("thumb").grid_place(i, 1, 0, 1).h(h).radius(h / 2.0).a11y_hidden();
            thumb = if t.dark {
                thumb.fill(c.foreground.alpha(0.15))
            } else {
                thumb.fill(c.background).box_shadow(shadow(1.0, 2.0, 0.0, black(0.08))).box_shadow(shadow(
                    0.0,
                    0.0,
                    1.0,
                    black(0.06),
                ))
            };
            // Notra's thumb is a Motion spring, `{ duration: 0.4, bounce: 0.15 }`. Motion solves
            // that for a stiffness of 471.8 and a damping of 36.9: it overshoots by 0.6% and has
            // all but landed after a quarter of a second.
            track = track.child(thumb.frame_motion(Spring::from_stiffness_damping(471.8, 36.93, 1.0)));
        }
        if self.disabled {
            track = track.opacity(0.5);
        }

        let mut group = headless::Segmented::new(self.key).as_toggle().container(track).disabled(self.disabled);
        if let Some(i) = selected {
            group = group.selected(i);
        }
        if let Some(l) = self.label {
            group = group.label(l);
        }
        for (i, (id, label)) in self.options.into_iter().enumerate() {
            let on = selected == Some(i);
            let mut ink = text(label.clone())
                .key("label")
                .font(font)
                .color(if on { c.foreground } else { c.foreground.alpha(if t.dark { 0.6 } else { 0.65 }) })
                .motion(in_out_spring(200.0))
                .a11y_hidden();
            if !on && !self.disabled {
                ink = ink.group_color(c.foreground);
            }
            let mut option = row()
                .key(format!("item-{id}"))
                .grid_place(i, 1, 0, 1)
                .h(h)
                .px(px)
                .center()
                .radius(h / 2.0)
                .hover_group_pointer()
                .hover_motion(css(200.0, ease::IN_OUT), css(200.0, ease::IN_OUT))
                .focus_ring(3.0, 0.0, c.ring)
                .child(ink);
            if !self.disabled {
                option = option.cursor(Cursor::Pointer);
            }
            group = group.item(headless::SegmentedItem::new(id, label).visual(option));
        }
        if let Some(wire) = self.wire {
            group = wire(group);
        }
        group.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Key, KeyEvent, Mods, Runtime, col};

    struct App {
        billing: String,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        col().padding(20.0).child(
            SegmentedControl::new("billing")
                .label("Billing period")
                .option("monthly", "Monthly")
                .option("yearly", "Yearly")
                .selected(&s.billing)
                .on_select(|s: &mut App, id| s.billing = id.to_owned())
                .build(&t),
        )
    }

    fn runtime() -> Runtime<App> {
        let mut rt = Runtime::new(App { billing: "monthly".into() }, view, (360.0, 120.0), Env::new(false, 2.0));
        rt.frame(0.0);
        rt
    }

    fn settle(rt: &mut Runtime<App>) {
        for _ in 0..90 {
            rt.frame(1.0 / 60.0);
        }
    }

    #[test]
    fn the_thumb_rides_motions_spring() {
        let mut rt = runtime();
        let x = |rt: &Runtime<App>, key: &str| rt.presented(key).unwrap().0[0];
        let (from, to) = (x(&rt, "item-monthly"), x(&rt, "item-yearly"));
        let (px, py) = rt.find("item-yearly").unwrap();
        rt.pointer_down(px, py);
        rt.pointer_up(px, py);
        let mut peak = 0.0_f32;
        let mut at = Vec::new();
        for _ in 0..36 {
            rt.frame(1.0 / 60.0);
            let p = (x(&rt, "thumb") - from) / (to - from);
            peak = peak.max(p);
            at.push(p);
        }
        // Motion's `{ type: "spring", duration: 0.4, bounce: 0.15 }`, measured on the live site:
        // 70% of the way at 100 ms, 98.6% at 200 ms, 0.6% past the end at 275 ms.
        assert!((at[5] - 0.703).abs() < 0.02, "at 100 ms the thumb is {} of the way", at[5]);
        assert!((at[11] - 0.986).abs() < 0.01, "at 200 ms the thumb is {} of the way", at[11]);
        assert!(peak > 1.003 && peak < 1.01, "it overshoots a little, as Motion's spring does: {peak}");
    }

    #[test]
    fn a_press_selects_the_option_and_the_thumb_slides_under_it() {
        let mut rt = runtime();
        let rect = |rt: &Runtime<App>, key: &str| rt.presented(key).unwrap_or_else(|| panic!("no {key}")).0;
        assert_eq!(rect(&rt, "thumb"), rect(&rt, "item-monthly"), "the thumb fills the active option's cell");
        let (x, y) = rt.find("item-yearly").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..4 {
            rt.frame(1.0 / 60.0);
        }
        assert_eq!(rt.state.billing, "yearly");
        let mid = rect(&rt, "thumb")[0];
        assert!(mid > rect(&rt, "item-monthly")[0] && mid < rect(&rt, "item-yearly")[0], "the thumb travels: {mid}");
        settle(&mut rt);
        let (thumb, yearly) = (rect(&rt, "thumb"), rect(&rt, "item-yearly"));
        for i in 0..4 {
            assert!((thumb[i] - yearly[i]).abs() < 0.01, "the thumb lands on the option: {thumb:?} vs {yearly:?}");
        }
    }

    #[test]
    fn the_keyboard_picks_an_option_and_the_tree_names_the_group() {
        let mut rt = runtime();
        rt.update(|_, tx| tx.focus("item-yearly", true));
        rt.frame(0.0);
        rt.key(KeyEvent { key: Key::Text(" ".into()), mods: Mods::default() });
        settle(&mut rt);
        assert_eq!(rt.state.billing, "yearly");
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Billing period") && tree.contains("Yearly"), "{tree}");
    }
}
