//! Checkbox: a choice that is saved with a form. Checked, it takes the Depth surface of the
//! primary button and its mark draws itself in; unchecked, it is a small raised box.

use rune::{Anim, Color, Cursor, El, Shape, Transition, Tx, canvas, col, el, row, text};
use rune_headless::{self as headless, Acts};

use crate::theme::{Surface, Theme, css, ease, medium, out_spring, shadow};

/// The outline of a [`Checkbox`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CheckboxShape {
    /// A squircle box: a setting or a selection.
    #[default]
    Square,
    /// A circle: reads as a to-do.
    Round,
}

/// A checkbox. The app owns the state: pass `checked` and flip it in `on_toggle`.
/// A form checkbox that animates its check mark in and out.
///
/// ```
/// use notra_ui::{Checkbox, Theme};
///
/// let t = Theme::notra(false);
/// let _el = Checkbox::new(true).label("Send release notes").build(&t);
/// ```
#[must_use]
pub struct Checkbox {
    checked: bool,
    indeterminate: bool,
    shape: CheckboxShape,
    label: Option<String>,
    description: Option<String>,
    disabled: bool,
    invalid: bool,
    acts: Acts,
}

/// The box of a checkbox or radio, 16 points square: the primary surface when `on`, else the
/// neutral raised surface with a stronger edge. `invalid` swaps the edge for the destructive
/// colour and adds a soft ring. It draws the keyboard focus ring of the control it sits in.
pub(crate) fn choice_box(t: &Theme, on: bool, invalid: bool) -> El {
    choice_box_plain(t, on, invalid).focus_ring(3.0, 0.0, t.c.ring).focus_border(t.c.ring)
}

/// [`choice_box`] without a focus ring, for a control whose container shows focus instead.
pub(crate) fn choice_box_plain(t: &Theme, on: bool, invalid: bool) -> El {
    let c = &t.c;
    // Notra eases the box's colours over 150 ms.
    let mut e = el().key("control").size(16.0, 16.0).center().motion(out_spring(150.0));
    e = if on {
        t.raised(e, Surface::Primary)
    } else {
        t.raised(e, Surface::Neutral).border(1.0, c.foreground.alpha(0.5))
    };
    if invalid {
        e = e.border(1.0, c.destructive).box_shadow(shadow(
            0.0,
            0.0,
            3.0,
            c.destructive.alpha(if t.dark { 0.4 } else { 0.2 }),
        ));
    }
    e
}

/// The label and description beside a checkbox, radio or switch.
pub(crate) fn choice_text(t: &Theme, label: Option<&str>, description: Option<&str>, disabled: bool) -> Option<El> {
    if label.is_none() && description.is_none() {
        return None;
    }
    let c = &t.c;
    let mut content = col().gap(2.0).shrink().a11y_hidden();
    if let Some(l) = label {
        let ink = if disabled { c.muted_foreground } else { c.foreground };
        content = content.child(text(l.to_owned()).key("label").font(medium(t.ty.sm)).color(ink));
    }
    if let Some(d) = description {
        content = content.child(text(d.to_owned()).key("description").font(t.ty.sm).color(c.muted_foreground).wrap());
    }
    Some(content)
}

/// A 12 point stroke, as Notra's indicator shows it: it grows from half size and fades in over
/// 150 ms while the stroke traces itself over 200 ms, and it shrinks and fades away over 150 ms
/// without untracing.
fn mark(points: &[[f32; 2]], ink: Color) -> El {
    let pop = css(150.0, ease::OUT);
    let stroke = canvas(Shape::new().stroke(points.to_vec(), 1.25, ink))
        .key("stroke")
        .size(12.0, 12.0)
        .transition(Transition::asymmetric(Transition::draw(), Transition::identity()))
        .transition_motion(css(200.0, ease::OUT), Anim::INSTANT);
    el().key("mark")
        .size(12.0, 12.0)
        .transition(Transition::scale(0.5).allow_small_scale())
        .transition_motion(pop, pop)
        .child(stroke)
        .a11y_hidden()
}

impl Checkbox {
    /// A checkbox in state `checked`.
    pub fn new(checked: bool) -> Checkbox {
        Checkbox {
            checked,
            indeterminate: false,
            shape: CheckboxShape::Square,
            label: None,
            description: None,
            disabled: false,
            invalid: false,
            acts: Acts::default(),
        }
    }

    /// Show a dash: some of what the checkbox controls is on. Takes precedence over `checked`.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Square or round.
    pub fn shape(mut self, shape: CheckboxShape) -> Self {
        self.shape = shape;
        self
    }

