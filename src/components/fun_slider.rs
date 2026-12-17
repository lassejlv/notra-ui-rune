//! Fun Slider: slide to confirm, with a little face on the thumb that reacts as you drag, a
//! shimmering prompt, and a fill that becomes the status line while the work runs.

use std::f32::consts::FRAC_PI_2;

use rune::{
    Anim, Beat, Color, Drag, Easing, El, GridTrack, Icon, Key, KeyEvent, LiveRegion, LoopSpec, Phase, Sequence,
    Transition, Tx, col, el, icon, row, text,
};

use super::step_slider::step_slider_dots;
use crate::icons;
use crate::theme::{Finish, Theme, black, css, ease, inset, medium, mix, shadow, white};

/// The thumb's diameter, and the height of the track it rides in.
const THUMB: f32 = 32.0;
/// The share of the track the thumb must cross before letting go confirms.
const THRESHOLD: f32 = 0.85;

/// Where a slide-to-confirm is in its life.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FunSliderPhase {
    /// Waiting at the start, prompt showing.
    #[default]
    Idle,
    /// The thumb is held and has moved.
    Dragging,
    /// The thumb reached the end and the work is running.
    Pending,
    /// The work finished.
    Success,
    /// The work failed; the thumb is back at the start and the error shows.
    Error,
}

/// A fun slider's state, kept by the app. The slider moves it while the thumb is dragged and
/// sets `Pending` when the thumb lands; the app then calls [`Self::succeed`] or [`Self::fail`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FunSliderState {
    pub phase: FunSliderPhase,
    /// How far the thumb is along the track, 0 to 1.
    pub progress: f32,
}

impl FunSliderState {
    /// The work finished: the fill stays and shows the success line.
    pub fn succeed(&mut self) {
        *self = FunSliderState { phase: FunSliderPhase::Success, progress: 1.0 };
    }

    /// The work failed: the thumb springs home and the error line shows until [`Self::reset`]
    /// or the next grab. Notra holds it for 1.4 seconds.
    pub fn fail(&mut self) {
        *self = FunSliderState { phase: FunSliderPhase::Error, progress: 0.0 };
    }

    /// Back to the start, ready to slide again.
    pub fn reset(&mut self) {
        *self = FunSliderState::default();
    }

    /// Whether the slider ignores input: while the work runs and once it has finished.
    pub fn is_locked(&self) -> bool {
        matches!(self.phase, FunSliderPhase::Pending | FunSliderPhase::Success)
    }
}

/// The face on the thumb.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mood {
    Idle,
    Eager,
    Happy,
    Focus,
    Proud,
    Sad,
}

macro_rules! face {
    ($NAME:ident, $name:literal, $eyes:literal, $mouth:literal, $mouth_fill:literal) => {
        static $NAME: Icon = Icon {
            name: concat!("notra-fun-slider-", $name),
            view: 20.0,
            body: concat!(
                r#"<g fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d=""#,
                $eyes,
                r#""/><path d=""#,
                $mouth,
                r#"" fill=""#,
                $mouth_fill,
                r#""/></g>"#
            ),
        };
    };
}

face!(FACE_IDLE, "idle", "M7 8.2v1.4M13 8.2v1.4", "M8.6 12.3Q10 13.5 11.4 12.3", "none");
face!(
    FACE_EAGER,
    "eager",
    "M5.4 7.3 8.2 9 5.4 10.7M14.6 7.3 11.8 9l2.8 1.7",
    "M8.7 11.8h2.6Q11.3 13.9 10 13.9T8.7 11.8Z",
    "currentColor"
);
face!(FACE_HAPPY, "happy", "M5.8 9.6Q7 7.8 8.2 9.6M11.8 9.6Q13 7.8 14.2 9.6", "M8.2 12Q10 14.8 11.8 12", "none");
face!(FACE_FOCUS, "focus", "M6.2 8.4v1.4M12.2 8.4v1.4", "M9.1 12.8a0.9 0.9 0 1 0 1.8 0a0.9 0.9 0 1 0-1.8 0", "none");
face!(
    FACE_PROUD,
    "proud",
    "M5.8 9.6Q7 7.8 8.2 9.6M11.8 9.6Q13 7.8 14.2 9.6",
    "M8 11.6h4Q12 14.8 10 14.8T8 11.6Z",
    "currentColor"
);
face!(
    FACE_SAD,
    "sad",
    "M5.6 7.5 7.9 6.8M14.4 7.5 12.1 6.8M7 9.1v1.1M13 9.1v1.1",
    "M8.6 13.6Q10 12.3 11.4 13.6",
    "none"
);

