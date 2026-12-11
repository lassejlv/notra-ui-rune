//! Button: Notra's Depth button, with primary, outline, secondary, ghost, destructive and link
//! variants, a loading state and a progress fill.

use rune::{Anim, AnimExt, Beat, Easing, El, Icon, Sequence, Spring, Transition, Tx, TxHandler, el, icon, row, text};
use rune_headless::{self as headless, Acts};

use super::kbd::{Kbd, KbdTone};
use crate::theme::{Surface, Theme, css, ease, medium};

/// The spring closest to a CSS transition of `ms` milliseconds on Notra's ease-out curve
/// (`cubic-bezier(0.23, 1, 0.32, 1)`). Rune moves a state's colours (fill, border, shadow,
/// gradient) on springs only, so this stands in where Notra's CSS eases a colour.
pub(crate) fn out_spring(ms: f32) -> Spring {
    Spring::new(ms / 1000.0 * 0.52, 0.0)
}

/// As [`out_spring`], for the default curve `cubic-bezier(0.4, 0, 0.2, 1)`.
pub(crate) fn in_out_spring(ms: f32) -> Spring {
    Spring::new(ms / 1000.0 * 1.22, 0.0)
}

// Notra's loading swap, per label size. The label leaves upward by 0.45 em while it fades
// (`button-swap-out`, 150 ms), and each dot hops 0.3 em once a second (`button-dot`).
macro_rules! swap_beats {
    ($OUT:ident, $DOT:ident, $em:expr) => {
        const $OUT: &[Beat] =
            &[Beat::new(0.0), Beat::new(0.15).opacity(0.0).translate(0.0, -0.45 * $em).easing(ease::OUT)];
        const $DOT: &[Beat] = &[
            Beat::new(0.0).opacity(0.45),
            Beat::new(0.3).opacity(1.0).translate(0.0, -0.3 * $em).easing(Easing::EASE_IN_OUT),
            Beat::new(0.6).opacity(0.45).easing(Easing::EASE_IN_OUT),
            Beat::new(1.0).opacity(0.45).easing(Easing::EASE_IN_OUT),
        ];
    };
}
swap_beats!(OUT_12, DOT_12, 12.0);
swap_beats!(OUT_13, DOT_13, 13.0);
swap_beats!(OUT_14, DOT_14, 14.0);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    /// The primary action, in the theme's primary colour.
    #[default]
    Default,
    /// A raised neutral button on the page.
    Outline,
    /// The foreground colour as a fill.
    Secondary,
    /// No surface until hovered.
    Ghost,
    /// Ghost with muted text.
    GhostMuted,
    Destructive,
    /// Text that underlines under the pointer.
    Link,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    /// 24 points tall.
    Xs,
    /// 28 points tall.
    Sm,
    /// 32 points tall.
    #[default]
    Default,
    /// 36 points tall.
    Lg,
}

impl ButtonSize {
    /// The height of a button, and of a field beside it.
    pub fn height(self) -> f32 {
        match self {
            ButtonSize::Xs => 24.0,
            ButtonSize::Sm => 28.0,
            ButtonSize::Default => 32.0,
            ButtonSize::Lg => 36.0,
        }
    }
}

pub struct Button {
    label: String,
    variant: ButtonVariant,
    size: ButtonSize,
    leading: Option<&'static Icon>,
    trailing: Option<&'static Icon>,
    icon_only: bool,
    loading: bool,
    progress: Option<f32>,
    disabled: bool,
    full_width: bool,
    radius: f32,
    kbd: Option<String>,
    acts: Acts,
}

impl Button {
    pub fn new(label: impl Into<String>) -> Button {
        Button {
            label: label.into(),
            variant: ButtonVariant::Default,
            size: ButtonSize::Default,
            leading: None,
            trailing: None,
            icon_only: false,
            loading: false,
            progress: None,
            disabled: false,
            full_width: false,
            radius: 12.0,
            kbd: None,
            acts: Acts::default(),
        }
    }