    /// The text beside the box. It also names the checkbox for assistive technology, and a
    /// press on it toggles the checkbox.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// A muted line under the label.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Dim the box to half strength and ignore presses.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Mark the value as wrong: a destructive border with a soft ring around the box.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Called when the checkbox is pressed. Flip your own state there.
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.press(f);
        self
    }

    /// [`Self::on_toggle`] with the change's [`Tx`].
    pub fn on_toggle_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.press_tx(f);
        self
    }

    /// Builds the checkbox. Its parts are keyed `control` (the box), `control/mark`, `label`
    /// and `description`.
    pub fn build(self, t: &Theme) -> El {
        let on = self.checked || self.indeterminate;
        let ink = t.on(Surface::Primary);
        let mut control = choice_box(t, on, self.invalid);
        control = match self.shape {
            CheckboxShape::Square => t.corner(control, 6.0),
            CheckboxShape::Round => control.radius(8.0),
        };
        // Hugeicons' tick and minus, halved from their 24 point grid.
        if self.indeterminate {
            control = control.child(mark(&[[2.5, 6.0], [9.5, 6.0]], ink));
        } else if self.checked {
            control = control.child(mark(&[[2.5, 7.0], [4.25, 8.75], [9.5, 3.25]], ink));
        }
        if self.disabled {
            control = control.opacity(0.5);
        }

        let mut root = row().gap(8.0);
        // The box is 16 points on a 20 point line: with a description it sits beside the label.
        root = if self.description.is_some() {
            root.items_start().child(control.mt(2.0))
        } else {
            root.center_y().child(control)
        };
        if let Some(content) = choice_text(t, self.label.as_deref(), self.description.as_deref(), self.disabled) {
            root = root.child(content);
        }
        if !self.disabled {
            root = root.cursor(Cursor::Pointer);
        }

        let mut cb = headless::Checkbox::new(self.checked, root)
            .indeterminate(self.indeterminate)
            .disabled(self.disabled)
            .with_acts(self.acts);
        if let Some(l) = self.label {
            cb = cb.label(l);
        }
        if let Some(d) = self.description {
            cb = cb.description(d);
        }
        cb.build().invalid(self.invalid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Key, KeyEvent, Mods, Runtime};

    #[derive(Default)]
    struct App {
        digest: bool,
        locked: bool,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        col()
            .padding(20.0)
            .gap(12.0)
            .child(
                Checkbox::new(s.digest)
                    .label("Weekly digest")
                    .description("A summary of every changelog.")
                    .on_toggle(|s: &mut App| s.digest = !s.digest)
                    .build(&t)
                    .key("digest"),
            )
            .child(
                Checkbox::new(s.locked)
                    .label("Locked")
                    .disabled(true)
                    .on_toggle(|s: &mut App| s.locked = !s.locked)
                    .build(&t)
                    .key("locked"),
            )
            .child(Checkbox::new(false).indeterminate(true).label("Some").build(&t).key("some"))
    }

    fn runtime() -> Runtime<App> {
        let mut rt = Runtime::new(App::default(), view, (360.0, 200.0), Env::new(false, 2.0));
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
    fn a_press_checks_the_box_and_draws_the_mark() {
        let mut rt = runtime();
        assert!(rt.find("digest/control/mark").is_none(), "unchecked, there is no mark");
        tap(&mut rt, "digest/control");
        assert!(rt.state.digest);
        assert!(rt.find("digest/control/mark").is_some(), "checked, the mark is drawn");
        tap(&mut rt, "digest/label");
        assert!(!rt.state.digest, "the label toggles it back");
    }

    #[test]
    fn the_mark_pops_in_over_150_ms_and_leaves_the_same_way() {
        let mut rt = runtime();
        let mark = "digest/control/mark";
        let (x, y) = rt.find("digest/control").unwrap();
        let curve = crate::ease::OUT;
        // In: from half size and clear to full, on Notra's 150 ms ease-out.
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for ms in [50.0_f32, 100.0] {
            for _ in 0..3 {
                rt.frame(1.0 / 60.0);
            }
            // The presented box is the 12 point mark at its current scale.
            let (scale, opacity) = (rt.presented(mark).unwrap().0[2] / 12.0, rt.presented(mark).unwrap().1);
            let want = curve.eval(ms / 150.0);
            assert!((scale - (0.5 + 0.5 * want)).abs() < 0.02, "in, {ms} ms: scale {scale}");
            assert!((opacity - want).abs() < 0.03, "in, {ms} ms: opacity {opacity}, expected {want}");
        }
        settle(&mut rt);
        assert_eq!(rt.presented(mark).unwrap().1, 1.0);
        // Out: back to half size and clear in 150 ms, then gone.
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..3 {
            rt.frame(1.0 / 60.0);
        }
        let opacity = rt.presented(mark).unwrap().1;
        let want = 1.0 - curve.eval(50.0 / 150.0);
        assert!((opacity - want).abs() < 0.03, "out, 50 ms: opacity {opacity}, expected {want}");
        for _ in 0..9 {
            rt.frame(1.0 / 60.0);
        }
        assert!(rt.find(mark).is_none(), "the mark is gone 200 ms after the press");
    }

    #[test]
    fn space_toggles_and_the_tree_reports_the_state() {
        let mut rt = runtime();
        rt.update(|_, tx| tx.focus("digest", true));
        rt.frame(0.0);
        rt.key(KeyEvent { key: Key::Text(" ".into()), mods: Mods::default() });
        settle(&mut rt);
        assert!(rt.state.digest);
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Weekly digest"), "the checkbox is named by its label");
        assert!(tree.contains("mixed") || tree.contains("Mixed"), "the indeterminate box reports mixed: {tree}");
    }

    #[test]
    fn a_disabled_checkbox_ignores_presses() {
        let mut rt = runtime();
        tap(&mut rt, "locked/control");
        assert!(!rt.state.locked);
    }
}