static TEAR: Icon = Icon {
    name: "notra-fun-slider-tear",
    view: 20.0,
    body: r#"<path d="M14.6 10.4q0.9 1.3 0.9 1.9a0.9 0.9 0 0 1-1.8 0q0-0.6 0.9-1.9Z" fill="currentColor"/>"#,
};
static HEART: Icon = Icon {
    name: "notra-fun-slider-heart",
    view: 12.0,
    body: r#"<path d="M6 10.6S1 7.6 1 4.3A2.6 2.6 0 0 1 6 3a2.6 2.6 0 0 1 5 1.3c0 3.3-5 6.3-5 6.3Z" fill="currentColor"/>"#,
};
static STAR: Icon = Icon {
    name: "notra-fun-slider-star",
    view: 12.0,
    body: r#"<path d="M6 0.5 7.3 4.7 11.5 6 7.3 7.3 6 11.5 4.7 7.3 0.5 6 4.7 4.7Z" fill="currentColor"/>"#,
};

/// Notra's `ease-out`: `cubic-bezier(0.23, 1, 0.32, 1)`.
const OUT: Easing = ease::OUT;
/// The CSS keywords its keyframe animations name: every keyframe interval runs on the curve.
const KEY_OUT: Easing = ease::CSS_OUT;
const KEY_IN_OUT: Easing = Easing::EASE_IN_OUT;
/// The thumb springs home, and snaps to the end, on `--fun-slider-p 300ms` of [`OUT`].
const HOME: Anim = css(300.0, OUT);
/// The knob's `transition-[scale,rotate,..] duration-200 ease-out`.
const KNOB: Anim = css(200.0, OUT);
/// `fun-slider-roll-in`: a line rolls up 10 points out of a 2 point blur, in 360 ms.
const ROLL_IN: Anim = css(360.0, OUT);

/// `fun-slider-hint`, 3.2 s: the idle thumb leans 5 points toward the track at 82%, comes back,
/// and leans 2 more at 93%.
static HINT: [Beat; 6] = [
    Beat::new(0.0),
    Beat::new(2.432).easing(Easing::LINEAR),
    Beat::new(2.624).translate(5.0, 0.0).easing(KEY_IN_OUT),
    Beat::new(2.816).easing(KEY_IN_OUT),
    Beat::new(2.976).translate(2.0, 0.0).easing(KEY_IN_OUT),
    Beat::new(3.2).easing(KEY_IN_OUT),
];
/// `fun-slider-jump`, 540 ms: a crouch at 18%, the top of the jump at 45% leaning 12 degrees,
/// the landing at 70% and a small rebound at 85%. Notra squashes and stretches the thumb on
/// each axis; a beat has one scale, so these keep the travel and the lean and a hint of the squash.
static JUMP: [Beat; 6] = [
    Beat::new(0.0),
    Beat::new(0.0972).translate(0.0, 2.0).scale(0.96).easing(KEY_OUT),
    Beat::new(0.243).translate(0.0, -14.0).rotate(-0.2094).easing(KEY_OUT),
    Beat::new(0.378).scale(0.97).easing(KEY_OUT),
    Beat::new(0.459).scale(1.01).easing(KEY_OUT),
    Beat::new(0.54).easing(KEY_OUT),
];
/// `fun-slider-jelly`, 520 ms: the thumb wobbles as it locks in at the end, at 30%, 50% and 70%.
static JELLY: [Beat; 5] = [
    Beat::new(0.0),
    Beat::new(0.156).scale(1.12).easing(KEY_OUT),
    Beat::new(0.26).scale(0.9).easing(KEY_OUT),
    Beat::new(0.364).scale(1.04).easing(KEY_OUT),
    Beat::new(0.52).easing(KEY_OUT),
];
/// `fun-slider-shake`, 320 ms: the track shakes its head when the work fails.
static SHAKE: [Beat; 6] = [
    Beat::new(0.0),
    Beat::new(0.064).translate(-4.0, 0.0).easing(KEY_OUT),
    Beat::new(0.128).translate(4.0, 0.0).easing(KEY_OUT),
    Beat::new(0.192).translate(-4.0, 0.0).easing(KEY_OUT),
    Beat::new(0.256).translate(4.0, 0.0).easing(KEY_OUT),
    Beat::new(0.32).easing(KEY_OUT),
];
/// `fun-slider-hop`, 900 ms: one of the three dots after the pending line, up 3 points at 30%.
static HOP: [Beat; 4] = [
    Beat::new(0.0),
    Beat::new(0.27).translate(0.0, -3.0).easing(KEY_IN_OUT),
    Beat::new(0.54).easing(KEY_IN_OUT),
    Beat::new(0.9).easing(Easing::LINEAR),
];
/// `fun-slider-boing`, 260 ms: a new expression pops in from 70%, past full size at 60%.
static BOING: [Beat; 3] =
    [Beat::new(0.0).scale(0.7), Beat::new(0.156).scale(1.15).easing(OUT), Beat::new(0.26).scale(1.0).easing(OUT)];
