//! Marketing Button: the large gradient pill buttons from Notra's landing page.

use rune::{Color, El, Icon, LoopSpec, TextStyle, Transition, Tx, el, icon, row, text};
use rune_headless::{self as headless, Acts};

use crate::icons;
use crate::theme::{Finish, Theme, black, css, ease, medium, mix, shadow};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarketingButtonVariant {
    /// The primary colour as a gradient with a soft halo: the main call to action.
    #[default]
    Primary,
    /// The same gradient without the halo.
    Flat,
    /// The white gradient, for the action beside the primary one. It stays light on dark pages.
    Light,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarketingButtonSize {
    /// 40 points tall.
    Sm,
    /// 44 points tall.
    #[default]
    Default,
    /// 48 points tall.
    Lg,
}

/// A pill-shaped call-to-action button for hero and upgrade sections.
///
/// ```
/// use notra_ui::{MarketingButton, Theme};
///
/// let t = Theme::notra(false);
/// let _el = MarketingButton::new("Get started").build(&t);
/// ```
#[must_use]
pub struct MarketingButton {
    label: String,
    variant: MarketingButtonVariant,
    size: MarketingButtonSize,
    leading: Option<&'static Icon>,
    trailing: Option<&'static Icon>,
    loading: bool,
    disabled: bool,
    href: Option<String>,
    acts: Acts,
}

/// `color` with its OKLab lightness moved by `lightness` and its chroma scaled by `chroma`.
fn shade(color: Color, lightness: f32, chroma: f32) -> Color {
    let [l, a, b, alpha] = color.to_oklab();
    Color::from_oklab_mapped([(l + lightness).clamp(0.0, 1.0), a * chroma, b * chroma, alpha])
}

impl MarketingButton {
    pub fn new(label: impl Into<String>) -> MarketingButton {
        MarketingButton {
            label: label.into(),
            variant: MarketingButtonVariant::Primary,
            size: MarketingButtonSize::Default,
            leading: None,
            trailing: None,
            loading: false,
            disabled: false,
            href: None,
            acts: Acts::default(),
        }
    }

    pub fn variant(mut self, variant: MarketingButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: MarketingButtonSize) -> Self {
        self.size = size;
        self
    }

    /// An icon before the label.
    pub fn icon(mut self, glyph: &'static Icon) -> Self {
        self.leading = Some(glyph);
        self
    }

    /// An icon after the label, such as an arrow.
    pub fn trailing_icon(mut self, glyph: &'static Icon) -> Self {
        self.trailing = Some(glyph);
        self
    }

    /// Swaps the label for a spinner while an action runs. The button keeps its width and
    /// ignores presses.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Makes the button a link: a press opens `url`, and assistive technology reads a link.
    pub fn href(mut self, url: impl Into<String>) -> Self {
        self.href = Some(url.into());
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.press(f);
        self
    }

    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.press_tx(f);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.c;
        let (height, pad, font, glyph): (f32, f32, TextStyle, f32) = match self.size {
            MarketingButtonSize::Sm => (40.0, 22.0, t.ty.sm, 16.0),
            MarketingButtonSize::Default => (44.0, 24.0, t.ty.base, 16.0),
            MarketingButtonSize::Lg => (48.0, 32.0, t.ty.lg, 20.0),
        };
        let font = medium(font).tracking(-0.015 * font.size);
        let light = self.variant == MarketingButtonVariant::Light;
        // The gradient runs from a lighter, calmer primary down to a deeper, more saturated one.
        let (top, bottom, ink, edge) = if light {
            let ink = mix(Color::BLACK, Color::WHITE, 0.235);
            (Color::WHITE, mix(Color::WHITE, Color::BLACK, 0.045), ink, mix(Color::WHITE, Color::BLACK, 0.06))
        } else {
            (shade(c.primary, 0.14, 0.8), shade(c.primary, -0.034, 1.3), c.primary_foreground, black(0.25))
        };
        let busy = self.loading;
        let enabled = !self.disabled && !busy;

        let mut e = row().center().gap(8.0).h(height).px(pad).radius(height / 2.0).motion(t.motion.control);
        e = match t.finish {
            Finish::Depth => e.fill(bottom).gradient(top, bottom),
            Finish::Flat => e.fill(if light { Color::WHITE } else { c.primary }),
        };
        // A hairline ring, a short drop shadow and, on the primary button alone, a soft halo.
        let ring = shadow(0.0, 0.0, 1.0, edge);
        let drop = shadow(1.0, 2.0, 0.0, mix(Color::BLACK, Color::WHITE, 0.2).alpha(0.08));
        e = e.box_shadow(ring).box_shadow(drop);
        if self.variant == MarketingButtonVariant::Primary && t.finish == Finish::Depth {
            e = e.box_shadow(shadow(0.0, 0.0, 8.0, c.primary.alpha(0.25)));
        }
        // Hover and press ease over 200 ms on the CSS `ease-out` curve, as Notra's gradient does.
        let ease_200 = css(200.0, ease::CSS_OUT);
        if enabled {
            e = match t.finish {
                Finish::Depth => {
                    // Under the pointer the foot of the gradient deepens while its top holds: a
                    // second gradient fades in over the first. A press darkens the whole face.
                    let deep = if light { mix(Color::WHITE, Color::BLACK, 0.11) } else { shade(bottom, -0.187, 0.646) };
                    e.hover_group_pointer()
                        .press_brightness(if light { 0.94 } else { 0.7 })
                        .press_motion(ease_200, ease_200)
                        .child(
                            el().key("hover")
                                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                                .radius(height / 2.0)
                                .fill(deep)
                                .gradient(top, deep)
                                .group_opacity(0.0, 1.0)
                                .group_motion(ease_200, ease_200)
                                .a11y_hidden(),
                        )
                }
                Finish::Flat => e
                    .hover(ink.alpha(0.06))
                    .press(ink.alpha(0.1))
                    .hover_motion(ease_200, ease_200)
                    .press_motion(ease_200, ease_200),
            };
        }

        // The label keeps its place in the layout, unseen, so the width holds while loading. What
        // shows is a copy over it that leaves upwards as the spinner arrives from below, and
        // comes back the same way: out in 360 ms, in 70 ms later over 280 ms, both blurring.
        let rise = font.size * 0.45;
        let swap = |e: El| {
            e.transition(Transition::asymmetric(
                Transition::offset(0.0, rise).combined(Transition::blur(4.0)),
                Transition::offset(0.0, -rise).combined(Transition::blur(4.0)),
            ))
            .transition_motion(css(280.0, ease::OUT_QUINT), css(360.0, ease::SWAP))
            .enter_delay(0.07)
        };
        let face = |key: &'static str| {
            let mut content = row().key(key).gap(8.0).center();
            if let Some(i) = self.leading {
                content = content.child(icon(i, glyph).key("icon").color(ink));
            }
            content = content.child(text(self.label.clone()).key("label").font(font).color(ink).a11y_hidden());
            if let Some(i) = self.trailing {
                content = content.child(icon(i, glyph).key("trailing").color(ink));
            }
            content
        };
        let mut stage = el().key("stage").child(face("content").opacity(0.0).a11y_hidden());
        if !busy {
            stage = stage.child(swap(face("face").absolute(0.0, 0.0)));
        }
        e = e.child(stage);
        if busy {
            let side = font.size * 1.125;
            e = e.child(
                swap(row().key("spinner").pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).center().a11y_hidden())
                    .child(
                        el().size(side, side)
                            .child(icon(&icons::SPINNER_RING, side).absolute(0.0, 0.0).color(ink).opacity(0.3))
                            .child(
                                icon(&icons::SPINNER_ARC, side)
                                    .absolute(0.0, 0.0)
                                    .color(ink)
                                    .looping(LoopSpec::rotation(1.0)),
                            ),
                    ),
            );
        }
        if self.disabled {
            e = e.opacity(0.5);
        }
        let e = e.focus_ring(3.0, 0.0, c.ring.alpha(0.5)).busy(busy);
        match self.href {
            Some(url) if enabled => self.acts.apply(e.href(url).label(self.label).focusable(true), true),
            _ => headless::Button::new(e).label(self.label).disabled(!enabled).with_acts(self.acts).build(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime, col};

    #[derive(Default)]
    struct App {
        starts: u32,
        loading: bool,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        col().padding(24.0).gap(24.0).child(
            MarketingButton::new("Start for free")
                .trailing_icon(&icons::ARROW_RIGHT)
                .loading(s.loading)
                .on_press(|s: &mut App| s.starts += 1)
                .build(&t)
                .key("start"),
        )
    }

    fn tap(rt: &mut Runtime<App>, key: &str) {
        let (x, y) = rt.find(key).expect("the button is drawn");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..10 {
            rt.frame(1.0 / 60.0);
        }
    }

    #[test]
    fn a_press_runs_the_handler_and_loading_holds_the_width_and_ignores_presses() {
        let mut rt = Runtime::new(App::default(), view, (360.0, 160.0), Env::new(false, 2.0));
        rt.frame(0.0);
        assert!(rt.accessibility_json().to_string().contains("Start for free"));
        let width = rt.presented("start").expect("button").0[2];
        tap(&mut rt, "start");
        assert_eq!(rt.state.starts, 1);

        rt.update(|s, _| s.loading = true);
        for _ in 0..30 {
            rt.frame(1.0 / 60.0);
        }
        assert_eq!(rt.presented("start").expect("button").0[2], width, "the width holds while loading");
        assert!(rt.find("start/spinner").is_some());
        tap(&mut rt, "start");
        assert_eq!(rt.state.starts, 1, "a loading button ignores presses");
    }

    /// `button-swap-out` (360 ms) lifts the label out by 0.45 em while `button-swap-in` (280 ms,
    /// 70 ms later) brings the spinner up from 0.45 em below.
    #[test]
    fn loading_swaps_the_label_for_the_spinner_on_notras_keyframes() {
        let mut rt = Runtime::new(App::default(), view, (360.0, 160.0), Env::new(false, 2.0));
        rt.frame(0.0);
        let rest = rt.presented("start/stage/face").expect("the label shows").0[1];
        rt.update(|s, _| s.loading = true);
        rt.frame(0.0);
        let rise = 16.0 * 0.45;
        let mut elapsed = 0.0;
        let mut run_to = |rt: &mut Runtime<App>, at: f64| {
            while elapsed + 1e-9 < at {
                rt.frame(0.001);
                elapsed += 0.001;
            }
        };
        // Half way through its 360 ms the label has covered 73% of the way up.
        run_to(&mut rt, 0.18);
        let (face, opacity) = rt.presented("start/stage/face").expect("the label is leaving");
        assert!((rest - face[1] - rise * 0.7294).abs() < 0.6, "label at {} from {rest}", face[1]);
        assert!(opacity < 0.9, "and it is fading: {opacity}");
        // 140 ms after its 70 ms wait, the spinner is 97% of the way in.
        run_to(&mut rt, 0.21);
        let spinner = rt.presented("start/spinner").expect("the spinner is arriving").0;
        let button = rt.presented("start").expect("button").0;
        assert!((spinner[1] - button[1] - rise * (1.0 - 0.966)).abs() < 0.6, "spinner {spinner:?} in {button:?}");
        run_to(&mut rt, 0.4);
        assert!(rt.presented("start/stage/face").is_none(), "the label is gone after 360 ms");
        let spinner = rt.presented("start/spinner").expect("spinner");
        assert!((spinner.0[1] - button[1]).abs() < 0.05 && spinner.1 > 0.99, "the spinner has landed: {spinner:?}");
    }

    /// `marketing-gradient-primary`: the gradient's foot deepens over 200 ms on CSS `ease-out`.
    #[test]
    fn the_pointer_deepens_the_gradient_over_200_ms() {
        let mut rt = Runtime::new(App::default(), view, (360.0, 160.0), Env::new(false, 2.0));
        rt.frame(0.0);
        let shown = |rt: &Runtime<App>| rt.presented("start/hover").expect("the hover gradient").1;
        assert!(shown(&rt) < 0.01, "clear at rest");
        let (x, y) = rt.find("start").expect("button");
        rt.pointer_move(x, y);
        rt.frame(0.0);
        let mut elapsed = 0.0;
        for (at, eased) in [(0.05, 0.3781), (0.1, 0.6846), (0.15, 0.9065), (0.2, 1.0)] {
            while elapsed + 1e-9 < at {
                rt.frame(0.001);
                elapsed += 0.001;
            }
            let got = shown(&rt);
            assert!((got - eased).abs() < 0.03, "{at} s under the pointer: {got}, the curve gives {eased}");
        }
    }
}
