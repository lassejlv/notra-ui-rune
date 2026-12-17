//! Stepper: progress through a multi-step flow, as a rail, a segmented bar, a checklist or dots.

use std::f32::consts::FRAC_PI_2;
use std::rc::Rc;

use rune::{
    Anim, AnimExt, Color, Current, El, Icon, LiveRegion, LoopSpec, Spring, Transition, Tx, TxHandler, col, el, icon,
    row, text,
};
use rune_headless::{self as headless};

use crate::icons;
use crate::theme::{Finish, Theme, black, css, ease, inset, medium, mix, shadow, tabular, white};

/// How a stepper lays its steps out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepperVariant {
    /// Numbered circles joined by connectors, with each step's title beside its circle.
    #[default]
    Rail,
    /// The current step's title over one bar per step.
    Segments,
    /// A vertical checklist; the current step can show content under its title.
    List,
    /// One dot per step, the current one stretched into a pill.
    Dots,
}

/// Which steps can be pressed to go to them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepperNavigation {
    /// Steps before the current one.
    #[default]
    Back,
    /// Any other step.
    Free,
    /// None: the stepper only shows progress.
    None,
}

/// Where a step is in the flow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StepState {
    Complete,
    Current,
    Upcoming,
    Error,
}

impl StepState {
    fn spoken(self) -> Option<&'static str> {
        match self {
            StepState::Complete => Some("Completed"),
            StepState::Current => Some("Current step"),
            StepState::Error => Some("Failed"),
            StepState::Upcoming => None,
        }
    }
}

/// One step of a [`Stepper`].
pub struct StepperStep {
    id: String,
    title: String,
    description: Option<String>,
    content: Option<El>,
    error: bool,
    disabled: bool,
}

impl StepperStep {
    /// A step with a stable `id` and the `title` shown beside or above its marker.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> StepperStep {
        StepperStep {
            id: id.into(),
            title: title.into(),
            description: None,
            content: None,
            error: false,
            disabled: false,
        }
    }

    /// A line under the title (rail and list).
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// What the list variant shows under this step while it is the current one.
    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    /// Marks the step failed once the flow has reached it.
    pub fn error(mut self, error: bool) -> Self {
        self.error = error;
        self
    }

    /// The step can't be pressed, whatever the stepper's navigation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

static ALERT: Icon = Icon {
    name: "notra-stepper-alert",
    view: 16.0,
    body: r#"<path d="M8 4v4.5M8 11.5v.25" fill="none" stroke="currentColor" stroke-width="2.25" stroke-linecap="round"/>"#,
};

const CIRCLE: f32 = 28.0;
/// Notra's `STEPPER_EASE`, `cubic-bezier(0.22, 1, 0.36, 1)`, at the two lengths it uses: 300 ms
/// for markers, dots and unfolding, 500 ms for a bar filling.
const STEP: Anim = css(300.0, ease::OUT_EXPO);
const FILL: Anim = css(500.0, ease::OUT_EXPO);
/// Colours can only spring in Rune: these settle in Notra's 300 ms and 200 ms.
const COLOURS: Spring = Spring::new(0.3, 0.0);
const LABEL_COLOURS: Spring = Spring::new(0.2, 0.0);

/// Progress through a flow. The app owns the current step; `on_change` reports a pressed one.
/// A multi-step progress indicator with optional step navigation.
///
/// ```
/// use notra_ui::{Stepper, StepperStep, Theme};
///
/// let t = Theme::notra(false);
/// let steps = [StepperStep::new("1", "Connect"), StepperStep::new("2", "Publish")];
/// let _el = Stepper::new("setup", steps, 0).build(&t);
/// ```
#[must_use]
pub struct Stepper {
    key: String,
    steps: Vec<StepperStep>,
    value: usize,
    variant: StepperVariant,
    navigation: StepperNavigation,
    loading: bool,
    compact: bool,
    label: String,
    progress: Option<String>,
    pick: Option<Rc<dyn Fn(usize) -> TxHandler>>,
}