/// `fun-slider-tear`, 900 ms on CSS ease-in: the tear falls 4 points as it fades, again and again.
static TEAR_FALL: [Beat; 2] =
    [Beat::new(0.0).opacity(1.0), Beat::new(0.9).translate(0.0, 4.0).opacity(0.0).easing(Easing::EASE_IN)];
/// The first 520 ms of pending keep the happy face (Notra's lock-in), then it gives way.
static LOCK_IN_OUT: [Beat; 3] =
    [Beat::new(0.0).opacity(1.0), Beat::new(0.52).opacity(1.0), Beat::new(0.521).opacity(0.0)];
/// `fun-slider-ripple`, 900 ms: a ring of light grows out to 520 points and fades.
static RIPPLE: [Beat; 2] = [Beat::new(0.0).scale(0.0).opacity(1.0), Beat::new(0.9).scale(1.0).opacity(0.0).easing(OUT)];
/// The ripple's reach, in points.
const RIPPLE_REACH: f32 = 520.0;

/// A heart or star that floats off the slider once it lands: where it starts along the track
/// (a share of the width, or from the thumb when `None`), where it drifts to, and its tint.
struct Spark {
    heart: bool,
    at: Option<f32>,
    tone: u8,
    delay: f64,
    beats: &'static [Beat],
}

macro_rules! float {
    ($dx:expr, $dy:expr, $rot:expr) => {
        &[
            // `fun-slider-float`, 800 ms. The drift and the turn are one out-quint move over the
            // whole flight, so a spark is 64% of the way at the 18% keyframe and all but there
            // at 70%; it pops to 115% at 18% and fades over the last 30%.
            Beat::new(0.0).opacity(0.0).scale(0.2),
            Beat::new(0.144)
                .opacity(1.0)
                .scale(1.15)
                .translate($dx * 0.636, $dy * 0.636)
                .rotate($rot * 0.636)
                .easing(OUT),
            Beat::new(0.56)
                .opacity(1.0)
                .scale(0.804)
                .translate($dx * 0.995, $dy * 0.995)
                .rotate($rot * 0.995)
                .easing(OUT),
            Beat::new(0.8).opacity(0.0).scale(0.8).translate($dx, $dy).rotate($rot).easing(OUT),
        ]
    };
}

static SPARKS: [Spark; 10] = [
    Spark { heart: true, at: Some(0.10), tone: 0, delay: 0.0, beats: float!(-8.0, -34.0, -0.31) },
    Spark { heart: false, at: Some(0.20), tone: 1, delay: 0.06, beats: float!(4.0, 26.0, 0.7) },
    Spark { heart: true, at: Some(0.31), tone: 2, delay: 0.12, beats: float!(6.0, -42.0, 0.21) },
    Spark { heart: false, at: Some(0.42), tone: 3, delay: 0.03, beats: float!(-6.0, -30.0, -0.52) },
    Spark { heart: true, at: Some(0.50), tone: 0, delay: 0.09, beats: float!(0.0, -48.0, 0.0) },
    Spark { heart: false, at: Some(0.58), tone: 2, delay: 0.15, beats: float!(8.0, 24.0, 0.61) },
    Spark { heart: true, at: Some(0.68), tone: 1, delay: 0.04, beats: float!(-4.0, -38.0, -0.17) },
    Spark { heart: true, at: None, tone: 0, delay: 0.21, beats: float!(-16.0, -40.0, -0.42) },
    Spark { heart: true, at: None, tone: 0, delay: 0.25, beats: float!(2.0, -50.0, 0.1) },
    Spark { heart: false, at: None, tone: 1, delay: 0.29, beats: float!(14.0, -34.0, 0.52) },
];

/// `fun-slider-roll-in`: up 10 points, out of a 2 point blur, fading in.
fn roll_in() -> Transition {
    Transition::offset(0.0, 10.0).combined(Transition::opacity()).combined(Transition::blur(2.0))
}

type Wire = Box<dyn FnOnce(El) -> El>;

/// Slide to confirm. The app keeps a [`FunSliderState`] and passes it in; [`FunSlider::bind`]
/// lets the slider move it and tells the app when the thumb lands.
/// A tactile slider with a springy track and value readout.
///
/// ```
/// use notra_ui::{FunSlider, FunSliderState, Theme};
///
/// let t = Theme::notra(false);
/// let state = FunSliderState::default();
/// let _el = FunSlider::new("volume", "Volume", &state).build(&t);
/// ```
#[must_use]
pub struct FunSlider {
    key: String,
    label: String,
    pending_label: String,
    success_label: String,
    error_label: String,
    detail: Option<String>,
    hint: String,
    threshold: f32,
    disabled: bool,
    state: FunSliderState,
    wire: Option<Wire>,
}

