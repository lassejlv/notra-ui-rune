//! The tokens every component reads: colours, type, motion and the surface recipes that make
//! Notra's "Depth" look. Components never hard-code a colour; an app that wants Notra's anatomy
//! with its own palette fills a [`Theme`] with its own colours.

use rune::color::hex;
use rune::{Anim, Color, Curve, Easing, El, Shadow, Spring, TextStyle, oklch};

/// A CSS transition, exactly: `ms` milliseconds on `easing`. Reversed mid-flight it turns back at
/// once and takes proportionally less time, as a CSS transition does. Use it wherever Notra's
/// source names a duration and a curve; springs are for what Notra animates with springs.
pub const fn css(ms: f32, easing: Easing) -> Anim {
    Curve::tween_proportional(ms / 1000.0, easing)
}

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

/// The easing curves Notra's styles use.
pub mod ease {
    use rune::Easing;

    pub const LINEAR: Easing = Easing::LINEAR;
    /// Tailwind's default transition curve and `ease-in-out`: `cubic-bezier(0.4, 0, 0.2, 1)`.
    pub const IN_OUT: Easing = Easing::cubic(0.4, 0.0, 0.2, 1.0);
    /// `ease-out` as Notra's site defines it. The site overrides Tailwind's `--ease-out` with
    /// `cubic-bezier(0.23, 1, 0.32, 1)`, so every `ease-out` class in Notra's source means this.
    pub const OUT: Easing = Easing::cubic(0.23, 1.0, 0.32, 1.0);
    /// The CSS keyword `ease-out`, `cubic-bezier(0, 0, 0.58, 1)`: what `element.animate(..)`
    /// and plain CSS get, as opposed to the Tailwind class.
    pub const CSS_OUT: Easing = Easing::EASE_OUT;
    /// Notra's `--ease-emphasized-in-out`: `cubic-bezier(0.65, 0, 0.35, 1)`.
    pub const EMPHASIZED_IN_OUT: Easing = Easing::cubic(0.65, 0.0, 0.35, 1.0);
    /// Tailwind's `ease-in`: `cubic-bezier(0.4, 0, 1, 1)`.
    pub const IN: Easing = Easing::cubic(0.4, 0.0, 1.0, 1.0);
    /// The same curve as [`OUT`] by its usual name (`--ease-emphasized`): `cubic-bezier(0.23, 1, 0.32, 1)`.
    pub const OUT_QUINT: Easing = Easing::cubic(0.23, 1.0, 0.32, 1.0);
    /// `cubic-bezier(0.22, 1, 0.36, 1)`: sliders, progress fills and sheets.
    pub const OUT_EXPO: Easing = Easing::cubic(0.22, 1.0, 0.36, 1.0);
    /// `cubic-bezier(0.45, 0, 0.25, 1)`: swaps that leave before they arrive.
    pub const SWAP: Easing = Easing::cubic(0.45, 0.0, 0.25, 1.0);
    /// The CSS keyword `ease`: `cubic-bezier(0.25, 0.1, 0.25, 1)`.
    pub const EASE: Easing = Easing::EASE;
}

/// How raised surfaces (buttons, checked boxes, switch tracks) are painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finish {
    /// Notra's look: a top-to-bottom gradient, a light rim along the top edge and a short drop shadow.
    Depth,
    /// One solid fill with a border and a soft shadow. No gradient and no rim.
    Flat,
}

/// The raised surfaces Notra draws. Each is a fill, a border and a pair of shadows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    /// The primary action: the theme's primary colour.
    Primary,
    /// A quiet raised control on the page: outline buttons, unchecked boxes, menu triggers.
    Neutral,
    /// The foreground colour as a fill, with the background colour as text.
    Inverse,
    /// A destructive action.
    Destructive,
}

