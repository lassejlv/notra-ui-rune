//! Input: a single-line text field on Notra's recessed surface, sized to line up with Button.

use rune::{Color, El, KeyEvent, Shadow, TextEdit, Tx, row};
use rune_headless::{self as headless, EditActs};

use crate::theme::{Finish, Theme, css, ease, out_spring};

/// Field heights. They match the Button sizes of the same name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputSize {
    /// 28 points tall, 13 point text.
    Sm,
    /// 32 points tall.
    #[default]
    Default,
    /// 36 points tall.
    Lg,
}

impl InputSize {
    pub fn height(self) -> f32 {
        match self {
            InputSize::Sm => 28.0,
            InputSize::Default => 32.0,
            InputSize::Lg => 36.0,
        }
    }

    /// The space between the field's outer edge and its text.
    pub(crate) fn pad(self) -> f32 {
        match self {
            InputSize::Sm => 9.0,
            InputSize::Default => 11.0,
            InputSize::Lg => 13.0,
        }
    }

    pub(crate) fn font(self, t: &Theme) -> rune::TextStyle {
        if self == InputSize::Sm { t.ty.compact } else { t.ty.sm }
    }
}

/// What a field's surface shows.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct FieldLook {
    pub focused: bool,
    pub invalid: bool,
    pub disabled: bool,
}

/// The recessed surface every text field shares (Input, Textarea, Input Group, Combobox), with
/// its hover, focus, invalid and disabled states. Change the field look here and all follow.
pub(crate) fn field_surface(t: &Theme, e: El, look: FieldLook) -> El {
    let c = &t.c;
    // Depth draws Notra's soft halo outside the border; Flat keeps the ring inside the control,
    // so a focused field still lines up with what sits beside it.
    let ring = |e: El, color: Color, a: f32| match t.finish {
        Finish::Depth => e.outline(3.0, 0.0, color.alpha(a)),
        Finish::Flat => {
            e.box_shadow(Shadow { x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: color.alpha(a.max(0.5)), inset: true })
        }
    };
    // Notra eases a field's fill, border and ring over 150 ms.
    let hover = css(150.0, ease::OUT);
    let mut e = t.corner(t.recessed(e), 12.0).motion(out_spring(150.0)).hover_motion(hover, hover);
    if look.invalid {
        e = e.border(1.0, if t.dark { c.destructive.alpha(0.5) } else { c.destructive });
        e = ring(e, c.destructive, if t.dark { 0.4 } else { 0.2 });
    } else if look.focused && !look.disabled {
        e = e.fill(c.background).border(1.0, c.ring);
        e = ring(e, c.ring, 0.25);
    } else if !look.disabled {
        e = e.hover_border(t.field_hover_border());
    }
    if look.disabled {
        e = e.opacity(0.5);
    }
    e
}

/// The editor inside a field: text, placeholder, caret and selection colours.
pub(crate) fn field_editor(t: &Theme, field: headless::TextField, placeholder: String) -> El {
    field
        .placeholder(placeholder, t.c.muted_foreground)
        .build()
        .color(t.c.foreground)
        .caret(t.c.foreground, t.selection())
}

