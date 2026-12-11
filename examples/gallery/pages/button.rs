//! Gallery page: Button.

use notra_ui::{Button, ButtonSize, ButtonVariant, Theme, icons};
use rune::{El, row};

use crate::{Scene, State};
use crate::frame::{page, section, specimen};

#[derive(Default)]
pub struct Demo {
    pub presses: u32,
    pub saving: bool,
    pub upload: Option<f32>,
}

pub const SCENES: &[Scene] = &[
    ("button_loading", |s| {
        s.page = "button";
        s.button.saving = true;
    }),
    ("button_uploading", |s| {
        s.page = "button";
        s.button.upload = Some(40.0);
    }),
];

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let press = |s: &mut State| s.button.presses += 1;
    let variants = [
        ("Default", ButtonVariant::Default),
        ("Outline", ButtonVariant::Outline),
        ("Secondary", ButtonVariant::Secondary),
        ("Ghost", ButtonVariant::Ghost),
        ("Destructive", ButtonVariant::Destructive),
        ("Link", ButtonVariant::Link),
    ];
    let mut row_variants = row().gap(12.0).center().flex_wrap();
    for (label, v) in variants {
        row_variants =
            row_variants.child(Button::new(label).variant(v).on_press(press).build(t).key(format!("variant-{label}")));
    }

    let sizes = row()
        .gap(12.0)
        .center()
        .child(Button::new("Extra small").size(ButtonSize::Xs).on_press(press).build(t))
        .child(Button::new("Small").size(ButtonSize::Sm).on_press(press).build(t))
        .child(Button::new("Default").on_press(press).build(t))
        .child(Button::new("Large").size(ButtonSize::Lg).on_press(press).build(t))
        .child(Button::new("Disabled").disabled(true).on_press(press).build(t))
        .child(Button::new("Disabled").variant(ButtonVariant::Secondary).disabled(true).build(t));

    let icons_row = row()
        .gap(12.0)
        .center()
        .child(Button::new("New entry").icon(&icons::PLUS).on_press(press).build(t))
        .child(Button::new("Continue").variant(ButtonVariant::Outline).trailing_icon(&icons::ARROW_RIGHT).build(t))
        .child(Button::icon_only(&icons::SETTINGS, "Settings").variant(ButtonVariant::Outline).build(t))
        .child(Button::icon_only(&icons::TRASH, "Delete").variant(ButtonVariant::Ghost).build(t));

    // Save starts loading and Finish ends it; Upload fills in steps and fades out when it is done.
    let busy = row()
        .gap(12.0)
        .center()
        .child(
            Button::new("Save changes")
                .loading(s.button.saving)
                .on_press(|s: &mut State| s.button.saving = true)
                .build(t)
                .key("save"),
        )
        .child(
            Button::new("Finish")
                .variant(ButtonVariant::Ghost)
                .disabled(!s.button.saving)
                .on_press(|s: &mut State| s.button.saving = false)
                .build(t)
                .key("finish"),
        )
        .child(
            Button::new("Upload")
                .variant(ButtonVariant::Outline)
                .progress(s.button.upload)
                .on_press(|s: &mut State| s.button.upload = Some(20.0))
                .build(t)
                .key("upload"),
        )
        .child(
            Button::new("Advance")
                .variant(ButtonVariant::Ghost)
                .disabled(s.button.upload.is_none())
                .on_press(|s: &mut State| {
                    s.button.upload = s.button.upload.map(|p| p + 40.0).filter(|p| *p <= 100.0);
                })
                .build(t)
                .key("advance"),
        )
        .child(Button::new("Publishing").variant(ButtonVariant::Outline).loading(true).build(t))
        .child(Button::new("Uploading").progress(Some(45.0)).build(t));

    page(t, "Button", "Depth primary, outline, secondary, ghost, destructive and link buttons with squircle corners.")
        .child(section(t, "Variants").child(specimen(t, row_variants)))
        .child(section(t, "Sizes").child(specimen(t, sizes)))
        .child(section(t, "Icons").child(specimen(t, icons_row)))
        .child(section(t, "Loading and progress").child(specimen(t, busy)))
}
