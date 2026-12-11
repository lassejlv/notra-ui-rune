//! Gallery page: Radio Group.

use notra_ui::{RadioGroup, RadioGroupItem, Theme, medium};
use rune::{El, col, row, text};

use crate::frame::{page, section, specimen, stage};
use crate::{Scene, State};

pub struct Demo {
    pub cadence: String,
    pub plan: String,
    pub channel: String,
}

impl Default for Demo {
    fn default() -> Self {
        Demo { cadence: "weekly".into(), plan: "pro".into(), channel: "email".into() }
    }
}

pub const SCENES: &[Scene] = &[("radio_group_basic", |s| {
    s.page = "radio_group";
    s.radio_group.cadence = "manual".into();
    s.radio_group.plan = "basic".into();
    s.radio_group.channel = "slack".into();
})];

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let d = &s.radio_group;
    let cadence = col()
        .w(464.0)
        .gap(12.0)
        .child(text("Publish changelog").font(medium(t.ty.sm)).color(t.c.foreground))
        .child(
            RadioGroup::new("cadence")
                .label("Publish changelog")
                .item(
                    RadioGroupItem::new("release", "Every release")
                        .description("Publish an entry as soon as a release is tagged."),
                )
                .item(
                    RadioGroupItem::new("weekly", "Weekly")
                        .description("Group the week's changes into one entry on Monday."),
                )
                .item(
                    RadioGroupItem::new("manual", "Manually").description("Keep drafts until you publish them yourself."),
                )
                .selected(Some(&d.cadence))
                .on_select(|s: &mut State, id| s.radio_group.cadence = id.to_owned())
                .build(t),
        );

    let plans = RadioGroup::new("plan")
        .label("Plan")
        .cards()
        .item(RadioGroupItem::new("basic", "Basic").description("3 seats"))
        .item(RadioGroupItem::new("pro", "Pro").description("10 seats"))
        .item(RadioGroupItem::new("enterprise", "Enterprise").description("Talk to sales").disabled(true))
        .selected(Some(&d.plan))
        .on_select(|s: &mut State, id| s.radio_group.plan = id.to_owned())
        .build(t);

    let states = row()
        .gap(64.0)
        .child(
            RadioGroup::new("locked")
                .label("Locked")
                .disabled(true)
                .item(RadioGroupItem::new("on", "Disabled, selected"))
                .item(RadioGroupItem::new("off", "Disabled"))
                .selected(Some("on"))
                .build(t),
        )
        .child(
            RadioGroup::new("channel")
                .label("Channel")
                .invalid(true)
                .item(RadioGroupItem::new("email", "Email"))
                .item(RadioGroupItem::new("slack", "Slack"))
                .selected(Some(&d.channel))
                .on_select(|s: &mut State, id| s.radio_group.channel = id.to_owned())
                .build(t),
        );

    page(t, "Radio Group", "Radios with the Depth surface of the primary button, as a list or as selectable cards.")
        .child(section(t, "List").child(specimen(t, cadence)))
        .child(section(t, "Cards").child(stage(t).center().child(col().w(528.0).child(plans))))
        .child(section(t, "States").child(specimen(t, states)))
}
