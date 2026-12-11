//! Gallery page: Agent Spinner.

use notra_ui::{AgentSpinner, AgentSpinnerVariant, Button, ButtonSize, ButtonVariant, Theme};
use rune::{El, col, row, text};

use crate::frame::{page, section, stage};
use crate::{Scene, State};

pub struct Demo {
    pub active: bool,
}

impl Default for Demo {
    fn default() -> Self {
        Demo { active: true }
    }
}

pub const SCENES: &[Scene] = &[("agent_spinner_still", |s| {
    s.page = "agent_spinner";
    s.agent_spinner.active = false;
})];

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let active = s.agent_spinner.active;
    let ink = t.c.muted_foreground;
    let overview = row()
        .gap(8.0)
        .center_y()
        .child(AgentSpinner::new().size(14.0).color(ink).active(active).build(t))
        .child(text("Thinking").font(t.ty.sm).color(ink));

    let mut variants = row().gap(24.0).center();
    for (label, variant) in [
        ("Thinking", AgentSpinnerVariant::Orbit),
        ("Reading", AgentSpinnerVariant::Scan),
        ("Checking", AgentSpinnerVariant::Check),
        ("Committing", AgentSpinnerVariant::Commit),
    ] {
        variants = variants.child(
            col()
                .w(72.0)
                .gap(12.0)
                .items_center()
                .child(
                    AgentSpinner::new().variant(variant).size(32.0).active(active).label(label).build(t).key(label),
                )
                .child(text(label).font(t.ty.xs).color(ink).a11y_hidden()),
        );
    }
    let toggle = Button::new(if active { "Stop" } else { "Start" })
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::Sm)
        .on_press(|s: &mut State| s.agent_spinner.active = !s.agent_spinner.active)
        .build(t)
        .key("toggle");

    page(t, "Agent Spinner", "The agent mark with dots that move by what the agent is doing.")
        .child(section(t, "Overview").child(stage(t).center().child(overview)))
        .child(section(t, "Variants").child(stage(t).center().child(variants)))
        .child(section(t, "Active").child(stage(t).center().child(toggle)))
}