/// Semantic colours for one appearance. Names follow Notra's CSS variables.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub background: Color,
    pub foreground: Color,
    pub card: Color,
    pub popover: Color,
    pub popover_foreground: Color,
    pub primary: Color,
    pub primary_foreground: Color,
    pub secondary: Color,
    pub secondary_foreground: Color,
    pub muted: Color,
    pub muted_foreground: Color,
    /// Between `muted_foreground` and `foreground`: captions that still need to be read.
    pub subtle_foreground: Color,
    pub border: Color,
    pub input: Color,
    pub ring: Color,
    pub destructive: Color,
    pub destructive_foreground: Color,
    pub success: Color,
    pub warning: Color,
    pub info: Color,
    pub merged: Color,
    /// The frame a dualtone surface (dialog, table, card shell) sits in.
    pub shell: Color,
    pub shell_border: Color,
    /// The content card inside a shell.
    pub panel: Color,
    pub panel_border: Color,
    pub row_border: Color,
    pub code: Color,
    pub code_foreground: Color,
    pub sidebar: Color,
    pub sidebar_foreground: Color,
    pub sidebar_accent: Color,
    pub sidebar_accent_foreground: Color,
    pub sidebar_border: Color,
    /// The dim layer behind a dialog.
    pub scrim: Color,
}

/// The type scale, in points. Notra sets everything in Inter, which Rune embeds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Type {
    /// 10 / 14.
    pub xs3: TextStyle,
    /// 11 / 16.
    pub xs2: TextStyle,
    /// 12 / 16.
    pub xs: TextStyle,
    /// 13 / 20, Notra's `text-compact`.
    pub compact: TextStyle,
    /// 14 / 20: body and controls.
    pub sm: TextStyle,
    /// 16 / 24.
    pub base: TextStyle,
    /// 18 / 28.
    pub lg: TextStyle,
    /// 24 / 32.
    pub xl2: TextStyle,
    /// 13 / 20 in the system's monospace face, only for code itself (Code Block, Package
    /// Command). Point it at a sans style to draw code in the UI face.
    pub code: TextStyle,
}

impl Type {
    fn inter() -> Type {
        Type {
            xs3: TextStyle::new(10.0, 400.0).lh(14.0),
            xs2: TextStyle::new(11.0, 400.0).lh(16.0),
            xs: TextStyle::new(12.0, 400.0).lh(16.0),
            compact: TextStyle::new(13.0, 400.0).lh(20.0),
            sm: TextStyle::new(14.0, 400.0).lh(20.0),
            base: TextStyle::new(16.0, 400.0).lh(24.0),
            lg: TextStyle::new(18.0, 400.0).lh(28.0),
            xl2: TextStyle::new(24.0, 400.0).lh(32.0),
            code: TextStyle::new(13.0, 400.0).lh(20.0).mono(),
        }
    }
}

/// `style` at another weight.
pub fn weight(style: TextStyle, weight: f32) -> TextStyle {
    TextStyle { weight, ..style }
}

/// `style` at weight 500.
pub fn medium(style: TextStyle) -> TextStyle {
    weight(style, 500.0)
}

/// `style` at weight 600.
pub fn semibold(style: TextStyle) -> TextStyle {
    weight(style, 600.0)
}

/// `style` with tabular figures, for numbers that must line up.
pub fn tabular(style: TextStyle) -> TextStyle {
    style.features("'tnum' 1")
}

/// The springs components move on. Notra's CSS uses 150 to 200 ms ease-out curves; these land in
/// the same time without bounce.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    /// Colour and border changes: 0.15 s.
    pub fast: Spring,
    /// A thumb or check that travels: 0.2 s.
    pub control: Spring,
    /// Layout that reflows: 0.3 s.
    pub layout: Spring,
    /// A popup arriving: 0.25 s with a trace of bounce.
    pub pop: Spring,
}

/// Everything a component needs to draw itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub dark: bool,
    pub finish: Finish,
    /// Draw Notra's squircle corners. Off, corners are plain circular arcs.
    pub squircle: bool,
    pub c: Palette,
    pub ty: Type,
    pub motion: Motion,
}

fn h(s: &str) -> Color {
    hex(s).expect("a valid hex colour")
}

