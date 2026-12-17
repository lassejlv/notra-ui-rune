//! Input Group: an Input with icons, text, buttons or keycaps inside the field, and one focus
//! ring around all of it.

use rune::{El, Icon, KeyEvent, TextEdit, Tx, col, icon, row, text};
use rune_headless::{self as headless, EditActs};

use super::button::{Button, ButtonSize, ButtonVariant};
use super::input::{FieldLook, InputSize, field_builder_methods, field_editor, field_surface};
use super::kbd::Kbd;
use super::textarea::growing;
use crate::theme::Theme;

enum Addon {
    Icon(&'static Icon),
    Text(String),
    Kbd(String),
    /// A built element: a button, a badge, a spinner.
    Custom(El),
}

/// A text field with leading/trailing icons, text, keycaps or buttons inside one focus ring.
///
/// ```
/// use notra_ui::{InputGroup, Theme, icons};
/// use rune::TextEdit;
///
/// let t = Theme::notra(false);
/// let edit = TextEdit::new("");
/// let _el = InputGroup::new(&edit).leading_icon(&icons::SEARCH).placeholder("Filter…").build(&t);
/// ```
#[must_use]
pub struct InputGroup {
    edit: TextEdit,
    placeholder: String,
    label: Option<String>,
    size: InputSize,
    invalid: bool,
    disabled: bool,
    read_only: bool,
    secure: bool,
    multiline: bool,
    leading: Vec<Addon>,
    trailing: Vec<Addon>,
    footer: Option<El>,
    width: Option<f32>,
    edits: EditActs,
}

impl InputGroup {
    /// A single-line field over the app's `TextEdit`, ready for addons.
    pub fn new(edit: &TextEdit) -> InputGroup {
        InputGroup {
            edit: edit.clone(),
            placeholder: String::new(),
            label: None,
            size: InputSize::Default,
            invalid: false,
            disabled: false,
            read_only: false,
            secure: false,
            multiline: false,
            leading: Vec::new(),
            trailing: Vec::new(),
            footer: None,
            width: None,
            edits: EditActs::default(),
        }
    }

    /// A multi-line field that grows with its text. Pair it with [`InputGroup::footer`] for a
    /// row of actions under the text.
    pub fn area(edit: &TextEdit) -> InputGroup {
        let mut g = InputGroup::new(edit);
        g.multiline = true;
        g
    }

    /// A ghost, extra-small Button shaped to sit inside the field. Finish it as any Button
    /// (`.icon(..)`, `.variant(..)`, `.on_press(..)`, `.build(&t)`) and pass it to
    /// [`InputGroup::trailing`] or [`InputGroup::leading`].
    pub fn button(label: impl Into<String>) -> Button {
        Button::new(label).variant(ButtonVariant::Ghost).size(ButtonSize::Xs).corner_radius(8.0)
    }

    /// As [`InputGroup::button`], showing only an icon. `label` names it for assistive technology.
    pub fn icon_button(glyph: &'static Icon, label: impl Into<String>) -> Button {
        Button::icon_only(glyph, label).variant(ButtonVariant::Ghost).size(ButtonSize::Xs).corner_radius(8.0)
    }

    pub fn size(mut self, size: InputSize) -> Self {
        self.size = size;
        self
    }

    /// Masks the text, as a password field does.
    pub fn secure(mut self, secure: bool) -> Self {
        self.secure = secure;
        self
    }

    /// A fixed width in points. Without it the group fills its parent.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// A muted icon before the text.
    pub fn leading_icon(mut self, glyph: &'static Icon) -> Self {
        self.leading.push(Addon::Icon(glyph));
        self
    }

    /// Plain text before the input, like "https://". It sits flush against what is typed.
    pub fn leading_text(mut self, s: impl Into<String>) -> Self {
        self.leading.push(Addon::Text(s.into()));
        self
    }

    /// Any built element before the text.
    pub fn leading(mut self, e: El) -> Self {
        self.leading.push(Addon::Custom(e));
        self
    }

    /// A muted icon after the text.
    pub fn trailing_icon(mut self, glyph: &'static Icon) -> Self {
        self.trailing.push(Addon::Icon(glyph));
        self
    }

    /// Plain text after the input, like ".usenotra.com".
    pub fn trailing_text(mut self, s: impl Into<String>) -> Self {
        self.trailing.push(Addon::Text(s.into()));
        self
    }

    /// A keycap after the text: the shortcut that focuses the field. Bind the shortcut yourself.
    pub fn trailing_kbd(mut self, keys: impl Into<String>) -> Self {
        self.trailing.push(Addon::Kbd(keys.into()));
        self
    }

    /// Any built element after the text: an [`InputGroup::button`], say.
    pub fn trailing(mut self, e: El) -> Self {
        self.trailing.push(Addon::Custom(e));
        self
    }