impl Stepper {
    /// A stepper keyed `key` over `steps`, on the step at index `value`. A `value` past the end
    /// shows every step complete.
    pub fn new(key: impl Into<String>, steps: impl IntoIterator<Item = StepperStep>, value: usize) -> Stepper {
        Stepper {
            key: key.into(),
            steps: steps.into_iter().collect(),
            value,
            variant: StepperVariant::Rail,
            navigation: StepperNavigation::Back,
            loading: false,
            compact: false,
            label: "Progress".to_owned(),
            progress: None,
            pick: None,
        }
    }

    pub fn variant(mut self, variant: StepperVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Which steps can be pressed (earlier ones unless set).
    pub fn navigation(mut self, navigation: StepperNavigation) -> Self {
        self.navigation = navigation;
        self
    }

    /// The current step is working: its marker spins and a band runs along the bar after it.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Rail only: show the current step's title alone, for a rail too narrow for every title.
    /// The other steps keep theirs as a tooltip.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// The stepper's accessible name ("Progress" unless set).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// The progress line of the segments variant ("Step 2 of 4" unless set).
    pub fn progress_text(mut self, text: impl Into<String>) -> Self {
        self.progress = Some(text.into());
        self
    }

    /// Called with a step's index when it is pressed.
    pub fn on_change<S: 'static>(self, f: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_change_tx(move |s: &mut S, i, _: &mut Tx| f(s, i))
    }