/// `t` of the way from `a` to `b` in OKLab, as CSS `color-mix(in oklab, a, b t%)` mixes.
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let (x, y) = (a.to_oklab(), b.to_oklab());
    // Premultiplied, so a mix with a transparent colour doesn't drag in its hue.
    let alpha = x[3] + (y[3] - x[3]) * t;
    if alpha <= 0.0 {
        return Color::TRANSPARENT;
    }
    let ch = |i: usize| (x[i] * x[3] * (1.0 - t) + y[i] * y[3] * t) / alpha;
    Color::from_oklab([ch(0), ch(1), ch(2), alpha])
}

/// An outer shadow straight down: CSS `0 y blur spread color`.
pub fn shadow(y: f32, blur: f32, spread: f32, color: Color) -> Shadow {
    Shadow { x: 0.0, y, blur, spread, color, inset: false }
}

/// An inset shadow straight down: CSS `inset 0 y blur color`.
pub fn inset(y: f32, blur: f32, color: Color) -> Shadow {
    Shadow { x: 0.0, y, blur, spread: 0.0, color, inset: true }
}

/// Black at `a`.
pub fn black(a: f32) -> Color {
    Color::BLACK.alpha(a)
}

/// White at `a`.
pub fn white(a: f32) -> Color {
    Color::WHITE.alpha(a)
}

impl Theme {
    /// Notra UI's own theme: the violet primary, cool dark neutrals and the Depth finish.
    pub fn notra(dark: bool) -> Theme {
        let c = if dark {
            Palette {
                background: h("#131316"),
                foreground: h("#fafafa"),
                card: oklch(0.195, 0.006, 270.0),
                popover: oklch(0.195, 0.006, 270.0),
                popover_foreground: oklch(0.985, 0.0, 0.0),
                primary: oklch(0.6056, 0.2189, 292.717),
                primary_foreground: oklch(0.985, 0.0, 0.0),
                secondary: oklch(0.27, 0.006, 270.0),
                secondary_foreground: oklch(0.985, 0.0, 0.0),
                muted: oklch(0.27, 0.006, 270.0),
                muted_foreground: oklch(0.77, 0.006, 270.0),
                subtle_foreground: oklch(0.66, 0.006, 270.0),
                border: oklch(0.31, 0.006, 270.0),
                input: oklch(0.33, 0.006, 270.0),
                ring: oklch(0.6056, 0.2189, 292.717),
                destructive: oklch(0.65, 0.21, 25.0),
                destructive_foreground: h("#fcfcfc"),
                success: oklch(0.7, 0.125, 155.0),
                warning: oklch(0.7, 0.125, 55.0),
                info: oklch(0.7, 0.12, 250.0),
                merged: oklch(0.68, 0.16, 295.0),
                shell: h("#161616"),
                shell_border: h("#232323"),
                panel: h("#1f1f1f"),
                panel_border: h("#333333"),
                row_border: h("#292929"),
                code: oklch(0.21, 0.006, 285.885),
                code_foreground: oklch(0.985, 0.0, 0.0),
                sidebar: oklch(0.17, 0.006, 270.0),
                sidebar_foreground: oklch(0.985, 0.0, 0.0),
                sidebar_accent: oklch(0.245, 0.006, 270.0),
                sidebar_accent_foreground: oklch(0.709, 0.1592, 293.541),
                sidebar_border: oklch(0.275, 0.006, 270.0),
                scrim: black(0.4),
            }
        } else {
            Palette {
                background: h("#ffffff"),
                foreground: h("#171717"),
                card: h("#ffffff"),
                popover: h("#ffffff"),
                popover_foreground: oklch(0.145, 0.0, 0.0),
                primary: oklch(0.56, 0.22, 292.717),
                primary_foreground: oklch(0.997, 0.0, 0.0),
                secondary: oklch(0.97, 0.0, 0.0),
                secondary_foreground: oklch(0.205, 0.0, 0.0),
                muted: h("#f5f5f5"),
                muted_foreground: h("#737373"),
                subtle_foreground: oklch(0.52, 0.0, 0.0),
                border: h("#e5e5e5"),
                input: oklch(0.922, 0.0, 0.0),
                ring: oklch(0.56, 0.22, 292.717),
                destructive: oklch(0.577, 0.245, 27.325),
                destructive_foreground: h("#fafafa"),
                success: oklch(0.55, 0.109, 155.0),
                warning: oklch(0.57, 0.113, 55.0),
                info: oklch(0.55, 0.13, 250.0),
                merged: oklch(0.55, 0.2, 295.0),
                shell: h("#f2f2f2"),
                shell_border: h("#e4e4e4"),
                panel: h("#ffffff"),
                panel_border: h("#e3e3e3"),
                row_border: h("#eeeeee"),
                code: oklch(0.985, 0.0, 0.0),
                code_foreground: oklch(0.141, 0.005, 285.823),
                sidebar: oklch(0.985, 0.0, 0.0),
                sidebar_foreground: oklch(0.145, 0.0, 0.0),
                sidebar_accent: oklch(0.97, 0.0, 0.0),
                sidebar_accent_foreground: oklch(0.205, 0.0, 0.0),
                sidebar_border: oklch(0.922, 0.0, 0.0),
                scrim: black(0.2),
            }
        };
        Theme {
            dark,
            finish: Finish::Depth,
            squircle: true,
            c,
            ty: Type::inter(),
            motion: Motion {
                fast: Spring::new(0.15, 0.0),
                control: Spring::new(0.2, 0.0),
                layout: Spring::new(0.3, 0.0),
                pop: Spring::new(0.25, 0.12),
            },
        }
    }

