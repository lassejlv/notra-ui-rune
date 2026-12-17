//! Agent Spinner: the nine-dot agent mark, whose dots light up by what the agent is doing.

use rune::{Beat, Color, Easing, El, Sequence, el};

use crate::theme::Theme;

/// How the mark moves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AgentSpinnerVariant {
    /// A light circling the outer ring: thinking or writing.
    #[default]
    Orbit,
    /// A sweep from the top row down: reading.
    Scan,
    /// The ring fills clockwise, then the centre pops: ticking things off.
    Check,
    /// A light running down the middle column: sending something down a branch.
    Commit,
}

/// One dot of the mark on its 24-unit grid; `orbit` is its clockwise place on the outer ring.
struct Dot {
    cx: f32,
    cy: f32,
    r: f32,
    orbit: Option<u8>,
}

const DOTS: [Dot; 9] = [
    Dot { cx: 12.0, cy: 12.0, r: 2.9, orbit: None },
    Dot { cx: 12.0, cy: 5.0, r: 2.1, orbit: Some(0) },
    Dot { cx: 19.0, cy: 12.0, r: 2.1, orbit: Some(2) },
    Dot { cx: 12.0, cy: 19.0, r: 2.1, orbit: Some(4) },
    Dot { cx: 5.0, cy: 12.0, r: 2.1, orbit: Some(6) },
    Dot { cx: 5.0, cy: 5.0, r: 1.35, orbit: Some(7) },
    Dot { cx: 19.0, cy: 5.0, r: 1.35, orbit: Some(1) },
    Dot { cx: 19.0, cy: 19.0, r: 1.35, orbit: Some(3) },
    Dot { cx: 5.0, cy: 19.0, r: 1.35, orbit: Some(5) },
];

/// One cycle of orbit, scan and commit, in seconds. Check runs two.
const CYCLE: f64 = 1.2;

const fn beat(at: f64, opacity: f32, scale: f32) -> Beat {
    Beat::new(at).opacity(opacity).scale(scale).easing(Easing::EASE_IN_OUT)
}

// Every sequence starts and ends on its resting pose, so a loop has no seam and a dot that
// waits its turn (a sequence's delay holds the first beat) looks as it does between flashes.
const ORBIT_DOT: &[Beat] =
    &[beat(0.0, 0.3, 0.82), beat(0.144, 1.0, 1.18), beat(0.48, 0.3, 0.82), beat(CYCLE, 0.3, 0.82)];
const ORBIT_CORE: &[Beat] = &[beat(0.0, 0.7, 0.86), beat(0.6, 1.0, 1.0), beat(CYCLE, 0.7, 0.86)];
const SCAN_DOT: &[Beat] =
    &[beat(0.0, 0.35, 0.85), beat(0.3, 1.0, 1.1), beat(0.84, 0.35, 0.85), beat(CYCLE, 0.35, 0.85)];
const CHECK_DOT: &[Beat] = &[
    beat(0.0, 0.25, 0.85),
    beat(0.144, 1.0, 1.25),
    beat(0.288, 1.0, 1.0),
    beat(1.32, 1.0, 1.0),
    beat(1.632, 0.25, 0.85),
    beat(2.0 * CYCLE, 0.25, 0.85),
];
const CHECK_CORE: &[Beat] = &[
    beat(0.0, 0.55, 0.85),
    beat(0.72, 0.55, 0.85),
    beat(1.008, 1.0, 1.2),
    beat(1.44, 0.55, 0.85),
    beat(2.0 * CYCLE, 0.55, 0.85),
];
const COMMIT_DOT: &[Beat] =
    &[beat(0.0, 0.3, 0.85), beat(0.24, 1.0, 1.2), beat(0.66, 0.3, 0.85), beat(CYCLE, 0.3, 0.85)];

