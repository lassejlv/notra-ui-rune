//! Label: the name above a field, and Field, which stacks a label, a control and a line of help.

use rune::{El, Icon, col, icon, row, text};
use rune_headless as headless;

use crate::theme::{Theme, medium};

pub struct Label {
    text: String,
    glyph: Option<&'static Icon>,
    disabled: bool,
}

impl Label {
    pub fn new(text: impl Into<String>) -> Label {
        Label { text: text.into(), glyph: None, disabled: false }
    }

    /// A small muted icon before the text.
    pub fn icon(mut self, glyph: &'static Icon) -> Self {
        self.glyph = Some(glyph);
        self
    }

    /// Dims the label with the disabled field it names.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let mut e = row().gap(6.0).center_y();
        if let Some(g) = self.glyph {
            e = e.child(icon(g, 14.0).color(t.c.muted_foreground));
        }
        e = e.child(text(self.text).key("label").font(medium(t.ty.sm).lh(14.0)).color(t.c.foreground));
        if self.disabled { e.opacity(0.5) } else { e }
    }
}

/// A label, the control it names and an optional description or error, 8 points apart.
pub struct Field {
    label: String,
    control: El,
    description: Option<String>,
    error: Option<String>,
    disabled: bool,
}

impl Field {
    /// `control` is any built field: an Input, a Textarea, a Select trigger. Give the control
    /// the same text as its accessible `label` so assistive technology reads the name once.
    pub fn new(label: impl Into<String>, control: El) -> Field {
        Field { label: label.into(), control, description: None, error: None, disabled: false }
    }

    /// A muted line of help under the control.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// What is wrong with the value, in the destructive colour. It replaces the description
    /// and is announced as it appears.
    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Dims the label along with a disabled control.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn build(self, t: &Theme) -> El {
        // The control carries the accessible name; the visible label would read it twice.
        let label = Label::new(self.label).disabled(self.disabled).build(t).a11y_hidden();
        let mut e = col().w_full().gap(8.0).child(label).child(self.control);
        if let Some(error) = self.error {
            e = e.child(headless::TextField::error_live_region(
                text(error).key("error").font(t.ty.compact).color(t.c.destructive).wrap().w_full(),
            ));
        } else if let Some(description) = self.description {
            e = e.child(
                text(description).key("description").font(t.ty.compact).color(t.c.muted_foreground).wrap().w_full(),
            );
        }
        e
    }
}