    /// [`Self::on_change`] with the change's [`Tx`].
    pub fn on_change_tx<S: 'static>(mut self, f: impl Fn(&mut S, usize, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.pick = Some(Rc::new(move |i| {
            let f = Rc::clone(&f);
            TxHandler::new(move |s: &mut S, tx: &mut Tx| f(s, i, tx))
        }));
        self
    }

    fn state(&self, i: usize) -> StepState {
        let step = &self.steps[i];
        if step.error && i <= self.value {
            StepState::Error
        } else if i < self.value {
            StepState::Complete
        } else if i == self.value {
            StepState::Current
        } else {
            StepState::Upcoming
        }
    }

    fn selectable(&self, i: usize) -> bool {
        if self.pick.is_none() || self.steps[i].disabled || i == self.value {
            return false;
        }
        match self.navigation {
            StepperNavigation::None => false,
            StepperNavigation::Free => true,
            StepperNavigation::Back => i < self.value,
        }
    }

    /// Wraps a step's visual as a button when it can be pressed, and names it either way.
    fn step(&self, t: &Theme, i: usize, visual: El) -> El {
        let step = &self.steps[i];
        let state = self.state(i);
        let mut name = step.title.clone();
        if let Some(spoken) = state.spoken() {
            name = format!("{name}, {spoken}");
        }
        let mut e = visual.key(format!("step-{}", step.id)).hover_group();
        if state == StepState::Current {
            e = e.current(Current::Step);
        }
        match (&self.pick, self.selectable(i)) {
            (Some(pick), true) => {
                let e = e.focus_ring(3.0, 4.0, t.c.ring.alpha(0.4)).focus_ring_radius(8.0);
                let mut b = headless::Button::new(e).label(name).on_press(pick(i));
                if let Some(d) = &step.description {
                    b = b.description(d.clone());
                }
                b.build()
            }
            _ => e.role("listitem").label(name),
        }
    }

    /// Builds the stepper.
    pub fn build(mut self, t: &Theme) -> El {
        let (key, label) = (std::mem::take(&mut self.key), std::mem::take(&mut self.label));
        let body = match self.variant {
            StepperVariant::Rail => self.rail(t),
            StepperVariant::Segments => self.segments(t),
            StepperVariant::List => self.list(t),
            StepperVariant::Dots => self.dots(t),
        };
        body.key(key).role("list").label(label)
    }

    fn rail(&self, t: &Theme) -> El {
        let last = self.steps.len().saturating_sub(1);
        let mut rail = row().w_full().center_y().gap(12.0);
        for (i, step) in self.steps.iter().enumerate() {
            let state = self.state(i);
            let shown = !self.compact || state == StepState::Current;
            let mut visual = row().center_y().child(indicator(t, i, state, self.loading));
            if shown {
                let mut words = col().pl(10.0).child(title(t, &step.title, state, self.selectable(i)));
                if let Some(d) = &step.description {
                    words = words.child(text(d.clone()).font(t.ty.xs).color(t.c.muted_foreground).a11y_hidden());
                }
                // A compact rail unfolds the current step's words: they come in from 4 points to
                // the left over 200 ms, 150 ms after the fold starts, and leave in 100 ms.
                visual = visual.child(
                    words
                        .transition(Transition::offset(-4.0, 0.0).combined(Transition::opacity()))
                        .transition_motion(css(200.0, ease::OUT_EXPO), css(100.0, ease::OUT_EXPO))
                        .enter_delay(if self.compact { 0.15 } else { 0.0 }),
                );
            } else {
                visual = visual.help(step.title.clone());
            }
            rail = rail.child(self.step(t, i, visual));
            if i < last {
                let pending = self.loading && i == self.value;
                rail = rail.child(
                    bar(t, i < self.value, false, pending, false)
                        .key(format!("connector-{}", step.id))
                        .h(4.0)
                        .min_w(24.0)
                        .grow(1.0),
                );
            }
        }
        rail
    }

    fn segments(&self, t: &Theme) -> El {
        let total = self.steps.len();
        let at = self.value.min(total.saturating_sub(1));
        let progress = self.progress.clone().unwrap_or_else(|| format!("Step {} of {total}", at + 1));
        let heading = self.steps.get(at).map(|s| s.title.clone()).unwrap_or_default();
        let header = row()
            .w_full()
            .items_baseline()
            .justify_between()
            .gap(16.0)
            .live_region(LiveRegion::Polite)
            .child(text(heading).key("title").font(medium(t.ty.sm)).color(t.c.foreground).truncate())
            .child(text(progress).key("progress").font(tabular(t.ty.xs)).color(t.c.muted_foreground));
        let mut bars = row().w_full().gap(4.0);
        for (i, _) in self.steps.iter().enumerate() {
            let state = self.state(i);
            let filled = matches!(state, StepState::Complete | StepState::Current | StepState::Error);
            let pending = self.loading && state == StepState::Current;
            let segment = bar(t, filled, state == StepState::Error, pending, false).h(8.0).w_full();
            // A taller press target around the thin bar.
            let visual = row().grow(1.0).py(6.0).my(-6.0).child(segment);
            bars = bars.child(self.step(t, i, visual));
        }
        col().w_full().gap(10.0).child(header).child(bars)
    }

    fn dots(&self, t: &Theme) -> El {
        let mut dots = row().center_y();
        for (i, _) in self.steps.iter().enumerate() {
            let state = self.state(i);
            let (w, fill) = match state {
                StepState::Current => (20.0, t.c.primary),
                StepState::Complete => (6.0, t.c.primary.alpha(0.4)),
                StepState::Upcoming => (6.0, t.ink(if t.dark { 0.2 } else { 0.15 })),
                StepState::Error => (if i == self.value { 20.0 } else { 6.0 }, t.c.destructive),
            };
            let mut dot = el().key("dot").size(w, 6.0).radius(3.0).fill(fill).frame_motion(STEP).motion(COLOURS);
            if self.loading && state == StepState::Current {
                dot = dot.looping(LoopSpec::opacity(2.0, 0.0, 0.5, 1.0));
            }
            dots = dots.child(self.step(t, i, row().h(24.0).px(4.0).center().child(dot)));
        }
        dots
    }

    fn list(mut self, t: &Theme) -> El {
        let last = self.steps.len().saturating_sub(1);
        let contents: Vec<Option<El>> = self.steps.iter_mut().map(|s| s.content.take()).collect();
        let mut list = col().w_full();
        for (i, content) in contents.into_iter().enumerate() {
            let step = &self.steps[i];
            let state = self.state(i);
            let mut words =
                col().min_h(CIRCLE).justify_center().child(title(t, &step.title, state, self.selectable(i)));
            if let Some(d) = &step.description {
                words = words.child(text(d.clone()).font(t.ty.xs).color(t.c.muted_foreground).a11y_hidden());
            }
            let header = row().gap(12.0).items_start().child(indicator(t, i, state, self.loading)).child(words);
            let mut block = col().key(format!("block-{}", step.id)).w_full().child(self.step(t, i, header));
            if i < last {
                // The connector runs from under this step's marker to the next one's.
                block = block.pb(20.0).child(
                    bar(t, i < self.value, false, false, true)
                        .pin(Some(12.0), Some(CIRCLE + 4.0), None, Some(4.0))
                        .w(4.0),
                );
            }
            if let (Some(content), StepState::Current | StepState::Error) = (content, state) {
                block = block.child(
                    col()
                        .key(format!("content-{}", step.id))
                        .w_full()
                        .pl(40.0)
                        .pt(12.0)
                        .child(content)
                        // The step's content opens and fades over 300 ms, both ways.
                        .transition(Transition::opacity())
                        .transition_motion(STEP, STEP),
                );
            }
            list = list.child(block.frame_motion(STEP).motion(COLOURS));
        }
        list
    }
}