    /// Notra's anatomy on plain, untinted neutrals with flat fills: a near-black primary on
    /// light and a stone primary on dark, and no hue anywhere in the chrome. A starting point
    /// for a product that keeps its own palette.
    pub fn neutral(dark: bool) -> Theme {
        let mut t = Theme::notra(dark);
        t.finish = Finish::Flat;
        let c = &mut t.c;
        if dark {
            c.background = h("#161616");
            c.foreground = h("#ededed");
            c.card = h("#202020");
            c.popover = h("#2a2a2a");
            c.popover_foreground = h("#ededed");
            c.primary = h("#eeede9");
            c.primary_foreground = h("#171717");
            c.secondary = h("#262626");
            c.secondary_foreground = h("#ededed");
            c.muted = h("#222222");
            c.muted_foreground = h("#a1a1a1");
            c.subtle_foreground = h("#8a8a8a");
            c.border = h("#2e2e2e");
            c.input = h("#2e2e2e");
            c.ring = h("#ededed");
            c.shell = h("#0c0c0c");
            c.shell_border = h("#242424");
            c.panel = h("#202020");
            c.panel_border = h("#2e2e2e");
            c.row_border = h("#262626");
            c.code = h("#1a1a1a");
            c.code_foreground = h("#ededed");
            c.sidebar = h("#0c0c0c");
            c.sidebar_foreground = h("#ededed");
            c.sidebar_accent = h("#202020");
            c.sidebar_accent_foreground = h("#ededed");
            c.sidebar_border = h("#242424");
        } else {
            c.primary = h("#171717");
            c.primary_foreground = h("#ffffff");
            c.ring = h("#171717");
        }
        t
    }

    /// This theme with flat fills in place of the Depth gradients.
    pub fn flat(mut self) -> Theme {
        self.finish = Finish::Flat;
        self
    }

    /// This theme with another primary colour and the text colour that sits on it. The focus
    /// ring follows.
    pub fn with_primary(mut self, primary: Color, foreground: Color) -> Theme {
        self.c.primary = primary;
        self.c.primary_foreground = foreground;
        self.c.ring = primary;
        self
    }

    /// Black or white at `a`, whichever shows on this appearance's surfaces.
    pub fn ink(&self, a: f32) -> Color {
        self.c.foreground.alpha(a)
    }

    /// Rounds `e` as CSS `border-radius: r` with `corner-shape: squircle` does. A squircle
    /// spends its whole radius easing into the edge, so it reads tighter than a circle of the
    /// same radius; Rune's continuous corner at 0.65 r covers the same span.
    pub fn corner(&self, e: El, r: f32) -> El {
        if self.squircle { e.radius(r * 0.65).continuous_corners() } else { e.radius(r * 0.62) }
    }

