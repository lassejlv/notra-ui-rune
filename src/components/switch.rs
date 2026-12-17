//! Switch: a setting that applies as soon as it changes. Off, a raised thumb sits on a recessed
//! track; on, the track fills with the Depth surface of the primary button and the thumb slides across.

use rune::{Color, Cursor, El, Tx, el, row};
use rune_headless::{self as headless, Acts};

use super::checkbox::choice_text;
use crate::theme::{Finish, Surface, Theme, black, css, ease, inset, mix, out_spring, shadow};

/// How large a [`Switch`] draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SwitchSize {
    /// 32 by 18 points.
    #[default]
    Default,
    /// 24 by 14 points, for dense lists and tables.
    Sm,
}

impl SwitchSize {
    /// The track's width and height.
    pub fn track(self) -> (f32, f32) {
        match self {
            SwitchSize::Default => (32.0, 18.0),
            SwitchSize::Sm => (24.0, 14.0),
        }
    }
}

/// A switch. The app owns the state: pass `checked` and flip it in `on_toggle`.
/// An immediate on/off toggle switch.
///
/// ```
/// use notra_ui::{Switch, Theme};
///
/// let t = Theme::notra(false);
/// let _el = Switch::new(true).label("Autopilot").build(&t);
/// ```
#[must_use]
pub struct Switch {
    checked: bool,
    size: SwitchSize,
    label: Option<String>,
    description: Option<String>,
    trailing: bool,
    disabled: bool,
    invalid: bool,
    acts: Acts,
}

impl Switch {
    /// A switch in state `checked`.
    pub fn new(checked: bool) -> Switch {
        Switch {
            checked,
            size: SwitchSize::Default,
            label: None,
            description: None,
            trailing: false,
            disabled: false,
            invalid: false,
            acts: Acts::default(),
        }
    }

    /// The size of the track and thumb.
    pub fn size(mut self, size: SwitchSize) -> Self {
        self.size = size;
        self
    }

    /// The text beside the switch. It also names the switch for assistive technology, and a
    /// press on it toggles the switch.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// A muted line under the label that says what the setting does.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Put the switch after its text and stretch the row across the parent's width, as a
    /// settings row does.
    pub fn trailing(mut self) -> Self {
        self.trailing = true;
        self
    }