/// The setters and handlers every text field builder shares. The struct needs `edits: EditActs`,
/// `placeholder: String`, `label: Option<String>`, `invalid`, `disabled` and `read_only` fields.
macro_rules! field_builder_methods {
    () => {
        /// Shown while the field is empty. It also names the field when no label is set.
        pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
            self.placeholder = placeholder.into();
            self
        }

        /// The field's accessible name, for a field without a visible `Label`.
        pub fn label(mut self, label: impl Into<String>) -> Self {
            self.label = Some(label.into());
            self
        }

        /// The destructive border and ring of a value that failed validation.
        pub fn invalid(mut self, invalid: bool) -> Self {
            self.invalid = invalid;
            self
        }

        /// Dims the field to 50% and ignores input.
        pub fn disabled(mut self, disabled: bool) -> Self {
            self.disabled = disabled;
            self
        }

        /// Keeps focus, selection and copy, and refuses edits.
        pub fn read_only(mut self, read_only: bool) -> Self {
            self.read_only = read_only;
            self
        }

        /// Where the field's `TextEdit` lives in the app's state. Without it the field shows
        /// its text and takes no input.
        pub fn on_edit<S: 'static>(mut self, f: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static) -> Self {
            self.edits.edit(f);
            self
        }

        /// Called after the user changes the text.
        pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
            self.edits.change(f);
            self
        }

        /// Called on Return (in a multi-line field, on ⌘ or Ctrl Return).
        pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
            self.edits.submit(f);
            self
        }

        /// Sees each key before the editor does; return true to take it.
        pub fn on_key<S: 'static>(mut self, f: impl Fn(&mut S, &KeyEvent, &mut Tx) -> bool + 'static) -> Self {
            self.edits.key(f);
            self
        }

        /// Called when the field loses focus.
        pub fn on_blur<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
            self.edits.blur(f);
            self
        }
    };
}
pub(crate) use field_builder_methods;

/// A single-line recessed text field sized to align with [`Button`](crate::Button).
///
/// ```
/// use notra_ui::{Input, Theme};
/// use rune::TextEdit;
///
/// let t = Theme::notra(false);
/// let edit = TextEdit::new("");
/// let _el = Input::new(&edit).placeholder("Workspace name").build(&t);
/// ```
#[must_use]
pub struct Input {
    edit: TextEdit,
    placeholder: String,
    label: Option<String>,
    size: InputSize,
    invalid: bool,
    disabled: bool,
    read_only: bool,
    secure: bool,
    width: Option<f32>,
    edits: EditActs,
}

impl Input {
    /// A field over the app's `TextEdit`. Bind it with [`Input::on_edit`].
    pub fn new(edit: &TextEdit) -> Input {
        Input {
            edit: edit.clone(),
            placeholder: String::new(),
            label: None,
            size: InputSize::Default,
            invalid: false,
            disabled: false,
            read_only: false,
            secure: false,
            width: None,
            edits: EditActs::default(),
        }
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

    /// A fixed width in points. Without it the field fills its parent.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    field_builder_methods!();

    pub fn build(self, t: &Theme) -> El {
        let field = headless::TextField::input(&self.edit, self.size.font(t))
            .label_opt(self.label)
            .invalid(self.invalid)
            .disabled(self.disabled)
            .read_only(self.read_only)
            .secure(self.secure)
            .with_edits(self.edits);
        let editor = field_editor(t, field, self.placeholder).grow(1.0).shrink();
        let shell = row().key("field").h(self.size.height()).px(self.size.pad()).center_y().child(editor);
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
    use rune::{Cx, El, Env, Runtime, TextEdit, col};

    use crate::{Input, Theme};

    struct App {
        name: TextEdit,
        submitted: Option<String>,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        col().padding(20.0).w_full().child(
            Input::new(&s.name)
                .placeholder("Workspace name")
                .on_edit(|s: &mut App| &mut s.name)
                .on_submit(|s: &mut App, _| s.submitted = Some(s.name.text.clone()))
                .build(&t)
                .key("name"),
        )
    }

    #[test]
    fn a_press_focuses_the_field_and_typing_reaches_the_app() {
        let app = App { name: TextEdit::new(""), submitted: None };
        let mut rt = Runtime::new(app, view, (320.0, 120.0), Env::new(false, 2.0));
        rt.frame(0.0);
        let (x, y) = rt.find("name").expect("the field is drawn");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        rt.paste("Acme");
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.name.text, "Acme");
        rt.key(rune::KeyEvent { key: rune::Key::Enter, mods: rune::Mods::default() });
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.submitted.as_deref(), Some("Acme"));
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Workspace name"), "the placeholder names the field: {tree}");
    }
}
