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
