//! Step Slider: a slider that snaps to a fixed set of values, each stop taking the same room on
//! the track, with a dotted fill and a label under every stop.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{Anim, Color, El, GridTrack, LoopSpec, Pixels, Spring, StateAccess, Tx, TxHandler, el, row, text};
use rune_headless::{self as headless};

use crate::theme::{Finish, Theme, black, css, ease, inset, medium, mix, shadow, tabular, white};

/// The thumb's diameter, and the height of the track it rides in.
const THUMB: f32 = 32.0;
/// A stop dot's diameter.
const STOP: f32 = 6.0;
/// The dot texture's pitch on the fill.
const PITCH: f32 = 6.0;

/// The thumb and the fill move together: Notra's `transition: 300ms cubic-bezier(0.22, 1, 0.36, 1)`.
const TRAVEL: Anim = css(300.0, ease::OUT_EXPO);
/// The sweep's `element.animate(.., { duration: 900, easing: "ease-out" })`.
const SWEEP_SECS: f64 = 0.9;
/// The sweep's band is 30% of the fill wide, and its leading edge runs from 42% of the fill
/// before the start to 112% (CSS `mask-size: 30%`, `mask-position: -60%` to `160%`). In widths
/// of the band itself, which is what a slide loop counts in:
const SWEEP_FROM: f32 = -1.4;
const SWEEP_TO: f32 = 3.733_333;
/// Seconds until a sweep has carried its band to the fill's far end (`mask-position: 100%`).
/// Until then a new value doesn't start another sweep; after it, the next band follows the
/// first one out.
const SWEEP_PAST_FILL: f64 = 0.4867;

/// What a slider's sweep has done so far. Notra keeps this in refs on the component; here it
/// lives beside the view, by the slider's key, because it is presentation only: the app's
/// value stays the one piece of state.
#[derive(Clone, Copy)]
struct SweepLog {
    /// The stop the last build drew.
    index: usize,
    /// How many sweeps have started. The two newest are mounted.
    generation: u64,
    /// The clock when the newest sweep started.
    started: f64,
    /// The clock of a change a handler made, until the next build reads it.
    changed_at: Option<f64>,
}

thread_local! {
    static SWEEPS: RefCell<HashMap<String, SweepLog>> = RefCell::new(HashMap::new());
}

/// A handler moved the slider keyed `key` at `clock`.
fn note_change(key: &str, clock: f64) {
    SWEEPS.with(|logs| {
        if let Some(log) = logs.borrow_mut().get_mut(key) {
            log.changed_at = Some(clock);
        }
    });
}

/// The newest sweep's generation for the slider keyed `key` now that it shows stop `index`:
/// a change starts a sweep unless one is still crossing the fill.
fn sweep_generation(key: &str, index: usize) -> u64 {
    SWEEPS.with(|logs| {
        let mut logs = logs.borrow_mut();
        let log = logs.entry(key.to_owned()).or_insert(SweepLog {
            index,
            generation: 0,
            started: f64::NEG_INFINITY,
            changed_at: None,
        });
        if log.index != index {
            log.index = index;
            let now = log.changed_at.take();
            let crossing = now.is_some_and(|t| t >= log.started && t - log.started < SWEEP_PAST_FILL);
            if !crossing {
                log.generation += 1;
                // A value the app set itself carries no time: the next change may sweep at once.
                log.started = now.unwrap_or(f64::NEG_INFINITY);
            }
        }
        log.generation
    })
}

thread_local! {
    /// One soft dot centred in a square tile: Notra's `radial-gradient(circle, c 0.75px, transparent 1.25px)`
    /// on a 6 point grid, kept as an alpha mask so any theme can tint it.
    static DOTS: Pixels = dot_tile();
}

fn dot_tile() -> Pixels {
    const N: u32 = 24; // four device pixels a point
    let mut rgba = Vec::with_capacity((N * N * 4) as usize);
    let centre = (N as f32 - 1.0) / 2.0;
    for y in 0..N {
        for x in 0..N {
            let d = ((x as f32 - centre).powi(2) + (y as f32 - centre).powi(2)).sqrt() / 4.0;
            let a = (1.0 - (d - 0.75) / 0.5).clamp(0.0, 1.0);
            let v = (a * 255.0).round() as u8;
            rgba.extend_from_slice(&[v, v, v, v]);
        }
    }
    Pixels::from_rgba(N, N, rgba)
}