    /// Dim the switch to half strength and ignore presses.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Mark the value as wrong: a destructive border with a soft ring around the track.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Called when the switch is pressed. Flip your own state there.
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.press(f);
        self
    }

    /// [`Self::on_toggle`] with the change's [`Tx`].
    pub fn on_toggle_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.press_tx(f);
        self
    }

    /// Builds the switch. Its parts are keyed `control` (the track), `control/thumb`, `label` and
    /// `description`.
    pub fn build(self, t: &Theme) -> El {
        let c = &t.c;
        let (w, h) = self.size.track();
        let knob = h - 4.0;

        // Notra eases the track's colours over 150 ms and slides the thumb over 200 ms.
        let mut track = el().key("control").size(w, h).motion(out_spring(150.0));
        track = if self.checked {
            t.raised(track, Surface::Primary)
        } else {
            let track = match t.finish {
                Finish::Depth if t.dark => track.fill(c.input.alpha(0.8)).gradient(c.input.alpha(0.7), c.input),
                Finish::Depth => track.fill(c.border).gradient(c.foreground.alpha(0.14), c.foreground.alpha(0.08)),
                Finish::Flat => track.fill(if t.dark { c.input } else { mix(c.border, c.foreground, 0.1) }),
            };
            track.border(1.0, c.border).box_shadow(inset(1.0, 2.0, black(if t.dark { 0.3 } else { 0.08 })))
        };
        if self.invalid {
            track = track.border(1.0, c.destructive).box_shadow(shadow(
                0.0,
                0.0,
                3.0,
                c.destructive.alpha(if t.dark { 0.4 } else { 0.2 }),
            ));
        }
        track = t.focus_ring(t.corner(track, h / 2.0)).focus_border(c.ring);

        // A light thumb disappears on a light track, so on a pale primary it takes the text colour.
        let on_pale = self.checked && c.primary.luminance() > 0.55;
        let (top, bottom) = match (on_pale, t.dark) {
            (true, _) => (c.primary_foreground, c.primary_foreground),
            (false, false) => (Color::WHITE, mix(Color::WHITE, Color::BLACK, 0.03)),
            (false, true) => (mix(Color::WHITE, Color::BLACK, 0.03), mix(Color::WHITE, Color::BLACK, 0.13)),
        };
        let mut thumb = el()
            .key("thumb")
            .size(knob, knob)
            .absolute(if self.checked { w - 2.0 - knob } else { 2.0 }, 2.0)
            .fill(top)
            .box_shadow(shadow(0.0, 0.0, 1.0, black(if t.dark { 0.2 } else { 0.06 })))
            .box_shadow(shadow(1.0, 2.0, 0.0, black(if t.dark { 0.4 } else { 0.16 })))
            .motion(out_spring(150.0))
            .frame_motion(css(200.0, ease::OUT));
        if t.finish == Finish::Depth && !on_pale {
            thumb = thumb.gradient(top, bottom);
        }
        let mut track = track.child(t.corner(thumb, knob / 2.0));
        if self.disabled {
            track = track.opacity(0.5);
        }

        let content = choice_text(t, self.label.as_deref(), self.description.as_deref(), self.disabled);

        let mut root = row().gap(8.0);
        root = if self.description.is_some() { root.items_start() } else { root.center_y() };
        // The track is 18 points on a 20 point line: a point down lines it up with the label.
        let track = if self.description.is_some() { track.mt(1.0) } else { track };
        root = match (content, self.trailing) {
            (None, _) => root.child(track),
            (Some(content), false) => root.child(track).child(content),
            (Some(content), true) => root.w_full().child(content.grow(1.0)).child(track),
        };
        if !self.disabled {
            root = root.cursor(Cursor::Pointer);
        }

        let mut sw = headless::Switch::new(self.checked, root).disabled(self.disabled).with_acts(self.acts);
        if let Some(l) = self.label {
            sw = sw.label(l);
        }
        if let Some(d) = self.description {
            sw = sw.description(d);
        }
        sw.build().invalid(self.invalid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Key, KeyEvent, Mods, Runtime, col};

    #[derive(Default)]
    struct App {
        on: bool,
        locked: bool,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        col()
            .padding(20.0)
            .gap(12.0)
            .child(Switch::new(s.on).label("Autopilot").on_toggle(|s: &mut App| s.on = !s.on).build(&t).key("auto"))
            .child(
                Switch::new(s.locked)
                    .label("Locked")
                    .disabled(true)
                    .on_toggle(|s: &mut App| s.locked = !s.locked)
                    .build(&t)
                    .key("locked"),
            )
    }

    fn runtime() -> Runtime<App> {
        let mut rt = Runtime::new(App::default(), view, (320.0, 160.0), Env::new(false, 2.0));
        rt.frame(0.0);
        rt
    }

    fn settle(rt: &mut Runtime<App>) {
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
    }

    fn tap(rt: &mut Runtime<App>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element keyed {key:?}"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(rt);
    }

    #[test]
    fn a_press_toggles_and_the_thumb_slides_across() {
        let mut rt = runtime();
        let off = rt.presented("auto/control/thumb").expect("the thumb is drawn").0[0];
        tap(&mut rt, "auto/control");
        assert!(rt.state.on);
        let on = rt.presented("auto/control/thumb").unwrap().0[0];
        assert!((on - off - 14.0).abs() < 0.01, "the thumb lands 14 points over, moved {}", on - off);
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Autopilot"), "the switch is named by its label");
    }

    #[test]
    fn the_thumb_travels_on_notras_200_ms_ease_out() {
        let mut rt = runtime();
        let x = |rt: &Runtime<App>| rt.presented("auto/control/thumb").unwrap().0[0];
        let off = x(&rt);
        let (px, py) = rt.find("auto/control").unwrap();
        rt.pointer_down(px, py);
        rt.pointer_up(px, py);
        // The slide starts with the press: after n frames it is n 60ths of a second old.
        let at = |rt: &mut Runtime<App>, frames: usize| {
            for _ in 0..frames {
                rt.frame(1.0 / 60.0);
            }
            (x(rt) - off) / 14.0
        };
        let samples = [at(&mut rt, 3), at(&mut rt, 3), at(&mut rt, 3), at(&mut rt, 6)];
        let curve = crate::ease::OUT;
        for (got, ms) in samples.iter().zip([50.0_f32, 100.0, 150.0]) {
            let want = curve.eval(ms / 200.0);
            assert!((got - want).abs() < 0.02, "at {ms} ms the thumb is {got} of the way, Notra's curve says {want}");
        }
        assert!((samples[3] - 1.0).abs() < 1e-4, "it has landed by 250 ms: {}", samples[3]);
    }

    #[test]
    fn pressing_the_label_toggles_too() {
        let mut rt = runtime();
        tap(&mut rt, "auto/label");
        assert!(rt.state.on);
    }

    #[test]
    fn space_toggles_the_focused_switch() {
        let mut rt = runtime();
        rt.update(|_, tx| tx.focus("auto", true));
        rt.frame(0.0);
        rt.key(KeyEvent { key: Key::Text(" ".into()), mods: Mods::default() });
        settle(&mut rt);
        assert!(rt.state.on);
    }

    #[test]
    fn a_disabled_switch_ignores_presses() {
        let mut rt = runtime();
        tap(&mut rt, "locked/control");
        assert!(!rt.state.locked);
    }
}
