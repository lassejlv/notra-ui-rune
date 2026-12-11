//! Gallery page: Stepper.

use notra_ui::{
    Button, ButtonSize, ButtonVariant, Stepper, StepperNavigation, StepperStep, StepperVariant, Theme, medium, mix,
};
use rune::{El, col, row, text};

use crate::frame::{page, section, specimen};
use crate::{Scene, State};

pub struct Demo {
    pub rail: usize,
    pub segments: usize,
    pub list: usize,
    pub dots: usize,
    pub status: usize,
    pub status_failed: bool,
    pub status_loading: bool,
}

impl Default for Demo {
    fn default() -> Self {
        Demo { rail: 1, segments: 1, list: 1, dots: 0, status: 0, status_failed: false, status_loading: true }
    }
}

pub const SCENES: &[Scene] = &[("stepper_later", |s| {
    s.page = "stepper";
    s.stepper =
        Demo { rail: 3, segments: 3, list: 2, dots: 2, status: 1, status_failed: true, status_loading: false };
})];

const RAIL: [(&str, &str, &str); 4] = [
    ("brand", "Brand", "What you sell and who you sell it to"),
    ("competitors", "Competitors", "Who you rank against"),
    ("prompts", "Prompts", "What buyers ask AI about you"),
    ("review", "Review", "Check everything before we start tracking"),
];

fn card(t: &Theme, w: f32) -> El {
    col().w(w).padding(20.0).gap(20.0).radius(16.0).fill(t.c.card).border(1.0, t.c.border)
}