impl FunSlider {
    /// A slider keyed `key` with `label` as its prompt, such as "Slide to publish".
    pub fn new(key: impl Into<String>, label: impl Into<String>, state: &FunSliderState) -> FunSlider {
        FunSlider {
            key: key.into(),
            label: label.into(),
            pending_label: "Working".to_owned(),
            success_label: "Done".to_owned(),
            error_label: "Something went wrong".to_owned(),
            detail: None,
            hint: "Drag to the end, or press Enter".to_owned(),
            threshold: THRESHOLD,
            disabled: false,
            state: *state,
            wire: None,
        }
    }

    /// Shown in the filled track while the work runs.
    pub fn pending_label(mut self, label: impl Into<String>) -> Self {
        self.pending_label = label.into();
        self
    }

    /// Shown with a check mark once the work has finished.
    pub fn success_label(mut self, label: impl Into<String>) -> Self {
        self.success_label = label.into();
        self
    }

    /// Shown on the track when the work failed.
    pub fn error_label(mut self, label: impl Into<String>) -> Self {
        self.error_label = label.into();
        self
    }

    /// A short detail after the success label, such as a version number.
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// What a screen reader says about the gesture.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }

    /// The share of the track the thumb must cross before letting go confirms (0.85 unless set).
    pub fn threshold(mut self, threshold: f32) -> Self {
        self.threshold = threshold.clamp(0.05, 1.0);
        self
    }