    /// The fill, border and shadows of a raised surface, without a radius or hover.
    pub fn raised(&self, e: El, surface: Surface) -> El {
        let c = &self.c;
        let rim = |a: f32| inset(1.0, 0.0, white(a));
        let (top, bottom, border, shadows): (Color, Color, Color, [Shadow; 2]) = match surface {
            Surface::Primary => (
                mix(c.primary, Color::BLACK, 0.08),
                mix(c.primary, Color::BLACK, 0.20),
                c.primary.alpha(0.6),
                [rim(0.28), shadow(1.0, 2.0, 0.0, black(0.18))],
            ),
            Surface::Destructive => {
                let (a, b) = if self.dark { (0.20, 0.30) } else { (0.0, 0.12) };
                (
                    mix(c.destructive, Color::BLACK, a),
                    mix(c.destructive, Color::BLACK, b),
                    c.destructive.alpha(0.6),
                    [rim(0.28), shadow(1.0, 2.0, 0.0, black(0.18))],
                )
            }
            Surface::Inverse => (
                mix(c.background, c.foreground, 0.85),
                c.foreground,
                c.foreground.alpha(0.6),
                [rim(0.28), shadow(1.0, 2.0, 0.0, black(0.18))],
            ),
            Surface::Neutral if self.dark => {
                (c.input, c.muted, c.border, [rim(0.06), shadow(1.0, 2.0, 0.0, black(0.4))])
            }
            Surface::Neutral => (c.background, c.muted, c.border, [rim(0.7), shadow(1.0, 2.0, 0.0, black(0.06))]),
        };
        match self.finish {
            Finish::Depth => {
                e.fill(bottom).gradient(top, bottom).border(1.0, border).box_shadow(shadows[0]).box_shadow(shadows[1])
            }
            Finish::Flat => {
                let fill = match surface {
                    Surface::Primary => c.primary,
                    Surface::Destructive => c.destructive,
                    Surface::Inverse => c.foreground,
                    Surface::Neutral => {
                        if self.dark {
                            c.secondary
                        } else {
                            c.background
                        }
                    }
                };
                let edge = match surface {
                    Surface::Neutral => c.border,
                    _ => mix(fill, c.foreground, 0.12),
                };
                e.fill(fill).border(1.0, edge).box_shadow(shadow(
                    1.0,
                    2.0,
                    0.0,
                    black(if self.dark { 0.4 } else { 0.08 }),
                ))
            }
        }
    }

    /// The text colour that sits on a raised surface.
    pub fn on(&self, surface: Surface) -> Color {
        match surface {
            Surface::Primary => self.c.primary_foreground,
            Surface::Neutral => self.c.foreground,
            Surface::Inverse => self.c.background,
            Surface::Destructive => Color::WHITE,
        }
    }

    /// Hover for a raised surface: Depth brightens a coloured surface and dims a light one, as
    /// Notra's `hover:brightness` does; Flat lays a 5% step of the text colour over the fill.
    pub fn raised_hover(&self, e: El, surface: Surface) -> El {
        match self.finish {
            Finish::Depth => {
                let k = match surface {
                    Surface::Neutral if self.dark => 1.25,
                    Surface::Neutral => 0.97,
                    Surface::Inverse => 0.9,
                    _ => 1.1,
                };
                e.hover_brightness(k)
            }
            Finish::Flat => e.hover(self.on(surface).alpha(0.06)),
        }
    }

    /// The fill of a recessed field: a shade under the page, with a soft inner shadow.
    pub fn field_fill(&self) -> Color {
        if self.dark { mix(self.c.background, Color::BLACK, 0.08) } else { mix(self.c.background, self.c.muted, 0.75) }
    }

    /// The border a field shows under the pointer.
    pub fn field_hover_border(&self) -> Color {
        mix(self.c.border, self.c.foreground, 0.12)
    }

    /// The recessed surface Input, Textarea, Combobox and an off switch share.
    pub fn recessed(&self, e: El) -> El {
        e.fill(self.field_fill()).border(1.0, self.c.border).box_shadow(inset(
            1.0,
            2.0,
            black(if self.dark { 0.35 } else { 0.07 }),
        ))
    }