    /// A square button that shows only `glyph`. `label` names it for assistive technology.
    pub fn icon_only(glyph: &'static Icon, label: impl Into<String>) -> Button {
        let mut b = Button::new(label);
        b.leading = Some(glyph);
        b.icon_only = true;
        b
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// An icon before the label.
    pub fn icon(mut self, glyph: &'static Icon) -> Self {
        self.leading = Some(glyph);
        self
    }

    /// An icon after the label.
    pub fn trailing_icon(mut self, glyph: &'static Icon) -> Self {
        self.trailing = Some(glyph);
        self
    }

    /// A keycap after the label showing the button's shortcut, like "⌘↵". Bind the shortcut
    /// yourself.
    pub fn kbd(mut self, keys: impl Into<String>) -> Self {
        self.kbd = Some(keys.into());
        self
    }

    /// Swaps the label for three hopping dots while an action runs: the label lifts away and the
    /// dots drop in one after another, and when loading ends the dots leave upward and the label
    /// comes up from below. The button keeps its width and ignores presses. A button that is
    /// already loading when it first appears plays the swap once.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Fills the button from the leading edge, from 0 to 100, while measurable work runs. The
    /// button ignores presses until it is `None` again; the wash then holds for a moment and
    /// fades. Set it to 100 before clearing it so the wash is full when it goes.
    pub fn progress(mut self, progress: Option<f32>) -> Self {
        self.progress = progress;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The CSS corner radius: 12 by default, 8 for a button inside a field.
    pub(crate) fn corner_radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// Stretch across the parent's width.
    pub fn full_width(mut self) -> Self {
        self.full_width = true;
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
        self.build_with(t, None)
    }

    /// `build` with one more press handler, already erased, for a component that wraps a Button.
    pub(crate) fn build_with(mut self, t: &Theme, extra: Option<TxHandler>) -> El {
        if let Some(handler) = extra {
            self.acts.press_handler(handler);
        }
        let c = &t.c;
        let h = self.size.height();
        let font = medium(match self.size {
            ButtonSize::Xs => t.ty.xs,
            ButtonSize::Sm => t.ty.compact,
            _ => t.ty.sm,
        });
        let glyph = match self.size {
            ButtonSize::Xs => 12.0,
            ButtonSize::Sm => 14.0,
            _ => 16.0,
        };
        let surface = match self.variant {
            ButtonVariant::Default => Some(Surface::Primary),
            ButtonVariant::Outline => Some(Surface::Neutral),
            ButtonVariant::Secondary => Some(Surface::Inverse),
            ButtonVariant::Destructive => Some(Surface::Destructive),
            _ => None,
        };
        let ink = match (surface, self.variant) {
            (Some(s), _) => t.on(s),
            (None, ButtonVariant::GhostMuted) => c.muted_foreground,
            _ => c.foreground,
        };
        let busy = self.loading || self.progress.is_some();

        let (out_beats, dot_beats) = match self.size {
            ButtonSize::Xs => (OUT_12, DOT_12),
            ButtonSize::Sm => (OUT_13, DOT_13),
            _ => (OUT_14, DOT_14),
        };
        // How far the label travels in the loading swap.
        let lift = font.size * 0.45;
        let has_kbd = self.kbd.is_some();
        let tone = match self.variant {
            ButtonVariant::Default | ButtonVariant::Destructive => KbdTone::OnPrimary,
            ButtonVariant::Secondary => KbdTone::OnInverse,
            _ => KbdTone::Default,
        };
        let content = |key: &'static str| {
            let mut content = row().key(key).gap(6.0).center();
            if let Some(i) = self.leading {
                content = content.child(icon(i, glyph).key("icon").color(ink));
            }
            if !self.icon_only {
                content = content.child(text(self.label.clone()).key("label").font(font).color(ink).a11y_hidden());
            }
            if let Some(i) = self.trailing {
                content = content.child(icon(i, glyph).key("trailing").color(ink));
            }
            if let Some(keys) = &self.kbd {
                content = content.child(Kbd::new(keys.clone()).tone(tone).build(t).ml(2.0));
            }
            content
        };
        // The label stays in the layout while loading, so the width holds. While it is hidden it
        // waits below its place, so when loading ends it arrives from below (`button-swap-in`:
        // 200 ms after a 70 ms wait), as the dots did.
        let label = if self.loading {
            content("content")
                .opacity(0.0)
                .offset(0.0, lift)
                .blur(4.0)
                .opacity_motion(Anim::INSTANT)
                .offset_motion(Anim::INSTANT)
                .blur_motion(Anim::INSTANT)
        } else {
            let arrive = css(200.0, ease::OUT).delay(0.07);
            content("content")
                .opacity(1.0)
                .offset(0.0, 0.0)
                .blur(0.0)
                .opacity_motion(arrive)
                .offset_motion(arrive)
                .blur_motion(arrive)
        };

        // Notra eases a button's colours and its hover over 150 ms; its opacity is not in the
        // transition list, so disabling dims it at once.
        let hover = css(150.0, ease::OUT);
        let mut e =
            row().center().h(h).motion(out_spring(150.0)).hover_motion(hover, hover).opacity_motion(Anim::INSTANT);
        let pad = if self.size == ButtonSize::Xs { 9.0 } else { 11.0 };
        e = if self.icon_only {
            e.w(h)
        } else if has_kbd {
            // The keycap sits closer to the edge than the label does.
            e.pl(pad).pr(pad - 5.0)
        } else {
            e.px(pad)
        };
        if self.full_width {
            e = e.w_full();
        }
        e = match surface {
            Some(s) => {
                let e = t.corner(t.raised(e, s), self.radius);
                if self.disabled || busy { e } else { t.raised_hover(e, s) }
            }
            None if self.variant == ButtonVariant::Link => e,
            None => {
                let e = t.corner(e, self.radius);
                if self.disabled || busy { e } else { e.hover_fill(c.muted) }
            }
        };

        let clip = self.radius * if t.squircle { 0.65 } else { 0.62 };
        if let Some(p) = self.progress {
            // A wash of the text colour from the leading edge, clipped to the button's shape. It
            // follows the value over 300 ms; when the work is done it holds for 150 ms and fades
            // (`button-progress-out`).
            let p = p.clamp(0.0, 100.0) / 100.0;
            let bar = el()
                .key("progress")
                .absolute(0.0, 0.0)
                .h(h)
                .w_frac(p)
                .fill(ink.alpha(0.15))
                .frame_motion(css(300.0, ease::OUT_EXPO))
                .transition(Transition::asymmetric(Transition::none(), Transition::opacity()))
                .transition_motion(Anim::INSTANT, css(150.0, ease::OUT))
                .exit_delay(0.15)
                .a11y_hidden();
            e = e.child(bar);
        }
        if surface.is_some() {
            // Always clipped, so a wash that is fading out after the work ends stays inside too.
            e = e.clip_rounded(clip);
        }
        e = e.child(label);
        if self.loading {
            // A copy of the label that leaves upward as loading starts. The label itself is
            // already waiting below.
            let (left, right) = if self.icon_only {
                (0.0, 0.0)
            } else if has_kbd {
                (pad, pad - 5.0)
            } else {
                (pad, pad)
            };
            e = e.child(
                row()
                    .key("content-out")
                    .pin(Some(left), Some(0.0), Some(right), Some(0.0))
                    .center()
                    .child(content("content-copy"))
                    .sequence(Sequence::new(out_beats))
                    .transition(Transition::none())
                    .a11y_hidden(),
            );
            // Three dots that drop in from below one after another (`button-swap-in`), then hop
            // in turn. The whole row leaves upward when loading ends (`button-swap-out`).
            let dot = font.size * 0.3;
            let mut dots = row()
                .key("loader")
                .absolute(0.0, 0.0)
                .w_full()
                .h(h)
                .center()
                .gap(font.size * 0.2)
                .transition(Transition::asymmetric(
                    Transition::identity(),
                    Transition::offset(0.0, -lift).combined(Transition::blur(4.0)),
                ))
                .transition_motion(Anim::INSTANT, css(150.0, ease::OUT))
                .a11y_hidden();
            for (i, hop) in [0.0, 0.14, 0.28].into_iter().enumerate() {
                dots = dots.child(
                    el().key(format!("dot-{i}"))
                        .transition(Transition::offset(0.0, lift).combined(Transition::blur(4.0)))
                        .transition_motion(css(200.0, ease::OUT), Anim::INSTANT)
                        .enter_delay(0.07 + 0.04 * i as f32)
                        .child(
                            el().key("hop")
                                .size(dot, dot)
                                .radius(dot / 2.0)
                                .fill(ink)
                                .sequence(Sequence::new(dot_beats).repeating().delay(hop)),
                        ),
                );
            }
            e = e.child(dots);
        }
        if self.disabled {
            e = e.opacity(0.5);
        }
        let e = t.focus_ring(e);
        headless::Button::new(e).label(self.label).disabled(self.disabled || busy).with_acts(self.acts).build()
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, El, Env, Runtime, col};

    use crate::{Button, Theme, ease};

    #[derive(Default)]
    struct App {
        saving: bool,
        presses: u32,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        col()
            .padding(20.0)
            .gap(12.0)
            .child(
                Button::new("Save changes")
                    .loading(s.saving)
                    .on_press(|s: &mut App| s.presses += 1)
                    .build(&t)
                    .key("save"),
            )
            .child(Button::new("Toggle").on_press(|s: &mut App| s.saving = !s.saving).build(&t).key("toggle"))
    }

    fn runtime() -> Runtime<App> {
        let mut rt = Runtime::new(App::default(), view, (320.0, 160.0), Env::new(false, 2.0));
        rt.frame(0.0);
        rt
    }

    fn tap(rt: &mut Runtime<App>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element keyed {key:?}"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
    }

    fn frames(rt: &mut Runtime<App>, n: usize) {
        for _ in 0..n {
            rt.frame(1.0 / 60.0);
        }
    }

    #[test]
    fn a_press_runs_the_handler_and_a_loading_button_ignores_it() {
        let mut rt = runtime();
        tap(&mut rt, "save");
        frames(&mut rt, 2);
        assert_eq!(rt.state.presses, 1);
        tap(&mut rt, "toggle");
        frames(&mut rt, 30);
        tap(&mut rt, "save");
        frames(&mut rt, 2);
        assert_eq!(rt.state.presses, 1, "a loading button is busy");
    }

    #[test]
    fn loading_swaps_the_label_for_the_dots_as_notra_does() {
        let mut rt = runtime();
        let rest = rt.presented("save/content").unwrap().0;
        let width = rt.presented("save").unwrap().0[2];
        // 14 point label: it travels 0.45 em.
        let lift = 14.0 * 0.45;

        tap(&mut rt, "toggle");
        frames(&mut rt, 4);
        // The copy of the label starts leaving the frame after it mounts, so four frames on it is
        // 50 ms, a third, into `button-swap-out` (150 ms): rising and fading on the ease-out. The
        // label itself already waits below, unseen.
        let out = ease::OUT.eval(50.0 / 150.0);
        let (copy, opacity) = rt.presented("save/content-out").unwrap();
        assert!((opacity - (1.0 - out)).abs() < 0.03, "the leaving label's opacity is {opacity}");
        let top = rt.presented("save").unwrap().0[1];
        assert!((top - copy[1] - lift * out).abs() < 0.15, "the leaving label has risen {} points", top - copy[1]);
        let (label, hidden) = rt.presented("save/content").unwrap();
        assert_eq!(hidden, 0.0);
        assert!((label[1] - (rest[1] + lift)).abs() < 0.01, "the label waits {lift} points below its place");
        assert_eq!(rt.presented("save").unwrap().0[2], width, "the button keeps its width");

        // The dots arrive 70, 110 and 150 ms in, each over 200 ms (`button-swap-in`). At 150 ms
        // the second is 40 ms into its drop.
        frames(&mut rt, 5);
        let home = rt.presented("save/loader").unwrap().0[1];
        let dot = rt.presented("save/loader/dot-1").unwrap().0;
        let rise = ease::OUT.eval(40.0 / 200.0);
        let below = dot[1] - (home + (32.0 - dot[3]) / 2.0);
        assert!((below - lift * (1.0 - rise)).abs() < 0.3, "the second dot is {below} points below its place");
        frames(&mut rt, 40);

        // Loading ends: the dots leave upward (150 ms) and the label waits 70 ms, then comes up
        // from below over 200 ms.
        tap(&mut rt, "toggle");
        frames(&mut rt, 4);
        assert_eq!(rt.presented("save/content").unwrap().1, 0.0, "the label holds for 70 ms");
        frames(&mut rt, 4);
        let arrive = ease::OUT.eval((8.0 / 60.0 - 0.07) / 0.2);
        let (label, opacity) = rt.presented("save/content").unwrap();
        assert!((opacity - arrive).abs() < 0.03, "at 133 ms the label's opacity is {opacity}, expected {arrive}");
        assert!((label[1] - (rest[1] + lift * (1.0 - arrive))).abs() < 0.15, "it rises from below: {}", label[1]);
        frames(&mut rt, 12);
        assert_eq!(rt.presented("save/content").unwrap(), (rest, 1.0), "the label is back in place");
        assert!(rt.find("save/loader").is_none(), "the dots are gone");
    }
}