    /// Dims the slider and ignores input.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Connects the slider to the app: `state` finds the [`FunSliderState`] the slider moves
    /// while the thumb is dragged, and `on_confirm` runs once the thumb lands at the end (or on
    /// Enter), with the state already `Pending`. Start the work there, then call
    /// [`FunSliderState::succeed`] or [`FunSliderState::fail`] when it settles.
    pub fn bind<S: 'static>(
        mut self,
        state: impl Fn(&mut S) -> &mut FunSliderState + Clone + 'static,
        on_confirm: impl Fn(&mut S, &mut Tx) + Clone + 'static,
    ) -> Self {
        let threshold = self.threshold;
        let (key_state, key_confirm) = (state.clone(), on_confirm.clone());
        self.wire = Some(Box::new(move |e: El| {
            e.on_drag(move |s: &mut S, d: &mut Drag, tx: &mut Tx| {
                let st = state(s);
                if st.is_locked() {
                    return;
                }
                let travel = (d.w - THUMB).max(1.0);
                match d.phase {
                    Phase::Down => {
                        // Only a press on the thumb starts a slide; `data` remembers it.
                        d.data = if d.start_x <= THUMB + 8.0 { 1.0 } else { 0.0 };
                        if d.data > 0.0 && st.phase == FunSliderPhase::Error {
                            st.reset();
                        }
                    }
                    Phase::Move if d.data > 0.0 => {
                        let moved = d.x - d.start_x;
                        if st.phase != FunSliderPhase::Dragging && moved.abs() < 3.0 {
                            return;
                        }
                        st.phase = FunSliderPhase::Dragging;
                        st.progress = (moved / travel).clamp(0.0, 1.0);
                    }
                    Phase::Up if d.data > 0.0 && st.phase == FunSliderPhase::Dragging => {
                        if st.progress >= threshold && !d.cancelled() {
                            *st = FunSliderState { phase: FunSliderPhase::Pending, progress: 1.0 };
                            on_confirm(s, tx);
                        } else {
                            st.reset();
                        }
                    }
                    _ => {}
                }
            })
            .on_key(move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
                let go = match &ev.key {
                    Key::Enter => true,
                    Key::Text(t) => t == " ",
                    _ => false,
                };
                let st = key_state(s);
                if !go || st.is_locked() || st.phase == FunSliderPhase::Dragging {
                    return false;
                }
                *st = FunSliderState { phase: FunSliderPhase::Pending, progress: 1.0 };
                key_confirm(s, tx);
                true
            })
        }));
        self
    }

    fn mood(&self) -> Mood {
        match self.state.phase {
            FunSliderPhase::Error => Mood::Sad,
            FunSliderPhase::Success => Mood::Proud,
            FunSliderPhase::Pending => Mood::Focus,
            _ if self.state.progress >= self.threshold => Mood::Happy,
            FunSliderPhase::Dragging => Mood::Eager,
            _ => Mood::Idle,
        }
    }

    /// Builds the slider.
    pub fn build(self, t: &Theme) -> El {
        let c = &t.c;
        let phase = self.state.phase;
        let filled = matches!(phase, FunSliderPhase::Pending | FunSliderPhase::Success);
        let p = if filled { 1.0 } else { self.state.progress.clamp(0.0, 1.0) };
        let mood = self.mood();
        let on_fill = c.primary_foreground;
        let muted = t.ink(if t.dark { 0.45 } else { 0.5 });

        // The prompt sits under the fill, so a fast flick never shows letters on top of it.
        let mut prompt = row()
            .key("prompt")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .pl(THUMB)
            .center()
            .opacity(if filled { 0.0 } else { 1.0 })
            .motion(t.motion.control)
            .a11y_hidden();
        let prompt_font = t.ty.sm.tracking(-0.14);
        prompt = if phase == FunSliderPhase::Error {
            prompt.child(
                text(self.error_label.clone())
                    .key("error")
                    .font(prompt_font)
                    .color(c.destructive)
                    .truncate()
                    .transition(roll_in())
                    .transition_motion(ROLL_IN, Anim::INSTANT)
                    .enter_delay(0.2),
            )
        } else {
            let shimmering = phase == FunSliderPhase::Idle && p == 0.0 && !self.disabled;
            prompt.child(shimmer_label(&self.label, prompt_font, muted, c.foreground, shimmering))
        };

        // The fill ends at the thumb's far edge and fades in over its first points of travel,
        // so a sliver of it never peeks out beside the resting thumb.
        let mut fill = el()
            .key("fill")
            .grid_place(0, 2, 0, 1)
            .h(THUMB)
            .radius(THUMB / 2.0)
            .opacity(if filled { 1.0 } else { (p * 22.0 - 0.5).clamp(0.0, 1.0) })
            .frame_motion(HOME)
            .opacity_motion(HOME)
            .a11y_hidden();
        fill = match t.finish {
            Finish::Depth => fill
                .fill(c.primary)
                .gradient(c.primary, mix(c.primary, Color::BLACK, 0.12))
                .box_shadow(inset(1.0, 0.0, white(0.2))),
            Finish::Flat => fill.fill(c.primary),
        };
        fill = fill.clip_rounded(THUMB / 2.0).child(
            step_slider_dots(el().pin(Some(0.0), Some(1.0), Some(0.0), Some(0.0)), on_fill.alpha(0.18))
                .frame_motion(HOME)
                .a11y_hidden(),
        );
        if phase == FunSliderPhase::Pending {
            // `fun-slider-sweep`, 1.2 s on CSS ease-out: a band of brighter dots, 30% of the fill
            // wide, crosses it from 42% before the start to 112% while the work runs. It starts
            // and ends out of sight, so the loop has no seam.
            let band = step_slider_dots(el().w_frac(0.3).h_full().mt(1.0), on_fill.alpha(0.9))
                .mask_linear(FRAC_PI_2, [(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)])
                .looping(LoopSpec::slide(1.2, [-1.4, 0.0], [3.733_333, 0.0]).easing(KEY_OUT));
            fill = fill
                .child(row().key("sweep").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).child(band).a11y_hidden());
        }

        if matches!(phase, FunSliderPhase::Pending | FunSliderPhase::Success) {
            // A ring of light spreads over the fill as the thumb locks in (from its end) and
            // again when the work lands (from the middle). Notra draws it in the dot texture;
            // here it is a soft ring. Reduce Motion lands it at its end, which is invisible.
            let from_middle = phase == FunSliderPhase::Success;
            let ring = el()
                .key(if from_middle { "ripple-success" } else { "ripple-pending" })
                .size(RIPPLE_REACH * 2.0, RIPPLE_REACH * 2.0)
                .radius(RIPPLE_REACH)
                .radial_gradient(
                    [0.5, 0.5],
                    RIPPLE_REACH,
                    [
                        (0.0, on_fill.alpha(0.0)),
                        (0.892, on_fill.alpha(0.0)),
                        (0.961, on_fill.alpha(0.5)),
                        (1.0, on_fill.alpha(0.0)),
                    ],
                )
                .sequence(Sequence::new(&RIPPLE));
            let holder = row().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).center_y().a11y_hidden();
            // A zero-size anchor at the ripple's origin; the ring overflows it evenly.
            let anchor = el().size(0.0, 0.0).center().child(ring);
            fill = fill.child(if from_middle {
                holder.justify_center().child(anchor)
            } else {
                holder.justify_end().child(anchor)
            });
        }

        // The status line inside the full fill; each new line rolls up into place.
        let status_font = medium(t.ty.sm);
        let mut status = row()
            .key("status")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .pl(16.0)
            .pr(40.0)
            .center()
            .clip_y()
            .live_region(LiveRegion::Polite);
        match phase {
            FunSliderPhase::Pending => {
                let mut dots = row().gap(2.0).pt(4.0).a11y_hidden();
                for (i, delay) in [0.0, 0.12, 0.24].into_iter().enumerate() {
                    dots = dots.child(
                        el().key(format!("hop-{i}"))
                            .size(4.0, 4.0)
                            .radius(2.0)
                            .fill(on_fill)
                            .sequence(Sequence::new(&HOP).delay(delay).repeating()),
                    );
                }
                status = status.child(
                    row()
                        .key("pending")
                        .gap(8.0)
                        .center_y()
                        .transition(roll_in())
                        .transition_motion(ROLL_IN, Anim::INSTANT)
                        .enter_delay(0.15)
                        .child(text(self.pending_label.clone()).font(status_font).color(on_fill).truncate())
                        .child(dots),
                );
            }
            FunSliderPhase::Success => {
                let mut line = row()
                    .key("success")
                    .gap(8.0)
                    .center_y()
                    .transition(roll_in())
                    .transition_motion(ROLL_IN, Anim::INSTANT)
                    // `fun-slider-check`: the tick draws itself in 280 ms, 100 ms after it appears.
                    .child(
                        icon(&icons::CHECK, 16.0)
                            .color(on_fill)
                            .transition(Transition::draw())
                            .transition_motion(css(280.0, OUT), Anim::INSTANT)
                            .enter_delay(0.1)
                            .a11y_hidden(),
                    )
                    .child(text(self.success_label.clone()).font(status_font).color(on_fill).truncate());
                if let Some(detail) = &self.detail {
                    line = line.child(text(detail.clone()).font(t.ty.xs).color(on_fill.alpha(0.6)));
                }
                status = status.child(line);
            }
            FunSliderPhase::Error => {
                // Announced, not drawn: the prompt shows the error.
                status = status.label(self.error_label.clone());
            }
            _ => {}
        }

        // The thumb, with its face. A white knob in both themes, so the face needs a dark ink.
        let mut ink = mix(Color::BLACK.mix(Color::WHITE, 0.012), c.primary, 0.7);
        if ink.luminance() > 0.35 {
            ink = mix(Color::BLACK, Color::WHITE, 0.12);
        }
        if self.disabled {
            ink = black(0.5);
        }
        let blush = match (mood, phase) {
            (Mood::Sad, _) => 0.0,
            (_, FunSliderPhase::Dragging) => 0.45 + p * 0.55,
            (_, FunSliderPhase::Pending | FunSliderPhase::Success) => 1.0,
            _ => 0.45,
        };
        let pink = mix(c.destructive, Color::WHITE, 0.45);
        let cheek = |x: f32| {
            // `transition-opacity duration-200` on the default curve.
            el().absolute(x, 13.08)
                .size(3.6, 2.16)
                .radius(1.08)
                .fill(pink)
                .opacity(blush)
                .opacity_motion(css(200.0, ease::IN_OUT))
        };
        let (glyph, name) = match mood {
            Mood::Idle => (&FACE_IDLE, "idle"),
            Mood::Eager => (&FACE_EAGER, "eager"),
            Mood::Happy => (&FACE_HAPPY, "happy"),
            Mood::Focus => (&FACE_FOCUS, "focus"),
            Mood::Proud => (&FACE_PROUD, "proud"),
            Mood::Sad => (&FACE_SAD, "sad"),
        };
        // A fresh element per mood, so every change of expression boings.
        let expression = |glyph: &'static Icon, name: &str| {
            el().key(format!("face-{name}"))
                .absolute(0.0, 0.0)
                .size(24.0, 24.0)
                .child(icon(glyph, 24.0).color(ink))
                .transition(Transition::none())
                .sequence(Sequence::new(&BOING))
        };
        let mut expressions = Vec::new();
        if phase == FunSliderPhase::Pending {
            // Notra keeps the happy face for the 520 ms the thumb takes to lock in, then the
            // face turns to watch the status line. No timer: the happy face fades on a
            // sequence and the watching one waits out the same 520 ms before it boings in.
            expressions.push(
                el().key("lock-in")
                    .absolute(0.0, 0.0)
                    .size(24.0, 24.0)
                    .child(icon(&FACE_HAPPY, 24.0).color(ink))
                    .transition(Transition::none())
                    .sequence(Sequence::new(&LOCK_IN_OUT)),
            );
            expressions.push(
                el().key("face-focus")
                    .absolute(0.0, 0.0)
                    .size(24.0, 24.0)
                    .child(icon(glyph, 24.0).color(ink))
                    .transition(Transition::none())
                    .sequence(Sequence::new(&BOING).delay(0.52))
                    .opacity_motion(Anim::INSTANT)
                    .transition(Transition::opacity())
                    .transition_motion(Anim::INSTANT, Anim::INSTANT)
                    .enter_delay(0.52),
            );
        } else {
            let mut e = expression(glyph, name);
            if mood == Mood::Sad {
                e = e.child(
                    icon(&TEAR, 24.0)
                        .absolute(0.0, 0.0)
                        .color(mix(c.info, Color::WHITE, 0.4))
                        .sequence(Sequence::new(&TEAR_FALL).repeating()),
                );
            }
            expressions.push(e);
        }
        let face = el().key("face").size(24.0, 24.0).child(cheek(4.08)).child(cheek(16.32)).children(expressions);

        let mut knob = row()
            .key("knob")
            .size(THUMB, THUMB)
            .center()
            .radius(THUMB / 2.0)
            .fill(Color::WHITE)
            .box_shadow(shadow(1.0, 4.0, 0.0, black(0.25)))
            .box_shadow(shadow(0.0, 0.0, 1.0, black(0.05)))
            .focus_ring(3.0, 0.0, c.ring.alpha(0.4))
            .scale(if phase == FunSliderPhase::Dragging { 0.96 } else { 1.0 })
            .scale_motion(KNOB)
            .child(face);
        if t.finish == Finish::Depth {
            knob = knob.gradient(Color::WHITE, mix(Color::WHITE, Color::BLACK, 0.05));
        }
        knob = match phase {
            FunSliderPhase::Idle if !self.disabled && p == 0.0 => knob.sequence(Sequence::new(&HINT).repeating()),
            FunSliderPhase::Pending => knob.sequence(Sequence::new(&JELLY).release()),
            FunSliderPhase::Success => knob.sequence(Sequence::new(&JUMP).release()),
            _ => knob,
        };
        let thumb =
            el().key("thumb").grid_place(1, 1, 0, 1).size(THUMB, THUMB).frame_motion(HOME).child(knob).a11y_hidden();

        let mut track = el()
            .key(self.key.clone())
            .w_full()
            .h(THUMB)
            .grid_columns(&[
                GridTrack::new(0.0, p * 2.0),
                GridTrack::fixed(THUMB),
                GridTrack::new(0.0, (1.0 - p) * 2.0),
            ])
            .role("button")
            .label(self.label.clone())
            .description(self.hint.clone())
            .busy(phase == FunSliderPhase::Pending)
            .disabled(self.disabled)
            .focusable(!self.disabled && !self.state.is_locked())
            .no_focus_ring()
            .child(prompt)
            .child(fill)
            .child(status);
        if phase == FunSliderPhase::Success {
            let tones = [
                pink,
                mix(c.warning, Color::WHITE, 0.35),
                mix(c.primary, Color::WHITE, 0.3),
                mix(c.info, Color::WHITE, 0.4),
            ];
            let mut sparks = row().key("sparks").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).inert().a11y_hidden();
            for (i, spark) in SPARKS.iter().enumerate() {
                let glyph = icon(if spark.heart { &HEART } else { &STAR }, 10.0)
                    .key(format!("spark-{i}"))
                    .color(tones[spark.tone as usize])
                    .sequence(Sequence::new(spark.beats).delay(spark.delay));
                // Each spark starts at a share of the track, or over the thumb at its end.
                let slot = match spark.at {
                    Some(at) => row()
                        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .center_y()
                        .child(el().w_frac(at))
                        .child(glyph.ml(-5.0)),
                    None => row()
                        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .center_y()
                        .justify_end()
                        .child(glyph.mr(THUMB / 2.0 - 5.0)),
                };
                sparks = sparks.child(slot);
            }
            track = track.child(sparks);
        }
        track = track.child(thumb);
        if let (Some(wire), false) = (self.wire, self.disabled) {
            track = wire(track);
        }

        let mut trough = col()
            .key(format!("{}-track", self.key))
            .w_full()
            .h(THUMB + 8.0)
            .padding(4.0)
            .radius((THUMB + 8.0) / 2.0)
            .fill(t.ink(0.06))
            .box_shadow(inset(1.0, 2.0, black(if t.dark { 0.3 } else { 0.06 })))
            .child(track);
        if phase == FunSliderPhase::Error {
            trough = trough.sequence(Sequence::new(&SHAKE).release());
        }
        if self.disabled {
            trough = trough.opacity(0.5);
        }
        trough
    }
}

