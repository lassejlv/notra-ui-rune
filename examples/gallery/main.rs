//! Every Notra UI component on one page each, in a window or as headless renders.
//!
//! ```sh
//! cargo run --example gallery                                             # the window
//! cargo run --example gallery -- --list-scenes
//! cargo run --example gallery -- --snap out/button.png --scene button --theme dark --scale 2
//! cargo run --example gallery -- --snap out/button.png --scene button --neutral   # the neutral theme
//! ```

#![forbid(unsafe_code)]

mod frame;

use notra_ui::{Button, ButtonSize, ButtonVariant, InputGroup, InputSize, Theme, icons, medium};
use rune::{AppSpec, Cx, El, ScrollSpec, TextEdit, col, row, text};

/// A named state for headless renders: `--scene NAME` runs it on the initial state.
pub type Scene = (&'static str, fn(&mut State));

macro_rules! gallery {
    ($($m:ident),* $(,)?) => {
        pub mod pages {
            $(pub mod $m;)*
        }

        /// The gallery's state: which page shows, and each page's own demo state.
        #[derive(Default)]
        pub struct State {
            pub page: &'static str,
            pub neutral: bool,
            pub dark_override: Option<bool>,
            pub filter: TextEdit,
            $(pub $m: pages::$m::Demo,)*
        }

        const PAGES: &[&str] = &[$(stringify!($m)),*];

        fn page_view(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
            match s.page {
                $(stringify!($m) => pages::$m::view(s, t, layer),)*
                _ => frame::page(t, "Notra UI", "Pick a component."),
            }
        }

        fn scenes() -> Vec<Scene> {
            let mut all: Vec<Scene> = Vec::new();
            $(
                all.push((stringify!($m), |s: &mut State| s.page = stringify!($m)));
                all.extend_from_slice(pages::$m::SCENES);
            )*
            all
        }

        fn go(page: &'static str) -> impl Fn(&mut State) + 'static {
            move |s: &mut State| s.page = page
        }
    };
}

gallery!(
    button,
    badge,
    dropdown_menu,
    select,
    label,
    input,
    input_group,
    textarea,
    combobox,
    checkbox,
    switch,
    radio_group,
    marketing_button,
    shimmer,
    agent_spinner,
    edge_light,
    toast,
    alert,
    calendar,
    step_slider,
    fun_slider,
    stepper,
    icon_tabs,
    segmented_control,
    emoji_picker,
    package_command,
    code_block,
    tooltip,
    kbd,
    dialog,
    command,
    duotone_tooltip,
    chat_minimap,
    composer,
    feedback,
    card,
    metric_panel,
    table,
    sidebar,
);

fn title(page: &str) -> String {
    let mut out = String::new();
    for (i, word) in page.split('_').enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

fn init() -> State {
    State { page: "button", neutral: rune::extra_args().iter().any(|a| a == "--neutral"), ..State::default() }
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = s.dark_override.unwrap_or_else(|| cx.system_dark());
    let t = if s.neutral { Theme::neutral(dark) } else { Theme::notra(dark) };
    let mut layer = Vec::new();

    let query = s.filter.text.trim().to_lowercase();
    let mut nav = col().key("nav").w(188.0).gap(1.0).px(10.0).py(6.0);
    for &p in PAGES {
        let label = title(p);
        if !query.is_empty() && !p.contains(&query) && !label.to_lowercase().contains(&query) {
            continue;
        }
        let on = s.page == p;
        nav = nav.child(
            row()
                .key(format!("nav-{p}"))
                .role("button")
                .label(label.clone())
                .focusable(true)
                .w_full()
                .h(28.0)
                .px(10.0)
                .center_y()
                .radius(7.0)
                .fill(if on { t.c.sidebar_accent } else { rune::Color::TRANSPARENT })
                .hover_fill(t.c.sidebar_accent)
                .on_press(go(p))
                .child(
                    text(label)
                        .font(if on { medium(t.ty.compact) } else { t.ty.compact })
                        .color(if on { t.c.sidebar_foreground } else { t.c.muted_foreground })
                        .a11y_hidden(),
                ),
        );
    }
    let search = col().w(188.0).px(10.0).pt(8.0).pb(4.0).child(
        InputGroup::new(&s.filter)
            .size(InputSize::Sm)
            .placeholder("Filter…")
            .label("Filter components")
            .leading_icon(&icons::SEARCH)
            .on_edit(|s: &mut State| &mut s.filter)
            .build(&t)
            .key("gallery-filter"),
    );
    let controls = row()
        .key("gallery-controls")
        .w(188.0)
        .gap(6.0)
        .padding(10.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], t.c.sidebar_border)
        .child(
            Button::new(if dark { "Dark" } else { "Light" })
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Xs)
                .full_width()
                .on_press(move |s: &mut State| s.dark_override = Some(!dark))
                .build(&t)
                .key("toggle-appearance")
                .grow(1.0),
        )
        .child(
            Button::new(if s.neutral { "Neutral" } else { "Notra" })
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Xs)
                .full_width()
                .on_press(|s: &mut State| s.neutral = !s.neutral)
                .build(&t)
                .key("toggle-palette")
                .grow(1.0),
        );
    // On macOS the traffic lights sit over the content: leave them a band at the top of the
    // window, which also drags it. Zero in full screen, on other platforms and in headless renders.
    let lights = cx.titlebar_inset() > 0.0;
    let band = |key: &'static str, h: f32| rune::el().key(key).w_full().h(if lights { h } else { 0.0 }).window_drag();
    let sidebar = col()
        .key("gallery-sidebar")
        .h_full()
        .fill(t.c.sidebar)
        .border_sides([0.0, 1.0, 0.0, 0.0], t.c.sidebar_border)
        .child(band("titlebar-space", 40.0))
        .child(search)
        .child(nav.scroll(ScrollSpec { stick_bottom: false }).grow(1.0).shrink().min_h(0.0))
        .child(controls);

    let content = col()
        .key("gallery-content")
        .grow(1.0)
        .h_full()
        .min_w(0.0)
        .child(band("titlebar-drag", 20.0))
        .child(page_view(s, &t, &mut layer).scroll(ScrollSpec { stick_bottom: false }).grow(1.0).min_h(0.0));

    notra_ui::root(row().key("gallery").w_full().h_full().fill(t.c.background).child(sidebar).child(content), layer)
}

fn main() {
    rune::prewarm_gpu();
    let scenes: &'static [Scene] = Box::leak(scenes().into_boxed_slice());
    rune::App::new(AppSpec::<State> {
        min_size: Some((720.0, 480.0)),
        scenes,
        // "Copied" marks clear themselves, toasts close on their timers and the composer demo replies.
        poll: Some(|s: &mut State, clock: f64, tx: &mut rune::Tx| {
            pages::code_block::poll(s, clock)
                | pages::package_command::poll(s, clock)
                | pages::toast::poll(s, clock, tx)
                | pages::composer::poll(s, clock, tx)
        }),
        // ⌘K opens the command palette on its page.
        on_key: Some(pages::command::on_key),
        ..AppSpec::new("Notra UI", (960.0, 760.0), init, view)
    })
    .run();
}
