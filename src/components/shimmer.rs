//! Shimmer: a light that sweeps across a line of text while something is thinking or loading.

use rune::{Color, Cycle, Easing, El, LoopSpec, TextStyle, el, text};

use crate::theme::Theme;

/// Fully shown while motion runs, clear under Reduce Motion.
const GATE: Cycle = Cycle { period: 1.0, phase: 0.0, stops: &[(0.0, 1.0), (1.0, 1.0)], still: 0.0, fps: 1.0 };

/// A line of text with a highlight travelling across it.
///
/// The highlight crosses at a constant speed once every 1.7 seconds, as Notra's does, and is
/// wholly off the text when the loop restarts, so there is no visible seam however short the
/// label. Under Reduce Motion, and when [`Shimmer::paused`], the text is plain.
/// Animated shimmering status text for active agent or loading states.
///
/// ```
/// use notra_ui::{Shimmer, Theme};
///
/// let t = Theme::notra(false);
/// let _el = Shimmer::new("Thinking…").build(&t);
/// ```
#[must_use]
pub struct Shimmer {
    label: String,
    font: Option<TextStyle>,
    color: Option<Color>,
    highlight: Option<Color>,
    duration: f64,
    spread: f32,
    paused: bool,
}

impl Shimmer {
    pub fn new(label: impl Into<String>) -> Shimmer {
        Shimmer {
            label: label.into(),
            font: None,
            color: None,
            highlight: None,
            duration: 1.7,
            spread: 4.0,
            paused: false,
        }
    }

    /// The text style. Body text (14 / 20) unless set.
    pub fn font(mut self, font: TextStyle) -> Self {
        self.font = Some(font);
        self
    }

    /// The colour of the text at rest. Muted text unless set.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// The colour at the middle of the sweep. The foreground colour unless set.
    pub fn highlight(mut self, highlight: Color) -> Self {
        self.highlight = Some(highlight);
        self
    }

    /// Seconds one sweep takes. 1.7 unless set.
    pub fn duration(mut self, seconds: f64) -> Self {
        if seconds.is_finite() && seconds > 0.0 {
            self.duration = seconds;
        }
        self
    }

    /// Half the width of the highlight, in characters. 4 unless set.
    pub fn spread(mut self, characters: f32) -> Self {
        if characters.is_finite() && characters > 0.0 {
            self.spread = characters;
        }
        self
    }

    /// Stops the sweep and shows plain text.
    pub fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let font = self.font.unwrap_or(t.ty.sm);
        let color = self.color.unwrap_or(t.c.muted_foreground);
        let highlight = self.highlight.unwrap_or(t.c.foreground);
        let base = text(self.label.clone()).key("label").font(font).color(color);
        // Hug the text in both directions: the sweep is measured against this box, so it must
        // not stretch across a column or down a row.
        let mut e = el().key("shimmer").w_fit().h_fit().child(base);
        if self.paused || self.label.is_empty() {
            return e;
        }