/// `label` in `base`, with a soft band of `bright` crossing it every 2.4 seconds while `on`.
/// The band is a clipped window that slides across while the bright copy of the text inside it
/// slides back by the same amount, so the letters stay put and only the light moves. The window
/// starts and ends wholly outside the text, so the loop point shows nothing.
fn shimmer_label(label: &str, font: rune::TextStyle, base: Color, bright: Color, on: bool) -> El {
    const BAND: f32 = 0.4; // of the label's width
    const PERIOD: f64 = 2.4;
    let mut wrap = row().key("label").shrink().child(text(label.to_owned()).font(font).color(base).truncate());
    if on {
        let lit = text(label.to_owned())
            .font(font)
            .color(bright)
            .w_frac(1.0 / BAND)
            .looping(LoopSpec::slide(PERIOD, [BAND, 0.0], [-1.0, 0.0]).easing(Easing::LINEAR));
        let window = row()
            .w_frac(BAND)
            .h_full()
            .clip_x()
            .mask_linear(FRAC_PI_2, [(0.0, 0.0), (0.5, 1.0), (1.0, 0.0)])
            .child(lit)
            .looping(LoopSpec::slide(PERIOD, [-1.0, 0.0], [1.0 / BAND, 0.0]).easing(Easing::LINEAR));
        wrap = wrap.child(row().key("shimmer").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).clip_x().child(window));
    }
    wrap
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Mods, Runtime};

    #[derive(Default)]
    struct App {
        slider: FunSliderState,
        confirmed: u32,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        col().w(360.0).padding(20.0).child(
            FunSlider::new("publish", "Slide to publish", &s.slider)
                .pending_label("Publishing")
                .success_label("Published")
                .bind(|s: &mut App| &mut s.slider, |s: &mut App, _: &mut Tx| s.confirmed += 1)
                .build(&t),
        )
    }

    fn runtime() -> Runtime<App> {
        let mut rt = Runtime::new(App::default(), view, (360.0, 100.0), Env::new(false, 2.0));
        rt.frame(0.0);
        rt
    }

    fn settle(rt: &mut Runtime<App>) {
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
    }

    #[test]
    fn dragging_the_thumb_to_the_end_confirms_once() {
        let mut rt = runtime();
        let (x, y) = rt.find("thumb").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_move(x + 120.0, y);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.slider.phase, FunSliderPhase::Dragging);
        assert!(rt.state.slider.progress > 0.3 && rt.state.slider.progress < 0.6);
        rt.pointer_move(x + 400.0, y);
        rt.pointer_up(x + 400.0, y);
        settle(&mut rt);
        assert_eq!(rt.state.slider.phase, FunSliderPhase::Pending);
        assert_eq!(rt.state.confirmed, 1);
        assert!(rt.find("pending").is_some(), "the pending line shows");
    }

    #[test]
    fn letting_go_early_springs_home_without_confirming() {
        let mut rt = runtime();
        let (x, y) = rt.find("thumb").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_move(x + 100.0, y);
        rt.pointer_up(x + 100.0, y);
        settle(&mut rt);
        assert_eq!(rt.state.slider, FunSliderState::default());
        assert_eq!(rt.state.confirmed, 0);
        let (home, _) = rt.find("thumb").unwrap();
        assert!((home - x).abs() < 0.5, "the thumb is back at the start");
    }

    #[test]
    fn the_thumb_follows_the_pointer_at_once_and_goes_home_on_notras_300ms_curve() {
        let mut rt = runtime();
        let x_of = |rt: &Runtime<App>| rt.presented("thumb").unwrap().0[0];
        let home = x_of(&rt);
        let (x, y) = rt.find("thumb").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_move(x + 100.0, y);
        rt.frame(1.0 / 60.0);
        let held = x_of(&rt);
        assert!((held - home - 100.0).abs() < 1.0, "a drag is not eased: {home} → {held}");
        rt.pointer_up(x + 100.0, y);
        let mut samples = Vec::new();
        for _ in 0..24 {
            rt.frame(1.0 / 60.0);
            samples.push(x_of(&rt));
        }
        // cubic-bezier(0.23, 1, 0.32, 1): 60% of the way home at 50 ms, 88% at 100 ms, 97% at 150 ms.
        for (frame, want) in [(3, 0.6022), (6, 0.8769), (9, 0.966)] {
            let got = (held - samples[frame - 1]) / (held - home);
            assert!((got - want).abs() < 0.04, "at frame {frame}: {got} of the way home, Notra is at {want}");
        }
        assert!((samples[18] - home).abs() < 0.01, "home by 300 ms");
    }

    #[test]
    fn a_press_on_the_track_away_from_the_thumb_does_nothing() {
        let mut rt = runtime();
        let (x, y) = rt.find("thumb").unwrap();
        rt.pointer_down(x + 200.0, y);
        rt.pointer_move(x + 320.0, y);
        rt.pointer_up(x + 320.0, y);
        settle(&mut rt);
        assert_eq!(rt.state.slider, FunSliderState::default());
    }

    #[test]
    fn enter_confirms_from_the_keyboard_and_success_names_itself() {
        let mut rt = runtime();
        rt.update(|_, tx| tx.focus("publish", true));
        rt.frame(0.0);
        rt.key(KeyEvent { key: Key::Enter, mods: Mods::default() });
        settle(&mut rt);
        assert_eq!(rt.state.slider.phase, FunSliderPhase::Pending);
        assert_eq!(rt.state.confirmed, 1);
        rt.update(|s, _| s.slider.succeed());
        settle(&mut rt);
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Slide to publish"), "the control is named");
        assert!(tree.contains("Published"), "the result is announced: {tree}");
    }
}
