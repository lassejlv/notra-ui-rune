//! Edge Light: a soft light that travels round a surface's rim while work is in progress.

use std::f32::consts::TAU;

use rune::{Beat, Color, Easing, El, Sequence, Transition, el};

use crate::theme::{Theme, css, ease};

/// One turn of the light every three seconds, at a constant speed: the last beat is the first
/// pose a full turn later, so the loop has no seam. Reduce Motion holds the first pose, so the
/// light stays lit and still, as Notra's does.
const TURN: &[Beat] = &[Beat::new(0.0), Beat::new(3.0).rotate(TAU).easing(Easing::LINEAR)];

/// Where the rim sweep's strength is given, as fractions of a turn clockwise from the top.
const SWEEP_AT: [f32; 16] =
    [0.54, 0.57, 0.60, 0.62, 0.63, 0.65, 0.66, 0.67, 0.69, 0.70, 0.705, 0.715, 0.73, 0.75, 0.78, 0.82];
/// The sweep's strength at each of those: black on light, white on dark.
const SWEEP_LIGHT: [f32; 16] = [
    0.0, 0.0048, 0.012, 0.0233, 0.0306, 0.0432, 0.056, 0.063, 0.0904, 0.12, 0.1182, 0.081, 0.0433, 0.0183, 0.0034, 0.0,
];
const SWEEP_DARK: [f32; 16] = [
    0.0, 0.013, 0.039, 0.0684, 0.0832, 0.0997, 0.1127, 0.1128, 0.1278, 0.1604, 0.1545, 0.097, 0.0536, 0.0225, 0.0036,
    0.0,
];
/// The wide lit part of the turn that the glow shows through, as (fraction of a turn, strength).
const WINDOW: [(f32, f32); 8] =
    [(0.0, 0.0), (0.30, 0.0), (0.36, 0.1), (0.44, 0.35), (0.52, 1.0), (0.80, 1.0), (0.86, 0.35), (0.95, 0.0)];

/// A light sweeping round the one-point rim of the surface it sits in.
///
/// Add it as the **first child** of a rounded surface and tell it that surface's fill and corner
/// radius. It takes no layout space and no input, and draws only the rim: the rest of the surface
/// keeps its fill, so the children after it draw as before.
///
/// ```
/// use notra_ui::{EdgeLight, Theme};
/// use rune::{col, text};
///
/// let t = Theme::notra(false);
/// let card = col().padding(12.0).radius(10.0).fill(t.c.card).border(1.0, t.c.border)
///     .child(EdgeLight::new(true).radius(10.0).fill(t.c.card).build(&t))
///     .child(text("Writing this week's changelog..."));
/// # let _ = card;
/// ```
///
/// While `active` is false nothing is drawn. The light fades in over 600 ms when it starts and
/// out over 500 ms when it stops, and takes three seconds to go round. On dark the lit side also
/// casts a faint glow a few points into the surface.
#[must_use]
pub struct EdgeLight {
    active: bool,
    radius: f32,
    fill: Option<Color>,
    aspect: f32,
}

impl EdgeLight {
    pub fn new(active: bool) -> EdgeLight {
        EdgeLight { active, radius: 12.0, fill: None, aspect: 1.0 }
    }

    /// The corner radius of the surface, in points as drawn. 12 unless set.
    pub fn radius(mut self, points: f32) -> Self {
        if points.is_finite() && points >= 0.0 {
            self.radius = points;
        }
        self
    }

    /// The fill of the surface, which the light must not wash over. The card colour unless set.
    pub fn fill(mut self, fill: Color) -> Self {
        self.fill = Some(fill);
        self
    }