/// A step's title: muted until the flow reaches it, red when it failed, and tinted under the
/// pointer when the step can be pressed.
fn title(t: &Theme, label: &str, state: StepState, selectable: bool) -> El {
    let color = match state {
        StepState::Upcoming => t.c.muted_foreground,
        StepState::Error => t.c.destructive,
        _ => t.c.foreground,
    };
    let e = text(label.to_owned()).key("title").font(medium(t.ty.sm)).color(color).motion(LABEL_COLOURS).a11y_hidden();
    if selectable { e.group_color(t.c.primary) } else { e }
}

/// The recessed track every marker and bar rests in.
fn track(t: &Theme, e: El) -> El {
    e.fill(t.ink(if t.dark { 0.08 } else { 0.07 })).box_shadow(inset(1.0, 2.0, black(0.06)))
}

/// The primary fill of a completed marker or bar.
fn filled(t: &Theme, e: El) -> El {
    match t.finish {
        Finish::Depth => e
            .fill(t.c.primary)
            .gradient(t.c.primary, mix(t.c.primary, Color::BLACK, 0.12))
            .box_shadow(inset(1.0, 0.0, white(0.2))),
        Finish::Flat => e.fill(t.c.primary),
    }
}

/// A step's round marker: its number, a check once complete, a spinner while it works, or an
/// exclamation mark when it failed.
fn indicator(t: &Theme, index: usize, state: StepState, loading: bool) -> El {
    let c = &t.c;
    let complete = state == StepState::Complete;
    let spinning = state == StepState::Current && loading;
    let mut e = row().key("indicator").size(CIRCLE, CIRCLE).center().radius(CIRCLE / 2.0).motion(COLOURS).a11y_hidden();
    let ink = match state {
        StepState::Upcoming => {
            e = track(t, e);
            t.ink(if t.dark { 0.45 } else { 0.5 })
        }
        StepState::Current => {
            // A raised knob: white on light, a lifted grey on dark.
            let (top, bottom) = if t.dark {
                (mix(c.input, c.foreground, 0.05), mix(c.muted, c.foreground, 0.04))
            } else {
                (Color::WHITE, mix(Color::WHITE, Color::BLACK, 0.05))
            };
            e = e.fill(bottom);
            if t.finish == Finish::Depth {
                e = e.gradient(top, bottom);
            }
            e = if t.dark {
                e.box_shadow(shadow(1.0, 4.0, 0.0, black(0.6))).box_shadow(shadow(0.0, 0.0, 1.0, white(0.1)))
            } else {
                e.box_shadow(shadow(1.0, 4.0, 0.0, black(0.25))).box_shadow(shadow(0.0, 0.0, 1.0, black(0.05)))
            };
            c.foreground
        }
        StepState::Error => {
            e = e.fill(c.destructive.alpha(0.1)).border(1.0, c.destructive.alpha(0.45));
            c.destructive
        }
        StepState::Complete => c.primary_foreground,
    };
    let layer = |child: El| child.absolute(0.0, 0.0).size(CIRCLE, CIRCLE);
    e.child(
        filled(t, layer(el()).radius(CIRCLE / 2.0))
            .opacity(if complete { 1.0 } else { 0.0 })
            .scale(if complete { 1.0 } else { 0.5 })
            .opacity_motion(STEP)
            .scale_motion(STEP),
    )
    .child(
        layer(row()).center().child(
            text((index + 1).to_string())
                .font(tabular(medium(t.ty.xs)))
                .color(ink)
                .opacity(if complete || spinning || state == StepState::Error { 0.0 } else { 1.0 })
                // `transition-opacity duration-150` on the default curve.
                .opacity_motion(css(150.0, ease::IN_OUT)),
        ),
    )
    // The check draws itself over 300 ms, 100 ms after the step completes, and goes at once
    // when the step is reopened.
    .child(layer(row()).center().child(if complete {
        icon(&icons::CHECK, 14.0)
            .key("check")
            .color(c.primary_foreground)
            .transition(Transition::asymmetric(Transition::draw(), Transition::none()))
            .transition_motion(STEP, Anim::INSTANT)
            .enter_delay(0.1)
    } else {
        el()
    }))
    .child(layer(row()).center().child(if spinning {
        icon(&icons::LOADER, 14.0).key("spinner").color(ink).looping(LoopSpec::rotation(1.0))
    } else if state == StepState::Error {
        icon(&ALERT, 14.0).key("alert").color(ink)
    } else {
        el()
    }))
}