/// The dot texture across `e`, tinted `color`.
pub(crate) fn step_slider_dots(e: El, color: Color) -> El {
    DOTS.with(|dots| e.pixels_tile(dots, [PITCH, PITCH]).pixels_tint(color))
}

/// The index of the step nearest to `value`.
fn nearest(steps: &[f32], value: f32) -> usize {
    let mut best = 0;
    for (i, step) in steps.iter().enumerate() {
        if (step - value).abs() < (steps[best] - value).abs() {
            best = i;
        }
    }
    best
}

fn plain(value: f32) -> String {
    if value.fract() == 0.0 { format!("{value:.0}") } else { format!("{value}") }
}

/// A slider that snaps to `steps`. The app owns the value; `on_change` reports the new one.
/// A discrete slider that snaps to named stops.
///
/// ```
/// use notra_ui::{StepSlider, Theme};
///
/// let t = Theme::notra(false);
/// let _el = StepSlider::new("quality", &[1.0, 2.0, 3.0], 2.0).build(&t);
/// ```
#[must_use]
pub struct StepSlider {
    key: String,
    steps: Rc<[f32]>,
    value: f32,
    labels: Vec<String>,
    hide_labels: bool,
    disabled: bool,
    label: Option<String>,
    value_text: Option<String>,
    change: Option<headless::SliderChangeHandler>,
    pick: Option<Rc<dyn Fn(usize) -> TxHandler>>,
}

impl StepSlider {
    /// A slider keyed `key` over `steps` (ascending), showing the stop nearest to `value`.
    pub fn new(key: impl Into<String>, steps: &[f32], value: f32) -> StepSlider {
        StepSlider {
            key: key.into(),
            steps: steps.into(),
            value,
            labels: steps.iter().map(|s| plain(*s)).collect(),
            hide_labels: false,
            disabled: false,
            label: None,
            value_text: None,
            change: None,
            pick: None,
        }
    }

    /// The text under each stop. Without it the label is the number.
    pub fn format_label(mut self, f: impl Fn(f32) -> String) -> Self {
        self.labels = self.steps.iter().map(|s| f(*s)).collect();
        self
    }

    /// Hides the labels under the track.
    pub fn hide_labels(mut self) -> Self {
        self.hide_labels = true;
        self
    }

    /// The slider's accessible name.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// What a screen reader says for the current value, such as "10 prompts".
    pub fn value_text(mut self, text: impl Into<String>) -> Self {
        self.value_text = Some(text.into());
        self
    }

