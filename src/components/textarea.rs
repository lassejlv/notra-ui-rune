//! Textarea: a multi-line field on the Input surface that grows with its content.

use rune::{El, KeyEvent, ScrollSpec, TextEdit, Tx, col};
use rune_headless::{self as headless, EditActs};

use super::input::{FieldLook, field_builder_methods, field_editor, field_surface};
use crate::theme::Theme;

/// A multi-line editor that is `min` lines tall at least, grows with its text up to `max` lines and
/// scrolls past that. It takes each new line's height at once, as Notra's `field-sizing: content`
/// textarea does; `rune::auto_grow` would spring it.
pub(crate) fn growing(editor: El, line: f32, min: usize, max: usize) -> El {
    col()
        .key("scroll")
        .w_full()
        .shrink()
        .min_h(min as f32 * line)
        .max_h(max as f32 * line)
        .scroll(ScrollSpec { stick_bottom: false })
        .child(editor)
}

/// A multi-line text field that grows with its content up to a row limit.
///
/// ```
/// use notra_ui::{Textarea, Theme};
/// use rune::TextEdit;
///
/// let t = Theme::notra(false);
/// let edit = TextEdit::new("");
/// let _el = Textarea::new(&edit).placeholder("Write a note…").build(&t);
/// ```
#[must_use]
pub struct Textarea {
    edit: TextEdit,
    placeholder: String,
    label: Option<String>,
    invalid: bool,
    disabled: bool,
    read_only: bool,
    rows: (usize, usize),
    min_height: f32,
    return_submits: bool,
    width: Option<f32>,
    edits: EditActs,
}

impl Textarea {
    /// A field over the app's `TextEdit`. Bind it with [`Textarea::on_edit`].
    pub fn new(edit: &TextEdit) -> Textarea {
        Textarea {
            edit: edit.clone(),
            placeholder: String::new(),
            label: None,
            invalid: false,
            disabled: false,
            read_only: false,
            rows: (2, 11),
            min_height: 64.0,
            return_submits: false,
            width: None,
            edits: EditActs::default(),
        }
    }

    /// The fewest and the most lines the field shows. It grows between them with its text and
    /// scrolls past the most. Two to eleven by default, which is Notra's 64 to 240 points.
    pub fn rows(mut self, min: usize, max: usize) -> Self {
        let min = min.max(1);
        self.rows = (min, max.max(min));
        self
    }

    /// The least height of the whole field in points: 64 by default.
    pub fn min_height(mut self, min_height: f32) -> Self {
        self.min_height = min_height;
        self
    }

    /// Return submits and Shift-Return starts a new line, as a chat box does. Off by default:
    /// Return starts a new line and ⌘ or Ctrl Return submits.
    pub fn return_submits(mut self, on: bool) -> Self {
        self.return_submits = on;
        self
    }

    /// Replaces the handlers collected so far, for a component that wraps a Textarea.
    pub(crate) fn with_edits(mut self, edits: EditActs) -> Self {
        self.edits = edits;
        self
    }

    /// A fixed width in points. Without it the field fills its parent.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    field_builder_methods!();

    pub fn build(self, t: &Theme) -> El {
        let field = headless::TextField::area(&self.edit, t.ty.sm)
            .label_opt(self.label)
            .invalid(self.invalid)
            .disabled(self.disabled)
            .read_only(self.read_only)
            .return_inserts_newline(!self.return_submits)
            .with_edits(self.edits);
        let editor = field_editor(t, field, self.placeholder).w_full();
        let viewport = growing(editor, t.ty.sm.line_height, self.rows.0, self.rows.1);
        // 10 and 8 points of padding plus the border, and Notra's 64 point floor.
        let shell = col().key("field").px(11.0).py(9.0).min_h(self.min_height).child(viewport);
        let shell = match self.width {
            Some(w) => shell.w(w),
            None => shell.w_full(),
        };
        let look = FieldLook { focused: self.edit.focused, invalid: self.invalid, disabled: self.disabled };
        headless::TextField::textbox_container(field_surface(t, shell, look))
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, TextEdit, col};

    use crate::{Textarea, Theme};

    struct App {
        body: TextEdit,
        return_submits: bool,
        submitted: Option<String>,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        col().padding(20.0).w_full().child(
            Textarea::new(&s.body)
                .placeholder("Write a note")
                .return_submits(s.return_submits)
                .on_edit(|s: &mut App| &mut s.body)
                .on_submit(|s: &mut App, _| s.submitted = Some(s.body.text.clone()))
                .build(&t)
                .key("area"),
        )
    }

    #[test]
    fn return_inserts_newline_by_default_and_submits_when_enabled() {
        let app = App { body: TextEdit::new(""), return_submits: false, submitted: None };
        let mut rt = Runtime::new(app, view, (360.0, 200.0), Env::new(false, 2.0));
        rt.frame(0.0);
        let (x, y) = rt.find("area").expect("the textarea is drawn");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);

        rt.paste("First");
        rt.key(KeyEvent { key: Key::Enter, mods: Mods::default() });
        rt.paste("Second");
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.body.text, "First\nSecond");
        assert!(rt.state.submitted.is_none());

        let chat = App { body: TextEdit::new("Hello"), return_submits: true, submitted: None };
        let mut rt = Runtime::new(chat, view, (360.0, 200.0), Env::new(false, 2.0));
        rt.frame(0.0);
        let (x, y) = rt.find("area").expect("the textarea is drawn");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        rt.key(KeyEvent { key: Key::Enter, mods: Mods::default() });
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.submitted.as_deref(), Some("Hello"));
    }
}
