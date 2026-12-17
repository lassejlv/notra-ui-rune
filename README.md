# notra-ui-rune

The components of [Notra UI](https://ui.usenotra.com) drawn natively with
[Rune](https://github.com/anomalyco/rune).

Notra UI on the web is Base UI plus Notra's styles. This crate has the same split: behaviour
(roles, keyboard, focus, dismissal) comes from Rune's unstyled `rune-headless` primitives, and
the crate adds Notra's anatomy: the Depth surfaces, squircle corners, sizes, spacing and motion.

## Use it

Rune is pre-release and not on crates.io. This crate pins one commit of Rune's `dev` branch
(`7415d79`, 2026-12-11). An app that uses it pins the same commit and repeats Rune's patch table,
because a dependency's `[patch]` doesn't reach the app:

```toml
[dependencies]
rune = { git = "https://github.com/anomalyco/rune", rev = "7415d79504eea87add368bc7c82bbaacaf7ea543" }
notra-ui-rune = { git = "https://github.com/lassejlv/notra-ui-rune" }

[patch.crates-io]
wgpu-hal = { git = "https://github.com/anomalyco/rune", rev = "7415d79504eea87add368bc7c82bbaacaf7ea543" }
naga = { git = "https://github.com/anomalyco/rune", rev = "7415d79504eea87add368bc7c82bbaacaf7ea543" }
winit = { git = "https://github.com/anomalyco/rune", rev = "7415d79504eea87add368bc7c82bbaacaf7ea543" }
sctk-adwaita = { git = "https://github.com/anomalyco/rune", rev = "7415d79504eea87add368bc7c82bbaacaf7ea543" }
parley_engine = { git = "https://github.com/anomalyco/rune", rev = "7415d79504eea87add368bc7c82bbaacaf7ea543" }
```

The library is imported as `notra_ui`. Every component is a builder that ends in `.build(&theme)`
and returns a `rune::El`. Components hold no state: the app passes values and handlers.

```rust
use notra_ui::{Button, Field, Input, Theme};
use rune::{Cx, El, TextEdit, col};

struct App { name: TextEdit, saved: bool }

fn view(s: &App, cx: &mut Cx<App>) -> El {
    let t = Theme::notra(cx.system_dark());
    let layer = Vec::new();                      // menus, dialogs and toasts push into this
    let body = col().w_full().h_full().padding(24.0).gap(16.0).fill(t.c.background)
        .child(
            Field::new("Workspace name",
                Input::new(&s.name).label("Workspace name").on_edit(|s: &mut App| &mut s.name).build(&t))
            .description("Shown in the sidebar and on invoices.")
            .build(&t),
        )
        .child(Button::new("Save").on_press(|s: &mut App| s.saved = true).build(&t));
    notra_ui::root(body, layer)                  // the view's outermost element
}
```

Components that open above the page take the layer: `.build(&t, &mut layer)`.

## Components

All 39 core components of Notra UI:

| Group | Components |
| --- | --- |
| Actions | Button, Marketing Button, Dropdown Menu, Select |
| Fields | Label and Field, Input, Input Group, Textarea, Combobox, Kbd |
| Choices | Checkbox, Switch, Radio Group, Segmented Control, Icon Tabs |
| Pickers | Calendar, Step Slider, Fun Slider, Stepper, Emoji Picker |
| Feedback | Badge, Alert, Toast (Sonner), Shimmer, Agent Spinner, Edge Light |
| Overlays | Dialog, Command, Tooltip, Duotone Tooltip |
| Content | Card, Metric Panel, Table, Code Block, Package Command |
| App | Sidebar, Composer, Feedback, Chat Minimap |

The AI search, AI chat, coding agent, workflow and outreach recreations in Notra's registry are
not part of this crate.

## Themes

- `Theme::notra(dark)` is Notra UI as it ships: the violet primary, cool dark neutrals and the
  Depth finish.
- `Theme::neutral(dark)` keeps the anatomy on untinted neutrals with flat fills: a near-black
  primary on light and a stone primary on dark.
- An app with its own palette fills `Theme::c` (`Palette`) with its colours, or starts from one
  of the two and changes fields: `Theme::neutral(dark).with_primary(brand, on_brand)`.

Components read only the theme, so the palette is the app's and the anatomy is Notra's.

## Examples

`examples/gallery` shows every component on a page of its own, and `examples/workbench` is a small
multi-page desktop app (sidebar, metrics, issues, settings, command palette, dialogs and toasts).

```sh
cargo run --example gallery                                            # the component gallery
cargo run --example workbench                                          # the multi-page example app
cargo run --example gallery -- --list-scenes
cargo run --example gallery -- --snap out/button.png --scene button --theme dark --scale 2
cargo run --example gallery -- --snap out/button.png --scene button --neutral
```

## Checks

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Credits

- The designs are [Notra UI](https://ui.usenotra.com) by Notra, ported from its public shadcn
  registry. This is an unofficial port and is not affiliated with Notra. Notra UI states no
  licence, so this repository has none either; ask Notra before reusing the designs commercially.
- [Rune](https://github.com/anomalyco/rune) by Anomaly, MIT.
- Icons follow [Lucide](https://lucide.dev), ISC.
- Emoji data from [emojibase](https://emojibase.dev), MIT.