    /// A row under a multi-line field, for actions such as a send button.
    pub fn footer(mut self, e: El) -> Self {
        self.footer = Some(e);
        self
    }

    field_builder_methods!();

    pub fn build(self, t: &Theme) -> El {
        let font = self.size.font(t);
        let pad = self.size.pad();
        let look = FieldLook { focused: self.edit.focused, invalid: self.invalid, disabled: self.disabled };
        let field = if self.multiline {
            headless::TextField::area(&self.edit, font)
        } else {
            headless::TextField::input(&self.edit, font)
        }
        .label_opt(self.label)
        .invalid(self.invalid)
        .disabled(self.disabled)
        .read_only(self.read_only)
        .secure(self.secure)
        .with_edits(self.edits);
        let editor = field_editor(t, field, self.placeholder);

        let muted = t.c.muted_foreground;
        let addon = |a: Addon| match a {
            Addon::Icon(g) => (icon(g, 16.0).color(muted).a11y_hidden(), false),
            Addon::Text(s) => (text(s).font(font).color(muted), false),
            Addon::Kbd(keys) => (Kbd::new(keys).build(t), false),
            Addon::Custom(e) => (e, true),
        };

        let shell = if self.multiline {
            let viewport = growing(editor.w_full(), font.line_height, 2, 11);
            let mut shell = col().key("field").child(col().w_full().px(pad).pt(9.0).pb(9.0).child(viewport));
            if let Some(footer) = self.footer {
                shell = shell.child(row().key("footer").w_full().px(7.0).pb(7.0).center_y().child(footer));
            }
            shell
        } else {
            // Text addons sit flush against the input; icons keep 6 points; a button or a keycap
            // at the end sits closer to the edge than text does.
            let mut shell = row().key("field").h(self.size.height()).center_y();
            let leading_text = matches!(self.leading.last(), Some(Addon::Text(_)));
            let has_leading = !self.leading.is_empty();
            let mut left = pad;
            for (i, a) in self.leading.into_iter().enumerate() {
                let (e, custom) = addon(a);
                if i == 0 && custom {
                    left = 4.0;
                }
                shell = shell.child(e.ml(if i == 0 { 0.0 } else { 6.0 }));
            }
            let gap = if !has_leading {
                0.0
            } else if leading_text {
                2.0
            } else {
                6.0
            };
            shell = shell.pl(left).child(editor.grow(1.0).shrink().ml(gap));
            let mut right = pad;
            let count = self.trailing.len();
            for (i, a) in self.trailing.into_iter().enumerate() {
                let last = i + 1 == count;
                let kbd = matches!(a, Addon::Kbd(_));
                let (e, custom) = addon(a);
                if last && custom {
                    right = 4.0;
                } else if last && kbd {
                    right = 9.0;
                }
                shell = shell.child(e.ml(6.0));
            }
            shell.pr(right)
        };
        let shell = match self.width {
            Some(w) => shell.w(w),
            None => shell.w_full(),
        };
        headless::TextField::textbox_container(field_surface(t, shell, look))
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, El, Env, Runtime, TextEdit, col};

    use crate::{InputGroup, Theme};

    struct App {
        slug: TextEdit,
        cleared: usize,
        note: TextEdit,
        sent: usize,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        let clear = InputGroup::button("Clear").on_press(|s: &mut App| {
            s.slug.text.clear();
            s.cleared += 1;
        });
        let send = InputGroup::button("Send").on_press(|s: &mut App| s.sent += 1);
        col()
            .padding(20.0)
            .w_full()
            .gap(16.0)
            .child(
                InputGroup::new(&s.slug)
                    .label("Workspace URL")
                    .leading_text("https://")
                    .trailing(clear.build(&t).key("clear"))
                    .on_edit(|s: &mut App| &mut s.slug)
                    .build(&t)
                    .key("url"),
            )
            .child(
                InputGroup::area(&s.note)
                    .label("Note")
                    .footer(send.build(&t).key("send"))
                    .on_edit(|s: &mut App| &mut s.note)
                    .build(&t)
                    .key("note"),
            )
    }

    #[test]
    fn addons_and_footer_actions_work_alongside_editing() {
        let app = App { slug: TextEdit::new(""), cleared: 0, note: TextEdit::new(""), sent: 0 };
        let mut rt = Runtime::new(app, view, (420.0, 260.0), Env::new(false, 2.0));
        rt.frame(0.0);

        let (x, y) = rt.find("url").expect("the input group is drawn");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        rt.paste("acme");
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.slug.text, "acme");

        let (bx, by) = rt.find("clear").expect("trailing button is drawn");
        rt.pointer_down(bx, by);
        rt.pointer_up(bx, by);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.cleared, 1);
        assert_eq!(rt.state.slug.text, "");

        let (sx, sy) = rt.find("send").expect("footer button is drawn");
        rt.pointer_down(sx, sy);
        rt.pointer_up(sx, sy);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.sent, 1);
    }
}