/// What a dot does in a variant: a sequence and how far into the cycle it starts, or a fixed
/// opacity for a dot that sits the motion out.
enum DotMotion {
    Play(&'static [Beat], f64),
    Rest(f32),
}

fn dot_motion(dot: &Dot, variant: AgentSpinnerVariant) -> DotMotion {
    // Top row 0, middle row a half, bottom row 1.
    let line = f64::from((dot.cy - 5.0) / 14.0);
    match (variant, dot.orbit) {
        (AgentSpinnerVariant::Orbit, None) => DotMotion::Play(ORBIT_CORE, 0.0),
        (AgentSpinnerVariant::Orbit, Some(o)) => DotMotion::Play(ORBIT_DOT, f64::from(o) * CYCLE / 8.0),
        (AgentSpinnerVariant::Scan, _) => DotMotion::Play(SCAN_DOT, line * 0.42),
        (AgentSpinnerVariant::Check, None) => DotMotion::Play(CHECK_CORE, 0.0),
        (AgentSpinnerVariant::Check, Some(o)) => DotMotion::Play(CHECK_DOT, f64::from(o) * 0.12),
        (AgentSpinnerVariant::Commit, _) if dot.cx == 12.0 => DotMotion::Play(COMMIT_DOT, line * 0.36),
        (AgentSpinnerVariant::Commit, _) => DotMotion::Rest(0.15),
    }
}

/// An animated status spinner for agent activity.
///
/// ```
/// use notra_ui::{AgentSpinner, Theme};
///
/// let t = Theme::notra(false);
/// let _el = AgentSpinner::new().active(true).build(&t);
/// ```
#[must_use]
pub struct AgentSpinner {
    variant: AgentSpinnerVariant,
    active: bool,
    size: f32,
    color: Option<Color>,
    label: Option<String>,
}

impl AgentSpinner {
    /// The mark at 16 points, orbiting.
    pub fn new() -> AgentSpinner {
        AgentSpinner { variant: AgentSpinnerVariant::Orbit, active: true, size: 16.0, color: None, label: None }
    }

    pub fn variant(mut self, variant: AgentSpinnerVariant) -> Self {
        self.variant = variant;
        self
    }

    /// `false` stops the motion and shows the still mark.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// The side of the mark in points. 16 unless set.
    pub fn size(mut self, points: f32) -> Self {
        if points.is_finite() && points > 0.0 {
            self.size = points;
        }
        self
    }

    /// The dots' colour. The foreground colour unless set.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Announces the spinner as an image with this name. Without one it is decoration, hidden
    /// from assistive technology.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let ink = self.color.unwrap_or(t.c.foreground);
        let k = self.size / 24.0;
        let mut mark = el().key("agent-spinner").size(self.size, self.size);
        for (i, dot) in DOTS.iter().enumerate() {
            let d = dot.r * 2.0 * k;
            let mut e = el()
                .key(format!("dot-{i}"))
                .absolute((dot.cx - dot.r) * k, (dot.cy - dot.r) * k)
                .size(d, d)
                .radius(d / 2.0)
                .fill(ink)
                .a11y_hidden();
            if self.active {
                e = match dot_motion(dot, self.variant) {
                    DotMotion::Play(beats, offset) => e.sequence(Sequence::new(beats).delay(offset).repeating()),
                    DotMotion::Rest(opacity) => e.opacity(opacity),
                };
            }
            mark = mark.child(e);
        }
        match self.label {
            Some(label) => mark.role("img").label(label),
            None => mark.a11y_hidden(),
        }
    }
}

impl Default for AgentSpinner {
    fn default() -> Self {
        AgentSpinner::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime, col};

    fn view(active: &bool, _: &mut Cx<bool>) -> El {
        let t = Theme::notra(false);
        col().padding(20.0).child(AgentSpinner::new().active(*active).label("Thinking").build(&t))
    }

