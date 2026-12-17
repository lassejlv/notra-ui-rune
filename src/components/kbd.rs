//! Kbd: a keycap. Modifier symbols are drawn on the cap height of the label, so a whole shortcut
//! reads as one key.

use rune::{El, Icon, icon, row, text};

use crate::theme::{Theme, black, inset, medium, shadow, tabular, white};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KbdSize {
    /// 12 point label, 20 points tall.
    #[default]
    Default,
    /// 14 point label.
    Lg,
    /// 20 point label.
    Xl,
}

/// The surface a keycap sits on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KbdTone {
    /// On the page or in a field.
    #[default]
    Default,
    /// Inside a primary button.
    OnPrimary,
    /// Inside a tooltip, which is the inverse of the page.
    OnInverse,
}

struct Glyph {
    icon: Icon,
    /// Width on the 10-unit grid whose height is the cap height.
    width: f32,
}

macro_rules! glyph {
    ($name:literal, $width:literal, $($d:literal),+) => {
        Glyph {
            icon: Icon::svg(
                concat!("notra-kbd-", $name),
                concat!(
                    r#"<svg viewBox="0 0 "#, $width, r#" 10" fill="none">"#,
                    $(
                        r#"<path d=""#, $d,
                        r#"" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/>"#,
                    )+
                    "</svg>"
                ),
            ),
            width: $width,
        }
    };
}

static COMMAND: Glyph = glyph!(
    "command",
    10.0,
    "M6.45 2.1V7.9A1.45 1.45 0 1 0 7.9 6.45H2.1A1.45 1.45 0 1 0 3.55 7.9V2.1A1.45 1.45 0 1 0 2.1 3.55H7.9A1.45 1.45 0 1 0 6.45 2.1"
);
static SHIFT: Glyph = glyph!("shift", 10.0, "M5 0.65L9.35 5.3H6.75V9.35H3.25V5.3H0.65Z");
static OPTION: Glyph = glyph!("option", 11.0, "M0.65 0.65H3.7L7.3 9.35H10.35", "M6.6 0.65H10.35");
static CONTROL: Glyph = glyph!("control", 8.4, "M0.65 4.6L4.2 0.65L7.75 4.6");
static RETURN: Glyph =
    glyph!("return", 10.0, "M9.35 0.65V5.1A1.4 1.4 0 0 1 7.95 6.5H0.65", "M3.5 3.65L0.65 6.5L3.5 9.35");
static BACKSPACE: Glyph = glyph!(
    "backspace",
    13.5,
    "M4.4 0.65H11.6A1.25 1.25 0 0 1 12.85 1.9V8.1A1.25 1.25 0 0 1 11.6 9.35H4.4L0.65 5Z",
    "M6.75 3.35L10.05 6.65M10.05 3.35L6.75 6.65"
);
static TAB: Glyph = glyph!("tab", 11.0, "M0.65 5H8.1", "M4.9 1.8L8.1 5L4.9 8.2", "M10.35 0.65V9.35");
static ARROW_UP: Glyph = glyph!("arrow-up", 9.0, "M4.5 9.35V0.65", "M1 4.15L4.5 0.65L8 4.15");
static ARROW_DOWN: Glyph = glyph!("arrow-down", 9.0, "M4.5 0.65V9.35", "M1 5.85L4.5 9.35L8 5.85");
static ARROW_LEFT: Glyph = glyph!("arrow-left", 10.0, "M9.35 5H0.65", "M4.15 1.5L0.65 5L4.15 8.5");
static ARROW_RIGHT: Glyph = glyph!("arrow-right", 10.0, "M0.65 5H9.35", "M5.85 1.5L9.35 5L5.85 8.5");

fn glyph_for(c: char) -> Option<(&'static Glyph, &'static str)> {
    Some(match c {
        '⌘' => (&COMMAND, "Command"),
        '⇧' => (&SHIFT, "Shift"),
        '⌥' => (&OPTION, "Option"),
        '⌃' => (&CONTROL, "Control"),
        '↵' | '↩' | '⏎' => (&RETURN, "Return"),
        '⌫' => (&BACKSPACE, "Delete"),
        '⇥' => (&TAB, "Tab"),
        '↑' => (&ARROW_UP, "Up"),
        '↓' => (&ARROW_DOWN, "Down"),
        '←' => (&ARROW_LEFT, "Left"),
        '→' => (&ARROW_RIGHT, "Right"),
        _ => return None,
    })
}