    /// The surface's width divided by its height, when it is taller than wide. A surface that
    /// is wider than tall, as most are, needs none.
    pub fn aspect(mut self, width_over_height: f32) -> Self {
        if width_over_height.is_finite() && width_over_height > 0.0 {
            self.aspect = width_over_height.min(1.0);
        }
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let layer = el().key("edge-light").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).a11y_hidden().inert();
        if !self.active {
            return layer;
        }
        let ink = t.c.foreground;
        let fill = self.fill.unwrap_or(t.c.card);
        // Notra stacks two conic sweeps on the rim: a narrow bright head and a longer, fainter
        // tail behind it. These are the two added up, at the angles where either one bends.
        let sweep = if t.dark { &SWEEP_DARK } else { &SWEEP_LIGHT };
        let stops: Vec<(f32, Color)> = SWEEP_AT.iter().zip(sweep).map(|(at, alpha)| (*at, ink.alpha(*alpha))).collect();
        // A square that covers the surface at every angle: its side is the surface's diagonal.
        let side = (1.0 + 1.0 / (self.aspect * self.aspect)).sqrt() * 1.01;
        let turning =
            |key: &'static str| el().key(key).w_frac(side).aspect_ratio(1.0).sequence(Sequence::new(TURN).repeating());
        let inner = (self.radius - 1.0).max(0.0);
        let mut rim = el()
            .key("rim")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .center()
            .radius(self.radius)
            .clip_rounded(self.radius)
            // 600 ms in and 500 ms out on the CSS `ease` curve, as `.edge-light` fades.
            .transition(Transition::opacity())
            .transition_motion(css(600.0, ease::EASE), css(500.0, ease::EASE))
            .child(turning("turn").conic_gradient([0.5, 0.5], 0.0, stops))
            // The cover leaves one point of the turning light showing all the way round.
            .child(el().key("cover").pin(Some(1.0), Some(1.0), Some(1.0), Some(1.0)).radius(inner).fill(fill));
        if t.dark {
            // The glow: the lit half of the turn also brightens the first ten points inside the
            // rim. A second, wider sweep turns in step, and a soft-edged cover hides all of it
            // but the edge. On light it is one part in a hundred of black, so it is left out.
            let peak = 0.21 * 0.6 * 0.27;
            let window: Vec<(f32, Color)> = WINDOW.iter().map(|(at, alpha)| (*at, ink.alpha(alpha * peak))).collect();
            rim = rim.child(
                el().key("glow")
                    .pin(Some(1.0), Some(1.0), Some(1.0), Some(1.0))
                    .center()
                    .radius(inner)
                    .clip_rounded(inner)
                    .child(turning("glow-turn").conic_gradient([0.5, 0.5], 0.0, window))
                    // The cover is clear at the edge and whole ten points in, so the glow
                    // shows only in that band.
                    .child(
                        el().key("glow-cover")
                            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                            .clip_fade(10.0, 10.0, 10.0, 10.0)
                            .child(el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).fill(fill)),
                    ),
            );
        }
        layer.child(rim)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime, col, text};

    fn view(active: &bool, _: &mut Cx<bool>) -> El {
        let t = Theme::notra(false);
        col().padding(20.0).w_full().child(
            col()
                .key("card")
                .w_full()
                .h(96.0)
                .padding(12.0)
                .radius(10.0)
                .fill(t.c.card)
                .child(EdgeLight::new(*active).radius(10.0).fill(t.c.card).build(&t))
                .child(text("Writing this week's changelog...").key("line")),
        )
    }

    #[test]
    fn the_light_covers_the_surface_takes_no_room_and_leaves_when_idle() {
        let mut rt = Runtime::new(true, view, (400.0, 160.0), Env::new(false, 2.0));
        rt.frame(0.0);
        let card = rt.presented("card").expect("card").0;
        let rim = rt.presented("card/edge-light/rim").expect("rim").0;
        assert_eq!(card, rim, "the rim is the surface's own box");
        let turn = rt.presented("card/edge-light/rim/turn").expect("turn").0;
        let diagonal = (card[2] * card[2] + card[3] * card[3]).sqrt();
        assert!(
            turn[2] >= diagonal && turn[3] >= diagonal,
            "the turning square {turn:?} covers the diagonal {diagonal}"
        );
        let line = rt.presented("card/line").expect("text").0;
        assert!((line[0] - card[0] - 12.0).abs() < 0.01, "the text keeps its place: {line:?}");
        assert!(!rt.accessibility_json().to_string().contains("edge-light"));

        let mut rt = Runtime::new(false, view, (400.0, 160.0), Env::new(false, 2.0));
        rt.frame(0.0);
        assert!(rt.find("card/edge-light/rim").is_none(), "an idle surface draws no light");
    }

    /// Advances to `at` seconds in 1 ms steps.
    fn run_to(rt: &mut Runtime<bool>, elapsed: &mut f64, at: f64) {
        while *elapsed + 1e-9 < at {
            rt.frame(0.001);
            *elapsed += 0.001;
        }
    }

    /// `.edge-light`: opacity 0 to 1 over 600 ms and back over 500 ms, both on CSS `ease`.
    #[test]
    fn the_light_fades_in_over_600_ms_and_out_over_500() {
        let mut rt = Runtime::new(false, view, (400.0, 160.0), Env::new(false, 2.0));
        rt.frame(0.0);
        rt.update(|active, _| *active = true);
        rt.frame(0.0);
        let opacity = |rt: &Runtime<bool>| rt.presented("card/edge-light/rim").map(|p| p.1);
        let mut elapsed = 0.0;
        for (at, eased) in [(0.15, 0.4085), (0.3, 0.8024), (0.45, 0.9605), (0.6, 1.0)] {
            run_to(&mut rt, &mut elapsed, at);
            let got = opacity(&rt).expect("the rim is drawn");
            assert!((got - eased).abs() < 0.03, "{at} s in: opacity {got}, the curve gives {eased}");
        }
        rt.update(|active, _| *active = false);
        rt.frame(0.0);
        let mut elapsed = 0.0;
        for (at, eased) in [(0.125, 0.4085), (0.25, 0.8024), (0.375, 0.9605)] {
            run_to(&mut rt, &mut elapsed, at);
            let got = opacity(&rt).expect("the rim is still fading");
            assert!((got - (1.0 - eased)).abs() < 0.03, "{at} s out: opacity {got}, the curve gives {}", 1.0 - eased);
        }
        run_to(&mut rt, &mut elapsed, 0.56);
        assert!(opacity(&rt).is_none(), "gone once the fade is over");
    }

    /// `edge-light-turn`: one turn every three seconds at a constant speed, and the dark glow
    /// turns with it.
    #[test]
    fn the_light_takes_three_seconds_a_turn_and_dark_adds_the_glow() {
        fn dark(active: &bool, _: &mut Cx<bool>) -> El {
            let t = Theme::notra(true);
            col().padding(20.0).w_full().child(
                col()
                    .key("card")
                    .w_full()
                    .h(96.0)
                    .radius(10.0)
                    .fill(t.c.card)
                    .child(EdgeLight::new(*active).radius(10.0).fill(t.c.card).build(&t)),
            )
        }
        let mut rt = Runtime::new(true, dark, (400.0, 160.0), Env::new(true, 2.0));
        rt.frame(0.0);
        assert!(rt.find("card/edge-light/rim/glow/glow-turn").is_some(), "dark draws the glow");
        let mut light = Runtime::new(true, view, (400.0, 160.0), Env::new(false, 2.0));
        light.frame(0.0);
        assert!(light.find("card/edge-light/rim/glow").is_none(), "light leaves it out");
        // The beats are the motion: a full turn, linear, in three seconds.
        assert_eq!(TURN.len(), 2);
        assert_eq!(Sequence::new(TURN).duration(), 3.0);
        // The strongest point of the sweep is where Notra's two gradients peak together.
        let peak = SWEEP_DARK.iter().cloned().fold(0.0_f32, f32::max);
        assert!((peak - 0.1604).abs() < 1e-4 && SWEEP_AT[9] == 0.70);
    }
}
