//! Notra UI for Rune.
//!
//! The components of [Notra UI](https://ui.usenotra.com) drawn natively with
//! [Rune](https://github.com/anomalyco/rune). Behaviour (roles, keyboard, focus, dismissal) comes
//! from `rune-headless`; this crate adds Notra's anatomy: the Depth surfaces, squircle corners,
//! sizes, spacing and motion.
//!
//! Every component is a builder that ends in `.build(&theme)` and returns a [`rune::El`].
//! Components that open something above the page (menus, selects, dialogs, tooltips, toasts)
//! take the window's overlay layer too, and the view's outermost element is [`root`]:
//!
//! ```
//! use notra_ui::{Button, ButtonVariant, Switch, Theme};
//! use rune::{Cx, El, col};
//!
//! struct App { sync: bool }
//!
//! fn view(s: &App, cx: &mut Cx<App>) -> El {
//!     let t = Theme::notra(cx.system_dark());
//!     let layer = Vec::new();
//!     let body = col().gap(12.0).padding(24.0).fill(t.c.background)
//!         .child(Switch::new(s.sync).label("Sync").on_toggle(|s: &mut App| s.sync = !s.sync).build(&t))
//!         .child(Button::new("Save").variant(ButtonVariant::Default).on_press(|s: &mut App| s.sync = true).build(&t));
//!     notra_ui::root(body, layer)
//! }
//! # let mut rt = rune::Runtime::new(App { sync: false }, view, (320.0, 200.0), rune::Env::new(false, 2.0));
//! # rt.frame(0.0);
//! ```
//!
//! [`Theme::notra`] is Notra's own palette. An app with its own palette keeps it: build a
//! [`Theme`] from [`Theme::neutral`] or fill [`Palette`] with the app's colours, and the
//! components keep their anatomy.

#![forbid(unsafe_code)]

mod components;
pub mod icons;
mod theme;

pub use components::*;
pub use rune_headless::{Placement, root};
pub use theme::{
    Finish, Motion, Palette, Surface, Theme, Type, black, css, ease, inset, medium, mix, semibold, shadow, tabular,
    weight, white,
};