    #[test]
    fn the_light_moves_round_the_ring_and_the_mark_is_named() {
        let mut rt = Runtime::new(true, view, (120.0, 80.0), Env::new(false, 2.0));
        rt.frame(0.0);
        assert!(rt.accessibility_json().to_string().contains("Thinking"));
        let opacity = |rt: &Runtime<bool>, i: usize| rt.presented(&format!("agent-spinner/dot-{i}")).expect("dot").1;
        // Dot 1 is the first on the ring: it peaks 0.144 s in, and is dim again by 0.6 s.
        for _ in 0..9 {
            rt.frame(0.016);
        }
        let lit = opacity(&rt, 1);
        for _ in 0..28 {
            rt.frame(0.016);
        }
        let dim = opacity(&rt, 1);
        assert!(lit > 0.9 && dim < 0.4, "the first ring dot flashes: {lit} then {dim}");
        // Dot 3 is halfway round: it peaks 0.6 s after dot 1 did.
        for _ in 0..9 {
            rt.frame(0.016);
        }
        let across = opacity(&rt, 3);
        assert!(across > 0.5, "the light has reached the far side: {across}");
    }

    #[test]
    fn an_inactive_mark_is_still() {
        let mut rt = Runtime::new(false, view, (120.0, 80.0), Env::new(false, 2.0));
        rt.frame(0.0);
        for _ in 0..20 {
            rt.frame(0.016);
        }
        for i in 0..9 {
            assert_eq!(rt.presented(&format!("agent-spinner/dot-{i}")).expect("dot").1, 1.0);
        }
    }

    /// `agent-spinner-dot`: 0.3 and 0.82 at rest, 1 and 1.18 at 12% of the 1.2 s cycle, back by
    /// 40%, each leg on CSS `ease-in-out`; every ring dot starts an eighth of a cycle after the
    /// one before it.
    #[test]
    fn the_orbit_follows_notras_keyframes() {
        let mut rt = Runtime::new(true, view, (120.0, 80.0), Env::new(false, 2.0));
        rt.frame(0.0);
        let dot = |rt: &Runtime<bool>, i: usize| rt.presented(&format!("agent-spinner/dot-{i}")).expect("dot");
        let rest_width = 2.1 * 2.0 * 16.0 / 24.0;
        let mut elapsed = 0.0;
        let mut run_to = |rt: &mut Runtime<bool>, at: f64| {
            while elapsed + 1e-9 < at {
                rt.frame(0.001);
                elapsed += 0.001;
            }
        };
        // Dot 1 leads. Half way up its first leg `ease-in-out` is half way: 0.65 and scale 1.0.
        run_to(&mut rt, 0.072);
        let (rect, opacity) = dot(&rt, 1);
        assert!((opacity - 0.65).abs() < 0.03, "half way up: {opacity}");
        assert!((rect[2] / rest_width - 1.0).abs() < 0.03, "at its own size half way up: {rect:?}");
        run_to(&mut rt, 0.144);
        let (rect, opacity) = dot(&rt, 1);
        assert!(
            (opacity - 1.0).abs() < 0.02 && (rect[2] / rest_width - 1.18).abs() < 0.03,
            "the peak: {opacity} {rect:?}"
        );
        // A quarter of the way down the second leg, `ease-in-out` has covered 13% of it.
        run_to(&mut rt, 0.144 + 0.084);
        let (_, opacity) = dot(&rt, 1);
        assert!((opacity - (1.0 - 0.7 * 0.1292)).abs() < 0.03, "starting down: {opacity}");
        // Dot 2 sits a quarter of the way round (two eighths): it peaks 0.3 s after dot 1.
        run_to(&mut rt, 0.444);
        assert!((dot(&rt, 2).1 - 1.0).abs() < 0.02, "the light reaches the right-hand dot at 0.444 s");
        run_to(&mut rt, 0.6);
        assert!((dot(&rt, 1).1 - 0.3).abs() < 0.02, "dot 1 is back at rest by 40% of the cycle");
        // And again a cycle later, with no seam.
        run_to(&mut rt, 1.2 + 0.144);
        assert!((dot(&rt, 1).1 - 1.0).abs() < 0.02, "the second lap peaks on time");
    }
}