fn back_next(t: &Theme, back: fn(&mut State), next: fn(&mut State), first: bool, done: bool) -> El {
    row()
        .w_full()
        .justify_between()
        .child(Button::new("Back").variant(ButtonVariant::Outline).disabled(first).on_press(back).build(t).key("back"))
        .child(Button::new(if done { "Finish" } else { "Continue" }).on_press(next).build(t).key("next"))
}

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let d = &s.stepper;

    // Rail: the step's panel sits under it, with Back and Continue.
    let rail_steps = RAIL.iter().map(|(id, title, _)| StepperStep::new(*id, *title));
    let panel = row()
        .w_full()
        .h(112.0)
        .center()
        .radius(12.0)
        .fill(t.c.muted.alpha(0.4))
        .border(1.0, t.c.border)
        .border_dash(4.0, 3.0)
        .child(text(RAIL[d.rail.min(3)].2).font(t.ty.sm).color(t.c.muted_foreground));
    let rail = col()
        .w(574.0)
        .gap(24.0)
        .child(
            Stepper::new("rail", rail_steps, d.rail)
                .label("Onboarding")
                .on_change(|s: &mut State, i| s.stepper.rail = i)
                .build(t),
        )
        .child(panel)
        .child(back_next(
            t,
            |s| s.stepper.rail = s.stepper.rail.saturating_sub(1),
            |s| s.stepper.rail = (s.stepper.rail + 1).min(3),
            d.rail == 0,
            d.rail == 3,
        ));

    // Segments: one bar per step in a compact card.
    let seg_steps = [
        StepperStep::new("connect", "Connect Google Analytics"),
        StepperStep::new("property", "Choose a property"),
        StepperStep::new("goals", "Pick your goals"),
        StepperStep::new("done", "You're set"),
    ];
    let segments = card(t, 448.0)
        .child(
            Stepper::new("segments", seg_steps, d.segments)
                .variant(StepperVariant::Segments)
                .on_change(|s: &mut State, i| s.stepper.segments = i)
                .build(t),
        )
        .child(
            text("Notra only reads traffic and conversion data. You can disconnect at any time.")
                .font(t.ty.sm)
                .color(t.c.muted_foreground)
                .wrap()
                .max_w(360.0),
        )
        .child(
            row()
                .w_full()
                .justify_end()
                .gap(8.0)
                .child(
                    Button::new("Back")
                        .variant(ButtonVariant::Ghost)
                        .on_press(|s: &mut State| s.stepper.segments = s.stepper.segments.saturating_sub(1))
                        .build(t)
                        .key("seg-back"),
                )
                .child(
                    Button::new("Continue")
                        .on_press(|s: &mut State| s.stepper.segments = (s.stepper.segments + 1).min(3))
                        .build(t)
                        .key("seg-next"),
                ),
        );

    // List: a checklist whose current step shows its content.
    let body = |words: &str, action: &str, key: &str| {
        col()
            .gap(12.0)
            .items_start()
            .child(text(words.to_owned()).font(t.ty.sm).color(t.c.muted_foreground).wrap())
            .child(
                Button::new(action)
                    .size(ButtonSize::Sm)
                    .on_press(|s: &mut State| s.stepper.list = (s.stepper.list + 1).min(3))
                    .build(t)
                    .key(key.to_owned()),
            )
    };
    let list_steps = [
        StepperStep::new("script", "Add the tracking script")
            .description("One line in your site's <head>")
            .content(body("Paste the snippet before the closing head tag of every page.", "I've added it", "list-script")),
        StepperStep::new("verify", "Verify your domain").description("We look for the first page view").content(body(
            "Open any page on acme.com and we'll pick it up within a minute.",
            "Check now",
            "list-verify",
        )),
        StepperStep::new("team", "Invite your team")
            .description("Optional")
            .content(body("Add the people who should see your reports.", "Send invites", "list-team")),
    ];
    let list = card(t, 448.0)
        .child(text("Connect your website").font(medium(t.ty.base)).color(t.c.foreground))
        .child(
            Stepper::new("list", list_steps, d.list)
                .variant(StepperVariant::List)
                .on_change(|s: &mut State, i| s.stepper.list = i)
                .build(t),
        );

    // Dots: a three-slide intro.
    let slides = [
        ("See how AI talks about you", "Notra asks ChatGPT, Claude and Gemini what your buyers ask, every day."),
        ("Know who you're up against", "See which competitors get named beside you, and how often."),
        ("Act on what you find", "Turn every gap into a brief your team can ship this week."),
    ];
    let slide = slides[d.dots.min(2)];
    let dots = card(t, 384.0)
        .gap(16.0)
        .child(
            row()
                .w_full()
                .h(112.0)
                .radius(12.0)
                .fill(mix(t.c.card, t.c.primary, 0.1))
                .border(1.0, t.c.primary.alpha(0.12)),
        )
        .child(
            col()
                .gap(4.0)
                .child(text(slide.0).key("slide-title").font(medium(t.ty.base)).color(t.c.foreground))
                .child(text(slide.1).font(t.ty.sm).color(t.c.muted_foreground).wrap()),
        )
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(
                    Stepper::new(
                        "dots",
                        ["see", "know", "act"].iter().zip(slides).map(|(id, s)| StepperStep::new(*id, s.0)),
                        d.dots,
                    )
                    .variant(StepperVariant::Dots)
                    .navigation(StepperNavigation::Free)
                    .label("Intro")
                    .on_change(|s: &mut State, i| s.stepper.dots = i)
                    .build(t),
                )
                .child(
                    Button::new(if d.dots == 2 { "Done" } else { "Next" })
                        .size(ButtonSize::Sm)
                        .on_press(|s: &mut State| s.stepper.dots = (s.stepper.dots + 1) % 3)
                        .build(t)
                        .key("dots-next"),
                ),
        );

    // Status: a step that is working, and one that failed.
    let status_steps = [
        StepperStep::new("read", "Read site"),
        StepperStep::new("voice", "Learn voice").error(d.status_failed && d.status == 1),
        StepperStep::new("audience", "Find audience"),
        StepperStep::new("save", "Save"),
    ];
    let status = col()
        .w(574.0)
        .gap(20.0)
        .child(
            Stepper::new("status", status_steps, d.status)
                .navigation(StepperNavigation::None)
                .loading(d.status_loading)
                .label("Setting up")
                .build(t),
        )
        .child(
            row()
                .gap(8.0)
                .child(
                    Button::new("Next step")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_press(|s: &mut State| {
                            s.stepper.status = (s.stepper.status + 1) % 4;
                            s.stepper.status_failed = false;
                            s.stepper.status_loading = true;
                        })
                        .build(t)
                        .key("status-next"),
                )
                .child(
                    Button::new("Fail current step")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_press(|s: &mut State| {
                            s.stepper.status = 1;
                            s.stepper.status_failed = true;
                            s.stepper.status_loading = false;
                        })
                        .build(t)
                        .key("status-fail"),
                ),
        );

    page(t, "Stepper", "Progress through a multi-step flow, as a rail, a segmented bar, a checklist or dots.")
        .child(section(t, "Rail").child(specimen(t, rail)))
        .child(section(t, "Segments").child(specimen(t, segments)))
        .child(section(t, "List").child(specimen(t, list)))
        .child(section(t, "Dots").child(specimen(t, dots)))
        .child(section(t, "Loading and failed").child(specimen(t, status)))
}