    /// Dims the slider and ignores input.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called with the new step value when a drag, an arrow key or a label press moves the
    /// thumb to another stop. `done` is false while a drag is still held.
    pub fn on_change<S: 'static>(self, f: impl Fn(&mut S, f32, bool) + 'static) -> Self {
        self.on_change_tx(move |s: &mut S, value, done, _: &mut Tx| f(s, value, done))
    }

    /// [`Self::on_change`] with the change's [`Tx`].
    pub fn on_change_tx<S: 'static>(mut self, f: impl Fn(&mut S, f32, bool, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        let (steps, current) = (Rc::clone(&self.steps), nearest(&self.steps, self.value));
        let drag = Rc::clone(&f);
        let key = self.key.clone();
        // The headless slider moves over step indexes; the app hears step values.
        let erased: headless::SliderChangeHandler =
            Rc::new(move |s: StateAccess<'_>, index: f32, done: bool, tx: &mut Tx| {
                let i = (index.round().max(0.0) as usize).min(steps.len().saturating_sub(1));
                if i != current {
                    // A drag lands each pointer move at once, but the thumb only ever sits on a
                    // stop: it eases from one to the next under the pointer, as Notra's does.
                    tx.animated();
                    note_change(&key, tx.clock());
                }
                if i != current || done {
                    drag(s.downcast::<S>(), steps[i], done, tx);
                }
            });
        self.change = Some(erased);
        let (steps, key) = (Rc::clone(&self.steps), self.key.clone());
        self.pick = Some(Rc::new(move |i| {
            let (f, value, key) = (Rc::clone(&f), steps[i], key.clone());
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                note_change(&key, tx.clock());
                f(s, value, true, tx);
            })
        }));
        self
    }

    /// Builds the slider: the track with its fill, stops and thumb, and the labels under it.
    pub fn build(self, t: &Theme) -> El {
        let c = &t.c;
        let last = self.steps.len().saturating_sub(1);
        let index = nearest(&self.steps, self.value);
        let frac = if last > 0 { index as f32 / last as f32 } else { 0.0 };
        // Colours can only spring in Rune. These settle in the time Notra's colour transitions
        // take: 300 ms for the stops, 100 ms for the labels.
        let stop_colours = Spring::new(0.3, 0.0);
        let label_colours = Spring::new(0.1, 0.0);

        // The fill runs from the track's start to the thumb's far edge.
        let on_fill = c.primary_foreground;
        let mut fill =
            el().key("fill").grid_place(0, 2, 0, 1).h(THUMB).radius(THUMB / 2.0).frame_motion(TRAVEL).a11y_hidden();
        fill = match t.finish {
            Finish::Depth => fill
                .fill(c.primary)
                .gradient(c.primary, mix(c.primary, Color::BLACK, 0.12))
                .box_shadow(inset(1.0, 0.0, white(0.2))),
            Finish::Flat => fill.fill(c.primary),
        };
        // What the fill holds grows with it, on the same curve, so its edge never outruns them.
        let texture = step_slider_dots(el().pin(Some(0.0), Some(1.0), Some(0.0), Some(0.0)), on_fill.alpha(0.18))
            .frame_motion(TRAVEL)
            .a11y_hidden();
        let mut fill = fill.clip_rounded(THUMB / 2.0).child(texture);
        // A brighter band of dots crosses the fill when the value changes: once, over 900 ms,
        // from out of sight before the start to out of sight past the end. The band before it
        // stays mounted so it can finish leaving. Reduce Motion rests a finished slide at its
        // end, out of sight, which is Notra's `motion-reduce:hidden`.
        let newest = sweep_generation(&self.key, index);
        for generation in newest.saturating_sub(1).max(1)..=newest {
            let band = step_slider_dots(el().w_frac(0.3).h_full().mt(1.0), on_fill.alpha(0.9))
                .mask_linear(std::f32::consts::FRAC_PI_2, [(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)])
                .frame_motion(TRAVEL)
                .looping(LoopSpec::slide(SWEEP_SECS, [SWEEP_FROM, 0.0], [SWEEP_TO, 0.0]).easing(ease::CSS_OUT))
                .loop_times(1);
            fill = fill.child(
                row()
                    .key(format!("sweep-{generation}"))
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .frame_motion(TRAVEL)
                    .transition(rune::Transition::none())
                    .child(band)
                    .a11y_hidden(),
            );
        }

        // Stops sit where the thumb's centre lands. The one under the thumb isn't drawn, and
        // it goes and comes back at once; the others change colour as the fill passes them.
        let mut stops = row()
            .key("stops")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .px((THUMB - STOP) / 2.0)
            .center_y()
            .justify_between()
            .a11y_hidden();
        for i in 0..=last {
            let color = if i < index { on_fill.alpha(0.7) } else { t.ink(if t.dark { 0.3 } else { 0.2 }) };
            stops = stops.child(
                el().key(format!("stop-{i}"))
                    .size(STOP, STOP)
                    .radius(STOP / 2.0)
                    .fill(color)
                    .opacity(if i == index { 0.0 } else { 1.0 })
                    .opacity_motion(Anim::INSTANT)
                    .motion(stop_colours),
            );
        }

        let mut thumb = el()
            .key("thumb")
            .grid_place(1, 1, 0, 1)
            .size(THUMB, THUMB)
            .radius(THUMB / 2.0)
            .fill(Color::WHITE)
            .box_shadow(shadow(1.0, 4.0, 0.0, black(0.25)))
            .box_shadow(shadow(0.0, 0.0, 1.0, black(0.05)))
            .focus_ring(3.0, 0.0, c.ring.alpha(0.4))
            .frame_motion(TRAVEL)
            .a11y_hidden();
        if t.finish == Finish::Depth {
            thumb = thumb.gradient(Color::WHITE, mix(Color::WHITE, Color::BLACK, 0.05));
        }

        let visual = el()
            .w_full()
            .h(THUMB)
            .grid_columns(&[
                GridTrack::new(0.0, frac * 2.0),
                GridTrack::fixed(THUMB),
                GridTrack::new(0.0, (1.0 - frac) * 2.0),
            ])
            .no_focus_ring()
            .child(fill)
            .child(stops)
            .child(thumb);

        let mut slider = headless::Slider::new(self.key.clone(), index as f32)
            .range(0.0..=last as f32)
            .step(1.0)
            .keyboard_step(1.0)
            .knob_size(THUMB)
            .disabled(self.disabled)
            .value_text(self.value_text.unwrap_or_else(|| plain(self.steps.get(index).copied().unwrap_or(0.0))))
            .content(visual);
        if let Some(label) = self.label {
            slider = slider.label(label);
        }
        if let Some(change) = self.change {
            slider = slider.on_change_handler(change);
        }

        let trough = row()
            .key("track")
            .w_full()
            .h(THUMB + 8.0)
            .padding(4.0)
            .radius((THUMB + 8.0) / 2.0)
            .fill(t.ink(0.06))
            .box_shadow(inset(1.0, 2.0, black(if t.dark { 0.3 } else { 0.06 })))
            .child(slider.build());

        let mut root = rune::col().w_full().gap(12.0).child(trough);
        if !self.hide_labels {
            // Each label is centred under its stop: a zero-width slot that its text overflows evenly.
            let mut labels = row().key("labels").w_full().h(16.0).px(4.0 + THUMB / 2.0).justify_between();
            for (i, label) in self.labels.iter().enumerate() {
                let on = i == index;
                let font = tabular(if on { medium(t.ty.xs) } else { t.ty.xs }).tracking(-0.12);
                let ink = if on { c.foreground } else { t.ink(if t.dark { 0.45 } else { 0.5 }) };
                let mut text =
                    text(label.clone()).key(format!("label-{i}")).font(font).color(ink).motion(label_colours);
                if !self.disabled {
                    text = text.role("button").label(label.clone()).tab_index(-1);
                    if let (Some(pick), false) = (&self.pick, on) {
                        text = text.on_press(pick(i));
                    }
                }
                labels = labels.child(row().w(0.0).h(16.0).center().child(text));
            }
            root = root.child(labels);
        }
        if self.disabled {
            root = root.opacity(0.5);
        }
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Key, KeyEvent, Mods, Runtime};

    struct App {
        prompts: f32,
        commits: u32,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        rune::col().w(400.0).padding(20.0).child(
            StepSlider::new("prompts", &[5.0, 10.0, 25.0, 50.0, 100.0], s.prompts)
                .label("Prompts")
                .on_change(|s: &mut App, v, done| {
                    s.prompts = v;
                    s.commits += u32::from(done);
                })
                .build(&t),
        )
    }

    fn runtime() -> Runtime<App> {
        let mut rt = Runtime::new(App { prompts: 10.0, commits: 0 }, view, (400.0, 120.0), Env::new(false, 2.0));
        rt.frame(0.0);
        rt
    }

    fn settle(rt: &mut Runtime<App>) {
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
    }

    #[test]
    fn a_label_press_selects_its_stop_and_moves_the_thumb() {
        let mut rt = runtime();
        let before = rt.presented("thumb").unwrap().0[0];
        let (x, y) = rt.find("label-3").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(&mut rt);
        assert_eq!(rt.state.prompts, 50.0);
        assert_eq!(rt.state.commits, 1);
        let after = rt.presented("thumb").unwrap().0[0];
        assert!(after > before, "the thumb travels right: {before} → {after}");
    }

    #[test]
    fn arrow_keys_step_between_stops_and_the_slider_reports_its_value() {
        let mut rt = runtime();
        rt.update(|_, tx| tx.focus("prompts", true));
        rt.frame(0.0);
        rt.key(KeyEvent { key: Key::Right, mods: Mods::default() });
        settle(&mut rt);
        assert_eq!(rt.state.prompts, 25.0);
        rt.key(KeyEvent { key: Key::Left, mods: Mods::default() });
        rt.key(KeyEvent { key: Key::Left, mods: Mods::default() });
        settle(&mut rt);
        assert_eq!(rt.state.prompts, 5.0);
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Prompts"), "the slider is named: {tree}");
    }

    #[test]
    fn dragging_the_thumb_snaps_to_the_stop_under_the_pointer() {
        let mut rt = runtime();
        let (x, y) = rt.find("thumb").unwrap();
        let (end, _) = rt.find("label-4").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_move(end, y);
        rt.pointer_up(end, y);
        settle(&mut rt);
        assert_eq!(rt.state.prompts, 100.0);
    }

    /// The thumb's left edge, and the fill's right edge.
    fn edges(rt: &Runtime<App>) -> (f32, f32) {
        let thumb = rt.presented("thumb").unwrap().0;
        let fill = rt.presented("fill").unwrap().0;
        (thumb[0], fill[0] + fill[2])
    }

    #[test]
    fn the_thumb_and_fill_travel_together_on_notras_300ms_curve() {
        let mut rt = runtime();
        let (from, _) = edges(&rt);
        let (x, y) = rt.find("label-4").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        // The frame that lands the press is the move's first 16.7 ms.
        let progress = |rt: &Runtime<App>, to: f32| (edges(rt).0 - from) / (to - from);
        let mut samples = Vec::new();
        for frame in 1..=24 {
            rt.frame(1.0 / 60.0);
            let (thumb, fill) = edges(&rt);
            assert!((fill - (thumb + THUMB)).abs() < 0.5, "the fill ends at the thumb's far edge: {fill} vs {thumb}");
            samples.push((frame, thumb));
        }
        let to = samples.last().unwrap().1;
        assert!(to > from + 100.0, "the thumb crossed the track: {from} → {to}");
        // cubic-bezier(0.22, 1, 0.36, 1): 60% of the way at 50 ms, 87% at 100 ms, 96% at 150 ms.
        for (frame, want) in [(3, 0.5975), (6, 0.8667), (9, 0.9614)] {
            let got = (samples[frame - 1].1 - from) / (to - from);
            assert!((got - want).abs() < 0.04, "at frame {frame}: {got} of the way, Notra is at {want}");
        }
        // It has landed by 300 ms and holds still.
        assert!((samples[17].1 - to).abs() < 0.01 && (progress(&rt, to) - 1.0).abs() < 1e-3);
    }

    #[test]
    fn a_drag_eases_from_stop_to_stop_instead_of_jumping() {
        let mut rt = runtime();
        let (from, _) = edges(&rt);
        let (x, y) = rt.find("thumb").unwrap();
        let (end, _) = rt.find("label-4").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_move(end, y);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.prompts, 100.0, "the value follows the pointer at once");
        rt.frame(1.0 / 60.0);
        rt.frame(1.0 / 60.0);
        let mid = edges(&rt).0;
        rt.pointer_up(end, y);
        settle(&mut rt);
        let to = edges(&rt).0;
        assert!(from < mid && mid < to - 1.0, "two frames in, the thumb is on its way: {from} → {mid} → {to}");
    }

    #[test]
    fn a_change_sweeps_once_and_a_change_during_the_crossing_does_not_restart_it() {
        let key = "sweep-rule";
        assert_eq!(sweep_generation(key, 0), 0, "nothing sweeps before the value changes");
        note_change(key, 10.0);
        assert_eq!(sweep_generation(key, 1), 1);
        assert_eq!(sweep_generation(key, 1), 1, "building again starts nothing");
        note_change(key, 10.2);
        assert_eq!(sweep_generation(key, 2), 1, "the first band is still crossing the fill");
        note_change(key, 10.0 + SWEEP_PAST_FILL + 0.01);
        assert_eq!(sweep_generation(key, 3), 2, "past the fill's end, the next band follows");
        assert_eq!(sweep_generation(key, 0), 3, "a value the app sets itself sweeps too");
    }

    #[test]
    fn the_sweep_band_crosses_the_fill_in_900ms() {
        let mut rt = runtime();
        assert!(rt.find("sweep-1").is_none());
        let (x, y) = rt.find("label-4").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        rt.frame(1.0 / 60.0);
        assert!(rt.find("sweep-1").is_some(), "the change mounts a sweep");
    }
}