        // The highlight is a second copy of the text in the highlight colour, seen through a
        // window with soft edges. The window slides across the text while the copy inside slides
        // back by the same distance, so the letters stay put and only the light moves. Both
        // distances are fractions of the text's real width.
        //
        // Notra moves the light's centre from a quarter of the text's width before the text to a
        // quarter after it, at a constant speed, once per `duration`. On a label shorter than
        // sixteen characters that leaves part of the light on the text when the loop restarts,
        // so there the run-up grows to the light's own half width: the light is always wholly
        // off the text at the loop point.
        //
        // A character of Inter is about 0.6 em wide; the estimate only sets how wide the window
        // is next to the text.
        let ch = font.size * 0.6;
        let ramp = self.spread * ch;
        let estimated = (self.label.chars().count() as f32 * font.size * 0.52).max(ch);
        let window = (2.0 * ramp / estimated).clamp(0.02, 4.0);
        let half = window / 2.0;
        let margin = half.max(0.25);
        // The window's left edge, in text widths, at the start and the end of a sweep.
        let (from, to) = (-(margin + half), 1.0 + margin - half);
        let sweep = |from: f32, to: f32| LoopSpec::slide(self.duration, [from, 0.0], [to, 0.0]).easing(Easing::LINEAR);
        let copy = el()
            .key("highlight")
            .w_frac(1.0 / window)
            .h_full()
            .looping(sweep(-from, -to))
            .child(text(self.label).font(font).color(highlight));
        // Reduce Motion shows plain text, as Notra does: a slide holds still mid-sweep, so the
        // gate around it goes clear instead.
        e = e.child(
            el().absolute(0.0, 0.0).w_full().h_full().cycle(GATE).a11y_hidden().inert().child(
                el().key("sweep")
                    .absolute(0.0, 0.0)
                    .w_frac(window)
                    .h_full()
                    .clip_fade_linear(ramp, 0.0, ramp, 0.0)
                    .looping(sweep(from / window, to / window))
                    .child(copy),
            ),
        );
        e
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime, col};

    fn view(paused: &bool, _: &mut Cx<bool>) -> El {
        let t = Theme::notra(false);
        // A full-width column would stretch a plain element across itself.
        col().padding(20.0).w_full().child(Shimmer::new("Thinking").paused(*paused).build(&t))
    }

    #[test]
    fn the_sweep_is_decoration_and_paused_text_has_none() {
        let mut rt = Runtime::new(false, view, (240.0, 80.0), Env::new(false, 2.0));
        rt.frame(0.0);
        assert!(rt.find("shimmer/sweep").is_some(), "the sweep is drawn while running");
        let tree = rt.accessibility_json().to_string();
        assert_eq!(tree.matches("Thinking").count(), 1, "the highlight copy is hidden from the tree: {tree}");

        let mut rt = Runtime::new(true, view, (240.0, 80.0), Env::new(false, 2.0));
        rt.frame(0.0);
        assert!(rt.find("shimmer/sweep").is_none(), "paused text has no sweep");
        assert!(rt.find("shimmer/label").is_some());
    }

    #[test]
    fn the_window_starts_and_ends_clear_of_the_text() {
        let mut rt = Runtime::new(false, view, (240.0, 80.0), Env::new(false, 2.0));
        rt.frame(0.0);
        let text_box = rt.presented("shimmer/label").expect("label").0;
        let wrapper = rt.presented("shimmer").expect("wrapper").0;
        assert!((wrapper[2] - text_box[2]).abs() < 0.5, "the wrapper hugs the text: {wrapper:?} vs {text_box:?}");
        // Just after a loop restarts, the window sits wholly before the text.
        let start = rt.presented("shimmer/sweep").expect("sweep").0;
        assert!(start[0] + start[2] <= text_box[0] + 0.5, "window {start:?} starts before the text {text_box:?}");
        // Just before the loop point, it sits wholly after it.
        let mut elapsed = 0.0;
        while elapsed < 1.7 - 1.0 / 60.0 {
            rt.frame(1.0 / 120.0);
            elapsed += 1.0 / 120.0;
        }
        let end = rt.presented("shimmer/sweep").expect("sweep").0;
        assert!(end[0] >= text_box[0] + text_box[2] - 2.5, "window {end:?} ends after the text {text_box:?}");
    }

    const LONG: &str = "Reading fourteen sources and drafting this week's changelog now";

    fn long_view(_: &(), _: &mut Cx<()>) -> El {
        let t = Theme::notra(false);
        col().padding(20.0).w_full().child(Shimmer::new(LONG).build(&t))
    }

    /// Notra's keyframes: the light's centre runs from 25% of the width before the text to 25%
    /// after it, linearly, in 1.7 s.
    #[test]
    fn on_a_long_label_the_light_crosses_as_notras_keyframes_do() {
        let mut rt = Runtime::new((), long_view, (640.0, 80.0), Env::new(false, 2.0));
        rt.frame(0.0);
        let text_box = rt.presented("shimmer/label").expect("label").0;
        let centre = |rt: &Runtime<()>| {
            let w = rt.presented("shimmer/sweep").expect("sweep").0;
            (w[0] + w[2] / 2.0 - text_box[0]) / text_box[2]
        };
        assert!((centre(&rt) + 0.25).abs() < 0.01, "starts a quarter before the text: {}", centre(&rt));
        let mut elapsed = 0.0_f64;
        for (at, want) in [(0.425, 0.125), (0.85, 0.5), (1.275, 0.875)] {
            while elapsed + 1e-9 < at {
                rt.frame(1.0 / 400.0);
                elapsed += 1.0 / 400.0;
            }
            let got = centre(&rt);
            assert!((got - want).abs() < 0.01, "at {at} s the light is at {got}, Notra's is at {want}");
        }
        // The copy inside slides back by the same distance, so the letters never move.
        let copy = rt.presented("shimmer/sweep/highlight").expect("copy").0;
        assert!((copy[0] - text_box[0]).abs() < 0.6, "the highlight's letters sit on the text: {copy:?}");
    }
}
