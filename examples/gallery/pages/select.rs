//! Gallery page: Select.

use notra_ui::{Select, SelectOption, SelectSize, SelectVariant, Theme};
use rune::{El, col, row, text};

use crate::frame::{page, section, stage};
use crate::{Scene, State};

pub struct Demo {
    /// Which select is open, by key.
    pub open: Option<&'static str>,
    pub frequency: String,
    pub compact: String,
    pub plan: Option<String>,
}

impl Default for Demo {
    fn default() -> Self {
        Demo { open: None, frequency: "weekly".to_owned(), compact: "weekly".to_owned(), plan: None }
    }
}

pub const SCENES: &[Scene] = &[("select_open", |s| {
    s.page = "select";
    s.select.open = Some("frequency");
})];

fn frequency_options() -> [SelectOption; 4] {
    [
        SelectOption::new("daily", "Daily").group("Frequency"),
        SelectOption::new("weekly", "Weekly").group("Frequency"),
        SelectOption::new("monthly", "Monthly").group("Frequency"),
        SelectOption::new("custom", "Custom").disabled(true),
    ]
}

fn toggle(key: &'static str) -> impl Fn(&mut State) + 'static {
    move |s: &mut State| s.select.open = if s.select.open == Some(key) { None } else { Some(key) }
}

fn field(t: &Theme, label: &str, control: El) -> El {
    col().gap(8.0).child(text(label.to_owned()).font(t.ty.sm).color(t.c.foreground)).child(control)
}

pub fn view(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let d = &s.select;
    let close = |s: &mut State| s.select.open = None;

    let frequency = Select::new("frequency")
        .label("Frequency")
        .options(frequency_options())
        .value(Some(&d.frequency))
        .open(d.open == Some("frequency"))
        .width(192.0)
        .on_toggle(toggle("frequency"))
        .on_close(close)
        .on_choose(|s: &mut State, id: &str| s.select.frequency = id.to_owned())
        .build(t, layer);
    let compact = Select::new("compact")
        .label("Compact property")
        .options(frequency_options())
        .value(Some(&d.compact))
        .open(d.open == Some("compact"))
        .size(SelectSize::Sm)
        .variant(SelectVariant::Ghost)
        .on_toggle(toggle("compact"))
        .on_close(close)
        .on_choose(|s: &mut State, id: &str| s.select.compact = id.to_owned())
        .build(t, layer);
    let demo = row().gap(32.0).items_start().child(field(t, "Frequency", frequency)).child(field(
        t,
        "Compact property",
        compact,
    ));

    let plan = Select::new("plan")
        .placeholder("Choose a plan")
        .option(SelectOption::new("free", "Free"))
        .option(SelectOption::new("pro", "Pro"))
        .option(SelectOption::new("team", "Team"))
        .value(d.plan.as_deref())
        .open(d.open == Some("plan"))
        .width(192.0)
        .on_toggle(toggle("plan"))
        .on_close(close)
        .on_choose(|s: &mut State, id: &str| s.select.plan = Some(id.to_owned()))
        .build(t, layer);
    let disabled = Select::new("disabled")
        .label("Region")
        .option(SelectOption::new("eu", "Europe"))
        .value(Some("eu"))
        .width(192.0)
        .disabled(true)
        .build(t, layer);
    let states =
        row().gap(32.0).items_start().child(field(t, "Placeholder", plan)).child(field(t, "Disabled", disabled));

    page(t, "Select", "A Depth button trigger and a popup of options that opens below it.")
        .child(section(t, "Select").child(stage(t).min_h(320.0).justify_center().child(demo)))
        .child(section(t, "Placeholder and disabled").child(stage(t).min_h(220.0).justify_center().child(states)))
}