/// A thin recessed bar that fills with the primary colour (or red when `failed`) once its step
/// is done, from its start (its top when `vertical`). `pending` runs a soft band along it while
/// the step before it works.
fn bar(t: &Theme, on: bool, failed: bool, pending: bool, vertical: bool) -> El {
    // The fill grows from the bar's start over 500 ms, and shrinks back the same way. Notra
    // scales it; here its frame grows, which runs on the exact curve.
    let amount = if on { 1.0 } else { 0.0 };
    let fill = el().key("fill").absolute(0.0, 0.0).radius(4.0).frame_motion(FILL);
    let fill = if vertical { fill.w_full().h_frac(amount) } else { fill.h_full().w_frac(amount) };
    let fill = if failed { fill.fill(t.c.destructive.alpha(0.7)) } else { filled(t, fill) };
    let mut e = track(t, el()).radius(4.0).clip_rounded(4.0).a11y_hidden().child(fill);
    if !vertical {
        // A band of light crosses a bar once as it fills: 30% of it wide, from 42% before its
        // start to 112%, in 900 ms on CSS ease-out, 150 ms after the step completes. The band
        // is always there, parked out of sight at one end of a strip that overhangs the bar on
        // both sides; filling moves it to the other end. So a bar that mounts already filled
        // stays still, as Notra's does, and emptying puts the band back at once.
        const STRIP: f32 = 1.84;
        let band = el()
            .key("sweep")
            .w_frac(0.3 / STRIP)
            .h_full()
            .fill(white(0.6))
            .mask_linear(FRAC_PI_2, [(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)])
            .frame_motion(if on { css(900.0, ease::CSS_OUT).delay(0.15) } else { Anim::INSTANT });
        let strip = row().w_frac(STRIP).h_full();
        let strip = if on { strip.justify_end() } else { strip.justify_start() };
        e = e.child(row().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).justify_center().child(strip.child(band)));
    }
    if pending {
        // While the step works, a soft band of the primary colour runs along the bar: 40% of
        // it wide, from 36% before its start to 96%, every 1.6 s on CSS ease-out. It starts
        // and ends outside the bar, so the loop has no seam.
        let band = el()
            .w_frac(0.4)
            .h_full()
            .fill(t.c.primary.alpha(0.55))
            .mask_linear(FRAC_PI_2, [(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)])
            .looping(LoopSpec::slide(1.6, [-0.9, 0.0], [2.4, 0.0]).easing(ease::CSS_OUT));
        e = e.child(row().key("pending").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).child(band));
    }
    e
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    struct App {
        step: usize,
    }

    fn steps() -> Vec<StepperStep> {
        vec![
            StepperStep::new("brand", "Brand"),
            StepperStep::new("competitors", "Competitors"),
            StepperStep::new("prompts", "Prompts"),
            StepperStep::new("review", "Review"),
        ]
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        col()
            .w(600.0)
            .padding(20.0)
            .gap(24.0)
            .child(Stepper::new("rail", steps(), s.step).on_change(|s: &mut App, i| s.step = i).build(&t))
            .child(
                Stepper::new("free", steps(), s.step)
                    .variant(StepperVariant::Dots)
                    .navigation(StepperNavigation::Free)
                    .on_change(|s: &mut App, i| s.step = i)
                    .build(&t),
            )
    }

    fn runtime(step: usize) -> Runtime<App> {
        let mut rt = Runtime::new(App { step }, view, (600.0, 200.0), Env::new(false, 2.0));
        rt.frame(0.0);
        rt
    }

    #[test]
    fn a_bar_fills_on_notras_500ms_curve_and_its_light_waits_out_of_sight_until_then() {
        let mut rt = runtime(1);
        let bar = rt.presented("connector-competitors").unwrap().0;
        let fill_width = |rt: &Runtime<App>| rt.presented("connector-competitors/fill").unwrap().0[2];
        let band_x = |rt: &Runtime<App>| rt.presented("connector-competitors/sweep").unwrap().0[0];
        assert!(fill_width(&rt) < 0.01, "an upcoming step's bar is empty");
        let parked = band_x(&rt);
        assert!(parked + 0.3 * bar[2] <= bar[0] + 0.01, "the band waits before the bar's start");
        // A bar that mounts already filled keeps its band parked past its end.
        let done = rt.presented("connector-brand").unwrap().0;
        let done_band = rt.presented("connector-brand/sweep").unwrap().0[0];
        assert!(done_band >= done[0] + done[2] - 0.01, "a filled bar's band rests past its end");

        rt.update(|s, _| s.step = 2);
        let mut widths = Vec::new();
        for _ in 0..36 {
            rt.frame(1.0 / 60.0);
            widths.push(fill_width(&rt) / bar[2]);
        }
        // cubic-bezier(0.22, 1, 0.36, 1) over 500 ms: 40% at 50 ms, 67% at 100 ms, 92% at 200 ms.
        for (frame, want) in [(3, 0.4011), (6, 0.674), (12, 0.9171)] {
            let got = widths[frame - 1];
            assert!((got - want).abs() < 0.04, "at frame {frame}: {got} full, Notra is at {want}");
        }
        assert!((widths[30] - 1.0).abs() < 1e-3, "full by 500 ms");
        // The light starts 150 ms later and is on its way across by 500 ms.
        let moving = band_x(&rt);
        assert!(moving > parked + 0.5 * bar[2], "the band is crossing: {parked} → {moving}");
    }

    fn tap(rt: &mut Runtime<App>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element keyed {key:?}"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
    }

    #[test]
    fn an_earlier_step_can_be_pressed_and_a_later_one_cannot() {
        let mut rt = runtime(2);
        tap(&mut rt, "rail/step-review");
        assert_eq!(rt.state.step, 2, "steps ahead are not selectable with back navigation");
        tap(&mut rt, "rail/step-brand");
        assert_eq!(rt.state.step, 0);
    }

    #[test]
    fn free_navigation_reaches_any_step() {
        let mut rt = runtime(0);
        tap(&mut rt, "free/step-review");
        assert_eq!(rt.state.step, 3);
    }

    #[test]
    fn steps_say_where_they_are_in_the_flow() {
        let rt = runtime(1);
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Brand, Completed"), "{tree}");
        assert!(tree.contains("Competitors, Current step"));
        assert!(tree.contains("Prompts"));
    }
}
