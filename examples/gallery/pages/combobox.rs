//! Gallery page: Combobox.

use notra_ui::{Combobox, ComboboxItem, ComboboxState, Field, InputSize, Theme};
use rune::{El, col};

use crate::frame::{page, section, specimen};
use crate::{Scene, State};

pub struct Demo {
    pub language: ComboboxState,
    pub value: Option<String>,
    pub prompts: ComboboxState,
    pub values: Vec<String>,
    pub small: ComboboxState,
    pub small_value: Option<String>,
    pub invalid: ComboboxState,
}

impl Default for Demo {
    fn default() -> Self {
        Demo {
            language: ComboboxState::default(),
            value: Some("en".into()),
            prompts: ComboboxState::default(),
            values: vec!["en".into(), "de".into()],
            small: ComboboxState::default(),
            small_value: None,
            invalid: ComboboxState::default(),
        }
    }
}

pub const SCENES: &[Scene] = &[
    ("combobox_open", |s| {
        s.page = "combobox";
        s.combobox.language.open(Some("English"));
    }),
    ("combobox_chips_open", |s| {
        s.page = "combobox";
        s.combobox.prompts.open(None);
    }),
];

const LANGUAGES: &[(&str, &str)] = &[
    ("en", "English"),
    ("fr", "French"),
    ("de", "German"),
    ("it", "Italian"),
    ("ja", "Japanese"),
    ("pt", "Portuguese"),
    ("es", "Spanish"),
];

fn languages() -> Vec<ComboboxItem> {
    LANGUAGES.iter().map(|(id, label)| ComboboxItem::new(*id, *label)).collect()
}

fn toggle(values: &mut Vec<String>, id: &str) {
    match values.iter().position(|v| v == id) {
        Some(i) => drop(values.remove(i)),
        None => values.push(id.to_owned()),
    }
}

pub fn view(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let d = &s.combobox;
    let language = Field::new(
        "Language",
        Combobox::new("language", &d.language, languages(), |s: &mut State| &mut s.combobox.language)
            .label("Language")
            .placeholder("Pick a language")
            .value(d.value.as_deref())
            .width(400.0)
            .on_choose(|s: &mut State, id| s.combobox.value = Some(id.to_owned()))
            .build(t, layer),
    )
    .build(t);
    let prompts = Field::new(
        "Prompt languages",
        Combobox::new("prompts", &d.prompts, languages(), |s: &mut State| &mut s.combobox.prompts)
            .label("Prompt languages")
            .placeholder("Add a language")
            .values(d.values.iter().cloned())
            .width(400.0)
            .on_choose(|s: &mut State, id| toggle(&mut s.combobox.values, id))
            .on_remove(|s: &mut State, id| s.combobox.values.retain(|v| v != id))
            .build(t, layer),
    )
    .build(t);
    let overview = col().w(400.0).gap(20.0).child(language).child(prompts);

    let small = Combobox::new("small", &d.small, languages(), |s: &mut State| &mut s.combobox.small)
        .label("Language")
        .placeholder("Language")
        .size(InputSize::Sm)
        .show_clear(true)
        .value(d.small_value.as_deref())
        .width(200.0)
        .on_choose(|s: &mut State, id| s.combobox.small_value = Some(id.to_owned()))
        .on_clear(|s: &mut State| s.combobox.small_value = None)
        .build(t, layer);
    let invalid = Combobox::new("invalid", &d.invalid, languages(), |s: &mut State| &mut s.combobox.invalid)
        .label("Language")
        .placeholder("Required")
        .invalid(true)
        .width(200.0)
        .build(t, layer);
    let disabled = Combobox::new("disabled", &ComboboxState::default(), languages(), |s: &mut State| {
        &mut s.combobox.invalid
    })
    .label("Language")
    .value(Some("fr"))
    .disabled(true)
    .width(200.0)
    .build(t, layer);
    let states = rune::row().gap(12.0).center().flex_wrap().child(small).child(invalid).child(disabled);

    page(
        t,
        "Combobox",
        "A field on the recessed surface of Input that filters a list as you type, with an optional row of chips for several values.",
    )
    .child(section(t, "Overview").child(specimen(t, overview)))
    .child(section(t, "Small with clear, invalid and disabled").child(specimen(t, states)))
}