    /// A popup surface: menus, selects, popovers, toasts.
    pub fn floating(&self, e: El) -> El {
        let e = e.fill(self.c.popover).border(1.0, self.c.border);
        if self.dark {
            e.box_shadow(inset(1.0, 0.0, white(0.06))).box_shadow(shadow(8.0, 24.0, -6.0, black(0.5)))
        } else {
            e.box_shadow(inset(1.0, 0.0, white(1.0))).box_shadow(shadow(1.0, 2.0, 0.0, black(0.04))).box_shadow(shadow(
                8.0,
                24.0,
                -6.0,
                black(0.12),
            ))
        }
    }

    /// A card resting on the page.
    pub fn lifted(&self, e: El) -> El {
        if self.dark {
            e.box_shadow(inset(1.0, 0.0, white(0.04))).box_shadow(shadow(1.0, 2.0, 0.0, black(0.4)))
        } else {
            let ink = h("#1a1a1a").alpha(0.06);
            e.box_shadow(shadow(1.0, 2.0, 0.0, ink)).box_shadow(shadow(2.0, 8.0, -2.0, ink))
        }
    }

    /// The content card of a dualtone surface (a table, a metric card): the panel colour, its
    /// hairline and the card shadow. The frame around it is `c.shell` with `c.shell_border`.
    pub fn panel(&self, e: El) -> El {
        let e = e.fill(self.c.panel).border(1.0, self.c.panel_border);
        if self.dark && self.finish == Finish::Flat {
            e
        } else if self.dark {
            e.box_shadow(inset(1.0, 0.0, white(0.05)))
                .box_shadow(Shadow { x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: white(0.015), inset: true })
                .box_shadow(Shadow { x: 0.0, y: 12.0, blur: 18.0, spread: -16.0, color: white(0.035), inset: true })
        } else {
            self.lifted(e)
        }
    }

    /// The keyboard focus ring on a control: 3 points of the ring colour at half strength.
    pub fn focus_ring(&self, e: El) -> El {
        e.focus_ring(3.0, 0.0, self.c.ring.alpha(0.5))
    }

    /// The selection colour inside text fields.
    pub fn selection(&self) -> Color {
        self.c.primary.alpha(if self.dark { 0.4 } else { 0.25 })
    }
}

#[cfg(test)]
mod tests {
    use rune::Color;

    use super::{Finish, Theme, mix};

    #[test]
    fn theme_presets_and_overrides_preserve_invariants() {
        let notra_light = Theme::notra(false);
        let notra_dark = Theme::notra(true);
        assert!(!notra_light.dark);
        assert!(notra_dark.dark);
        assert_eq!(notra_light.finish, Finish::Depth);
        assert_eq!(notra_dark.finish, Finish::Depth);

        let neutral = Theme::neutral(true);
        assert_eq!(neutral.finish, Finish::Flat);
        assert_eq!(notra_light.flat().finish, Finish::Flat);

        let brand = super::h("#2563eb");
        let on_brand = Color::WHITE;
        let custom = Theme::neutral(false).with_primary(brand, on_brand);
        assert_eq!(custom.c.primary, brand);
        assert_eq!(custom.c.primary_foreground, on_brand);
        assert_eq!(custom.c.ring, brand);
    }

    #[test]
    fn mix_interpolates_endpoints_and_midpoint() {
        let near = |a: Color, b: Color| {
            (a.r - b.r).abs() < 1e-4 && (a.g - b.g).abs() < 1e-4 && (a.b - b.b).abs() < 1e-4 && (a.a - b.a).abs() < 1e-4
        };
        assert!(near(mix(Color::BLACK, Color::WHITE, 0.0), Color::BLACK));
        assert!(near(mix(Color::BLACK, Color::WHITE, 1.0), Color::WHITE));
        let mid = mix(Color::BLACK, Color::WHITE, 0.5);
        assert!(mid.r > 0.0 && mid.r < 1.0);
        assert!((mid.r - mid.g).abs() < 1e-4 && (mid.g - mid.b).abs() < 1e-4);
    }
}