enum Token {
    Glyph(&'static Glyph),
    Text(String),
}

/// Splits "⌥⇧⌘S" or "Ctrl K" into glyphs and text runs. The flag says a space came before the
/// token, which adds a word gap. The second value is the shortcut as it is spoken.
fn tokenize(keys: &str) -> (Vec<(Token, bool)>, String) {
    let mut tokens = Vec::new();
    let mut spoken: Vec<String> = Vec::new();
    let mut run = String::new();
    let (mut spaced, mut run_spaced) = (false, false);
    let flush = |run: &mut String, run_spaced: bool, tokens: &mut Vec<(Token, bool)>, spoken: &mut Vec<String>| {
        if !run.is_empty() {
            spoken.push(run.clone());
            tokens.push((Token::Text(std::mem::take(run)), run_spaced));
        }
    };
    for c in keys.chars() {
        if c.is_whitespace() {
            flush(&mut run, run_spaced, &mut tokens, &mut spoken);
            spaced = true;
        } else if let Some((glyph, name)) = glyph_for(c) {
            flush(&mut run, run_spaced, &mut tokens, &mut spoken);
            tokens.push((Token::Glyph(glyph), spaced));
            spoken.push(name.to_owned());
            spaced = false;
        } else {
            if run.is_empty() {
                run_spaced = spaced;
                spaced = false;
            }
            run.push(c);
        }
    }
    flush(&mut run, run_spaced, &mut tokens, &mut spoken);
    (tokens, spoken.join(" "))
}

/// A keyboard shortcut keycap badge.
///
/// ```
/// use notra_ui::{Kbd, Theme};
///
/// let t = Theme::notra(false);
/// let _el = Kbd::new("⌘K").build(&t);
/// ```
#[must_use]
pub struct Kbd {
    keys: String,
    size: KbdSize,
    tone: KbdTone,
}

impl Kbd {
    /// A keycap for `keys`: "⌘K", "⌥⇧⌘S", "Ctrl K", "Esc". The symbols ⌘ ⇧ ⌥ ⌃ ↵ ⌫ ⇥ and the
    /// arrows are drawn; everything else is text.
    pub fn new(keys: impl Into<String>) -> Kbd {
        Kbd { keys: keys.into(), size: KbdSize::Default, tone: KbdTone::Default }
    }

    pub fn size(mut self, size: KbdSize) -> Self {
        self.size = size;
        self
    }

    pub fn tone(mut self, tone: KbdTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.c;
        let em = match self.size {
            KbdSize::Default => 12.0,
            KbdSize::Lg => 14.0,
            KbdSize::Xl => 20.0,
        };
        let font = tabular(medium(rune::TextStyle::new(em, 500.0).lh(em)));
        // Inter's capitals are 0.727 em tall.
        let cap = em * 0.727;
        let ink = match self.tone {
            KbdTone::Default => c.muted_foreground,
            KbdTone::OnPrimary => c.primary_foreground.alpha(0.8),
            KbdTone::OnInverse => c.background,
        };
        let (tokens, spoken) = tokenize(&self.keys);
        let side = em * 1.6667;
        let mut e = row()
            .role("note")
            .label(spoken)
            .h(side)
            .min_w(side)
            .px(em * 0.5 + 1.0)
            .gap(em * 0.12)
            .center()
            .radius(em * 0.3);
        e = match self.tone {
            KbdTone::Default if t.dark => e
                .fill(c.muted)
                .border(1.0, c.border)
                .box_shadow(inset(1.0, 0.0, white(0.04)))
                .box_shadow(shadow(1.0, 2.0, 0.0, black(0.4))),
            KbdTone::Default => {
                e.fill(c.background).border(1.0, c.border).box_shadow(shadow(1.0, 2.0, 0.0, black(0.06)))
            }
            KbdTone::OnPrimary => e.fill(c.primary_foreground.alpha(0.1)).border(1.0, c.primary_foreground.alpha(0.2)),
            KbdTone::OnInverse => e.fill(c.background.alpha(if t.dark { 0.1 } else { 0.2 })),
        };
        for (token, spaced) in tokens {
            let gap = if spaced { em * 0.18 } else { 0.0 };
            e = e.child(match token {
                // The icon's box is square: size it so the glyph's 10 units span the cap height.
                Token::Glyph(g) => icon(&g.icon, cap * g.width.max(10.0) / 10.0).color(ink).ml(gap).a11y_hidden(),
                Token::Text(s) => text(s).font(font).color(ink).ml(gap).a11y_hidden(),
            });
        }
        e
    }
}

#[cfg(test)]
mod tests {
    use super::{Token, tokenize};

    #[test]
    fn symbols_become_glyphs_and_spaces_separate_words() {
        let (tokens, spoken) = tokenize("⌥⇧⌘S");
        assert_eq!(tokens.len(), 4);
        assert!(matches!(tokens[3].0, Token::Text(ref s) if s == "S"));
        assert_eq!(spoken, "Option Shift Command S");

        let (tokens, spoken) = tokenize("Ctrl K");
        assert_eq!(tokens.len(), 2);
        assert!(!tokens[0].1 && tokens[1].1, "only the second word carries the word gap");
        assert_eq!(spoken, "Ctrl K");
    }
}
