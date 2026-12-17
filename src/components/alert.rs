//! Alert: an inline message on a quiet card, with the status icon in a tinted chip.

use rune::{Color, El, Icon, col, el, icon, row, text};

use crate::icons;
use crate::theme::{Theme, black, medium, mix, shadow, white};

/// The status an alert carries. The card stays neutral in every variant; only the icon chip
/// takes the colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlertVariant {
    /// A plain note with no icon.
    #[default]
    Default,
    Info,
    Success,
    Warning,
    Destructive,
}

/// The tone of a status chip: the colour of its icon, and of its wash at 12%.
pub(crate) fn alert_tone(t: &Theme, variant: AlertVariant) -> Color {
    match variant {
        AlertVariant::Default => t.c.muted_foreground,
        AlertVariant::Info => t.c.info,
        AlertVariant::Success => t.c.success,
        AlertVariant::Warning => t.c.warning,
        AlertVariant::Destructive => t.c.destructive,
    }
}

/// The 24-point tinted chip that holds a status icon, shared by alerts and toasts.
pub(crate) fn alert_chip(t: &Theme, glyph: El, tone: Color, fill: Color) -> El {
    t.corner(el().key("icon").size(24.0, 24.0).center().fill(fill), 8.0).child(glyph.color(tone)).a11y_hidden()
}

/// An inline status message with an optional title and action button.
///
/// ```
/// use notra_ui::{Alert, AlertVariant, Theme};
///
/// let t = Theme::notra(false);
/// let _el = Alert::titled("Saved", "Changes are live.").variant(AlertVariant::Success).build(&t);
/// ```
#[must_use]
pub struct Alert {
    title: Option<String>,
    message: Option<String>,
    variant: AlertVariant,
    glyph: Option<Option<&'static Icon>>,
    action: Option<El>,
}

impl Alert {
    /// An alert that says `message` on one or more lines of body text.
    pub fn new(message: impl Into<String>) -> Alert {
        Alert { title: None, message: Some(message.into()), variant: AlertVariant::Default, glyph: None, action: None }
    }

    /// An alert with a title and, under it, a description in smaller muted text.
    pub fn titled(title: impl Into<String>, description: impl Into<String>) -> Alert {
        Alert {
            title: Some(title.into()),
            message: Some(description.into()),
            variant: AlertVariant::Default,
            glyph: None,
            action: None,
        }
    }

    pub fn variant(mut self, variant: AlertVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Replaces the variant's icon.
    pub fn icon(mut self, glyph: &'static Icon) -> Self {
        self.glyph = Some(Some(glyph));
        self
    }

    /// Hides the variant's icon.
    pub fn no_icon(mut self) -> Self {
        self.glyph = Some(None);
        self
    }

    /// A button or link at the trailing edge, centred on the message. A `Button` at
    /// `ButtonSize::Xs` is as tall as the icon chip.
    pub fn action(mut self, action: El) -> Self {
        self.action = Some(action);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.c;
        let tone = alert_tone(t, self.variant);
        let glyph: Option<&'static Icon> = match self.glyph {
            Some(g) => g,
            None => match self.variant {
                AlertVariant::Default => None,
                AlertVariant::Info => Some(&icons::INFO),
                AlertVariant::Success => Some(&icons::CIRCLE_CHECK),
                AlertVariant::Warning => Some(&icons::TRIANGLE_ALERT),
                AlertVariant::Destructive => Some(&icons::CIRCLE_ALERT),
            },
        };
        // A hairline ring instead of a border, and a barely there shadow.
        let surface = if t.dark { mix(c.background, c.muted, 0.6) } else { c.background };
        let mut e = row().w_full().gap(10.0).padding(14.0).items_start().radius(12.0).fill(surface);
        e = if t.dark {
            e.box_shadow(shadow(0.0, 0.0, 1.0, white(0.07)))
        } else {
            e.box_shadow(shadow(0.0, 0.0, 1.0, black(0.07))).box_shadow(shadow(1.0, 2.0, 0.0, black(0.05)))
        };
        if let Some(g) = glyph {
            e = e.child(alert_chip(t, icon(g, 14.0), tone, tone.alpha(0.12)));
        }

        let mut content = col().key("content").grow(1.0).shrink().min_w(0.0).self_center().gap(2.0);
        let titled = self.title.is_some();
        if let Some(title) = self.title {
            content = content
                .child(text(title).key("title").font(medium(t.ty.sm).lh(19.25)).color(c.foreground).wrap().w_full());
        }
        if let Some(message) = self.message {
            let body = text(message).key("description").wrap().w_full();
            content = content.child(if titled {
                body.font(t.ty.compact.lh(17.6)).color(c.muted_foreground)
            } else {
                body.font(t.ty.sm).color(c.foreground)
            });
        }
        e = e.child(content);
        if let Some(action) = self.action {
            e = e.child(row().key("action").ml(6.0).gap(6.0).self_center().child(action));
        }
        // A failure or a warning interrupts; anything else is read when the user is idle.
        let urgent = matches!(self.variant, AlertVariant::Destructive | AlertVariant::Warning);
        e.role(if urgent { "alert" } else { "status" })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Button, ButtonSize, ButtonVariant};
    use rune::{Cx, Env, Runtime};

    #[derive(Default)]
    struct App {
        reconnected: bool,
    }

    fn view(_: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        col().padding(20.0).w_full().child(
            Alert::titled("GitHub access expires in 3 days", "Reconnect to keep changelogs generating.")
                .variant(AlertVariant::Warning)
                .action(
                    Button::new("Reconnect")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Xs)
                        .on_press(|s: &mut App| s.reconnected = true)
                        .build(&t)
                        .key("reconnect"),
                )
                .build(&t)
                .key("alert"),
        )
    }

    #[test]
    fn a_warning_is_an_alert_and_its_action_runs() {
        let mut rt = Runtime::new(App::default(), view, (560.0, 200.0), Env::new(false, 2.0));
        rt.frame(0.0);
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("GitHub access expires in 3 days"), "the title is read: {tree}");
        assert!(tree.to_lowercase().contains("alert"), "a warning has the alert role: {tree}");

        let (x, y) = rt.find("reconnect").expect("the action is drawn");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..10 {
            rt.frame(1.0 / 60.0);
        }
        assert!(rt.state.reconnected);
    }
}
