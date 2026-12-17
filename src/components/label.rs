//! Label: the name above a field, and Field, which stacks a label, a control and a line of help.

use rune::{El, Icon, col, icon, row, text};
use rune_headless as headless;

use crate::theme::{Theme, medium};

/// A field label with an optional leading icon.
///
/// ```
/// use notra_ui::{Label, Theme};
///
/// let t = Theme::notra(false);
/// let _el = Label::new("Email").build(&t);
/// ```
#[must_use]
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
#[must_use]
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

#[cfg(test)]
mod tests {
    use rune::{Cx, El, Env, Runtime, TextEdit, col};

    use crate::{Field, Input, Label, Theme, icons};

    struct App {
        email: TextEdit,
        error: Option<String>,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        let control = Input::new(&s.email)
            .label("Email")
            .invalid(s.error.is_some())
            .on_edit(|s: &mut App| &mut s.email)
            .build(&t);
        let mut field = Field::new("Email", control).description("We only send release notes.");
        if let Some(err) = &s.error {
            field = field.error(err.clone());
        }
        col()
            .padding(20.0)
            .w_full()
            .gap(12.0)
            .child(Label::new("Standalone").icon(&icons::MAIL).build(&t))
            .child(field.build(&t))
    }

    #[test]
    fn field_shows_description_and_replaces_it_with_error() {
        let valid = App { email: TextEdit::new(""), error: None };
        let mut rt = Runtime::new(valid, view, (360.0, 200.0), Env::new(false, 2.0));
        rt.frame(0.0);
        assert!(rt.find("description").is_some(), "description is drawn when valid");
        assert!(rt.find("error").is_none(), "no error node when valid");
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("We only send release notes."), "description is accessible: {tree}");

        let invalid = App { email: TextEdit::new("bad"), error: Some("Enter a valid address.".into()) };
        let mut rt = Runtime::new(invalid, view, (360.0, 200.0), Env::new(false, 2.0));
        rt.frame(0.0);
        assert!(rt.find("description").is_none(), "error replaces description");
        assert!(rt.find("error").is_some(), "error node is drawn");
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Enter a valid address."), "error is announced: {tree}");
    }
}
