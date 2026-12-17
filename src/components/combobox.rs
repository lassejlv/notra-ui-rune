//! Combobox: a field on the recessed Input surface that filters a popup list as you type, for
//! one value or, with a row of removable chips in the field, for several.

use std::rc::Rc;

use rune::{
    AutoComplete, El, HasPopup, Key, KeyEvent, StateAccess, TextEdit, Tx, TxHandler, col, el, icon, row, spacer, text,
};
use rune_headless::{
    self as headless, ComboboxFilter, ComboboxKeyOutcome, ComboboxOption, Placement, combobox_option_key,
    handle_combobox_search_key, on_combobox_option_hover, on_combobox_search_change, toggle_combobox,
};

use super::dropdown_menu::{
    POPUP_GAP, popup_anchor, popup_check, popup_highlight_fill, popup_row, popup_row_text, popup_surface,
};
use super::input::{FieldLook, InputSize, field_editor, field_surface};
use crate::icons;
use crate::theme::{Theme, medium};

/// One option in a combobox's list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComboboxItem {
    id: String,
    label: String,
    disabled: bool,
}

impl ComboboxItem {
    /// An option with a stable `id`, reported to the handlers, and the `label` that is shown
    /// and searched.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> ComboboxItem {
        ComboboxItem { id: id.into(), label: label.into(), disabled: false }
    }

    /// Dims the option; it can't be highlighted or chosen.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A combobox's open list, query and highlight. The app keeps one per combobox
/// (`ComboboxState::default()`) and passes it back each frame.
#[derive(Clone, Debug, Default)]
pub struct ComboboxState {
    inner: headless::ComboboxState,
    /// The list was just opened and nothing has been typed: it shows every option, with the
    /// current value's label selected in the field, ready to be typed over.
    pristine: bool,
}

impl ComboboxState {
    /// Whether the list is open.
    pub fn is_open(&self) -> bool {
        self.inner.is_open()
    }

    /// What has been typed since the list opened.
    pub fn query(&self) -> &str {
        if self.pristine { "" } else { &self.inner.search().text }
    }

    /// Closes the list.
    pub fn close(&mut self) {
        self.inner.close();
    }

    /// Opens the list from code, showing every option. `current` is the chosen option's label,
    /// if there is one: it goes in the field, selected, as it does when the field is pressed.
    pub fn open(&mut self, current: Option<&str>) {
        if !self.inner.is_open() {
            self.inner.step(headless::ComboboxEvent::Toggle { current: None });
        }
        self.pristine = true;
        prefill(self.inner.search_mut(), current);
    }
}

/// Puts `label` in the search field with all of it selected, so the first key replaces it.
fn prefill(edit: &mut TextEdit, label: Option<&str>) {
    if let Some(label) = label {
        *edit = TextEdit::new(label);
        edit.anchor = 0;
        edit.focus = label.len();
    }
    edit.focused = true;
}

type StateLens = Rc<dyn for<'a> Fn(StateAccess<'a>) -> &'a mut ComboboxState>;
type IdHandler = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;

fn pin_lens<F: for<'a> Fn(StateAccess<'a>) -> &'a mut ComboboxState + 'static>(f: F) -> F {
    f
}

fn pin_edit<F: for<'a> Fn(StateAccess<'a>) -> &'a mut TextEdit + 'static>(f: F) -> F {
    f
}

/// A searchable dropdown picker supporting single or multiple selection.
///
/// ```
/// use notra_ui::{Combobox, ComboboxItem, ComboboxState, Theme};
///
/// struct App { combo: ComboboxState }
/// let t = Theme::notra(false);
/// let state = ComboboxState::default();
/// let mut layer = Vec::new();
/// let items = [ComboboxItem::new("rust", "Rust"), ComboboxItem::new("ts", "TypeScript")];
/// let _el = Combobox::new("lang", &state, items, |s: &mut App| &mut s.combo).build(&t, &mut layer);
/// ```
#[must_use]
pub struct Combobox {
    key: String,
    state: ComboboxState,
    options: Rc<[ComboboxOption]>,
    access: StateLens,
    value: Option<String>,
    values: Option<Vec<String>>,
    placeholder: String,
    label: Option<String>,
    empty: String,
    size: InputSize,
    invalid: bool,
    disabled: bool,
    show_clear: bool,
    width: f32,
    choose: Option<IdHandler>,
    remove: Option<IdHandler>,
    clear: Option<TxHandler>,
}

impl Combobox {
    /// A combobox keyed `key` over `items`. `state` is the app's [`ComboboxState`] and `access`
    /// says where it lives, so typing, arrows and Escape can change it.
    pub fn new<S: 'static>(
        key: impl Into<String>,
        state: &ComboboxState,
        items: impl IntoIterator<Item = ComboboxItem>,
        access: impl for<'a> Fn(&'a mut S) -> &'a mut ComboboxState + 'static,
    ) -> Combobox {
        let options: Vec<ComboboxOption> =
            items.into_iter().map(|i| ComboboxOption::new(i.id, i.label).disabled(i.disabled)).collect();
        Combobox {
            key: key.into(),
            state: state.clone(),
            options: options.into(),
            access: Rc::new(pin_lens(move |s| access(s.downcast::<S>()))),
            value: None,
            values: None,
            placeholder: String::new(),
            label: None,
            empty: "No results".into(),
            size: InputSize::Default,
            invalid: false,
            disabled: false,
            show_clear: false,
            width: 240.0,
            choose: None,
            remove: None,
            clear: None,
        }
    }

    /// The id of the chosen option, for a combobox that holds one value.
    pub fn value(mut self, id: Option<&str>) -> Self {
        self.value = id.map(str::to_owned);
        self
    }

    /// The ids of the chosen options. Calling this makes the combobox hold several values: they
    /// show as chips in the field, choosing an option toggles it and the list stays open.
    pub fn values<I: Into<String>>(mut self, ids: impl IntoIterator<Item = I>) -> Self {
        self.values = Some(ids.into_iter().map(Into::into).collect());
        self
    }

    /// Shown while nothing is chosen.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// The field's accessible name, for a combobox without a visible `Label`.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The line the list shows when nothing matches: "No results" by default.
    pub fn empty(mut self, empty: impl Into<String>) -> Self {
        self.empty = empty.into();
        self
    }

    /// The field's height. It matches Input and Button sizes of the same name.
    pub fn size(mut self, size: InputSize) -> Self {
        self.size = size;
        self
    }

    /// The destructive border and ring of a value that failed validation.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Dims the field to 50% and ignores input.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows a button that clears the value in place of the chevron while there is a value.
    /// It calls [`Combobox::on_clear`].
    pub fn show_clear(mut self, show: bool) -> Self {
        self.show_clear = show;
        self
    }

    /// The width of the field and of its list, in points: 240 by default.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Called with an option's id when it is chosen by a press or Return. Holding one value,
    /// store the id; holding several, add it or take it out if it is already there.
    pub fn on_choose<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.choose = Some(Rc::new(move |s, id, _| f(s.downcast::<S>(), id)));
        self
    }

    /// [`Combobox::on_choose`] with the change's `Tx`.
    pub fn on_choose_tx<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.choose = Some(Rc::new(move |s, id, tx| f(s.downcast::<S>(), id, tx)));
        self
    }

    /// Called with a chip's id when its remove button is pressed, or when Backspace is pressed
    /// in an empty field (for the last chip).
    pub fn on_remove<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.remove = Some(Rc::new(move |s, id, _| f(s.downcast::<S>(), id)));
        self
    }

    /// Called by the clear button.
    pub fn on_clear<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.clear = Some(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)));
        self
    }

    fn label_of(&self, id: &str) -> Option<&str> {
        self.options.iter().find(|o| o.id == id).map(|o| o.label.as_str())
    }

    /// Returns the field and, while open, pushes its list into `layer`.
    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.c;
        let key = self.key.clone();
        let trigger_key = headless::trigger_key(&key);
        let list_key = format!("{key}-list");
        let multiple = self.values.is_some();
        let open = self.state.is_open() && !self.disabled;
        let font = self.size.font(t);
        let pad = self.size.pad();
        let current_label = self.value.as_deref().and_then(|v| self.label_of(v)).map(str::to_owned);
        let has_value =
            if multiple { self.values.as_ref().is_some_and(|v| !v.is_empty()) } else { current_label.is_some() };

        // What the list shows: everything until something is typed, then the matches.
        let filter = if self.state.pristine { ComboboxFilter::External } else { ComboboxFilter::BuiltIn };
        let choices: Rc<[usize]> = filter.apply(&self.options, &self.state.inner.search().text).into();
        let active = if open { self.state.inner.active_index(&self.options, &choices) } else { None };

        // Opening clears the query, then puts the current label in the field, selected, so the
        // first key typed replaces it.
        let toggle = {
            let (access, key) = (Rc::clone(&self.access), key.clone());
            let (current, label) = (self.value.clone(), if multiple { None } else { current_label.clone() });
            TxHandler::from_erased(move |s, tx| {
                let st = access(s);
                toggle_combobox(&mut st.inner, current.as_deref(), &key, tx);
                st.pristine = true;
                if st.inner.is_open() {
                    prefill(st.inner.search_mut(), label.as_deref());
                }
            })
        };
        let close = {
            let access = Rc::clone(&self.access);
            TxHandler::from_erased(move |s, _| access(s).inner.close())
        };

        // The trailing control: a clear button while there is a value to clear, else a chevron.
        let trailing = if self.show_clear && has_value && !self.disabled {
            let mut b = el()
                .key("clear")
                .size(24.0, 24.0)
                .center()
                .radius(6.0)
                .hover_fill(c.muted)
                .child(icon(&icons::X, 14.0).color(c.muted_foreground).a11y_hidden());
            b = t.focus_ring(b);
            let mut b = headless::Button::new(b).label("Clear");
            if let Some(clear) = self.clear.clone() {
                b = b.on_press(clear);
            }
            b.build()
        } else {
            el().key("chevron")
                .size(24.0, 24.0)
                .center()
                .child(icon(&icons::CHEVRON_DOWN, 16.0).color(c.muted_foreground).a11y_hidden())
                .a11y_hidden()
        };

        // The text slot: the search input while open, else the value or the placeholder.
        let slot = if open {
            let (edit_access, change_access, key_access) =
                (Rc::clone(&self.access), Rc::clone(&self.access), Rc::clone(&self.access));
            let (change_options, key_options) = (Rc::clone(&self.options), Rc::clone(&self.options));
            let (change_key, key_name) = (key.clone(), key.clone());
            let (choose, remove) = (self.choose.clone(), self.remove.clone());
            let last = self.values.as_ref().and_then(|v| v.last().cloned());
            let mut field = headless::TextField::input(self.state.inner.search(), font)
                .key("search")
                .auto_complete(AutoComplete::List)
                .invalid(self.invalid)
                .on_edit_lens(rune::EditLens::from_erased(pin_edit(move |s| edit_access(s).inner.search_mut())))
                .on_change_handler(TxHandler::from_erased(move |s, tx| {
                    let st = change_access(s);
                    st.pristine = false;
                    on_combobox_search_change(
                        &mut st.inner,
                        &change_options,
                        &ComboboxFilter::BuiltIn,
                        &change_key,
                        tx,
                    );
                }))
                .on_key_handler(rune::KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                    let outcome = {
                        let st = key_access(s.reborrow());
                        if multiple && ev.key == Key::Backspace && st.inner.search().text.is_empty() {
                            None
                        } else {
                            let filter = if st.pristine { ComboboxFilter::External } else { ComboboxFilter::BuiltIn };
                            let outcome =
                                handle_combobox_search_key(&mut st.inner, &key_options, &filter, &key_name, 8, ev, tx);
                            if multiple && matches!(outcome, ComboboxKeyOutcome::Choose(_)) {
                                // Return closed the list; several values keep it open for the next one.
                                toggle_combobox(&mut st.inner, None, &key_name, tx);
                                st.pristine = true;
                            }
                            Some(outcome)
                        }
                    };
                    match outcome {
                        None => {
                            if let (Some(remove), Some(last)) = (&remove, &last) {
                                remove(s, last, tx);
                            }
                            true
                        }
                        Some(ComboboxKeyOutcome::Ignored) => false,
                        Some(ComboboxKeyOutcome::Handled) => true,
                        Some(ComboboxKeyOutcome::Choose(id)) => {
                            if let Some(choose) = &choose {
                                choose(s, &id, tx);
                            }
                            true
                        }
                    }
                }));
            if let Some(label) = &self.label {
                field = field.label(label.clone());
            }
            if let Some(i) = active {
                field = field.active_descendant(Some(combobox_option_key(&key, &self.options[i].id)));
            }
            let hint = if multiple && has_value { String::new() } else { self.placeholder.clone() };
            field_editor(t, field, hint).controls(list_key.clone()).grow(1.0).shrink().min_w(48.0)
        } else {
            match (&current_label, multiple && has_value) {
                (Some(label), false) => {
                    text(label.clone()).key("value").font(font).color(c.foreground).truncate().grow(1.0).a11y_hidden()
                }
                (_, true) => spacer().a11y_hidden(),
                _ => text(self.placeholder.clone())
                    .key("value")
                    .font(font)
                    .color(c.muted_foreground)
                    .truncate()
                    .grow(1.0)
                    .a11y_hidden(),
            }
        };

        let look = FieldLook { focused: open, invalid: self.invalid, disabled: self.disabled };
        let mut shell = if multiple {
            // Chips wrap inside the field; with chips the field's own padding tightens to 4.
            let mut chips = row().key("chips").grow(1.0).shrink().min_w(0.0).flex_wrap().gaps(4.0, 4.0).center_y();
            for id in self.values.iter().flatten() {
                let name = self.label_of(id).unwrap_or(id).to_owned();
                let mut x = el()
                    .key("remove")
                    .size(22.0, 21.0)
                    .center()
                    .radius(4.0)
                    .hover_fill(t.ink(0.08))
                    .child(icon(&icons::X, 12.0).color(c.muted_foreground).a11y_hidden());
                x = t.focus_ring(x);
                let mut x = headless::Button::new(x).label(format!("Remove {name}")).disabled(self.disabled);
                if let Some(remove) = &self.remove {
                    let (remove, id) = (Rc::clone(remove), id.clone());
                    x = x.on_press(TxHandler::from_erased(move |s, tx| remove(s, &id, tx)));
                }
                chips = chips.child(
                    row()
                        .key(format!("chip-{id}"))
                        .h(21.0)
                        .pl(6.0)
                        .center_y()
                        .radius(4.0)
                        .fill(c.muted)
                        .child(text(name).font(medium(t.ty.xs)).color(c.foreground))
                        .child(x.build()),
                );
            }
            row()
                .min_h(self.size.height())
                .pl(if has_value { 5.0 } else { pad })
                .pr(4.0)
                .py(5.0)
                .gap(4.0)
                .center_y()
                .child(chips.child(slot))
                .child(trailing)
        } else {
            row().h(self.size.height()).pl(pad).pr(4.0).gap(4.0).center_y().child(slot).child(trailing)
        };
        shell = field_surface(t, shell.key("field").w(self.width), look);

        let trigger = if open {
            // Pressing the open field closes the list, as its outside-press scrim would.
            shell.role("group")
        } else {
            let shell = shell.focus_ring(3.0, 0.0, c.ring.alpha(0.25)).focus_border(c.ring);
            let mut b =
                headless::Button::new(shell).has_popup(HasPopup::Listbox).expanded(false).disabled(self.disabled);
            if let Some(label) = &self.label {
                let named = match &current_label {
                    Some(value) => format!("{label}, {value}"),
                    None => label.clone(),
                };
                b = b.label(named);
            }
            b.on_press(toggle).build().role("combobox")
        };
        let trigger = el().key(trigger_key.clone()).child(trigger);

        if open {
            let mut list = col().key(list_key).role("listbox").w_full().items_stretch().padding(4.0);
            if let Some(label) = &self.label {
                list = list.label(label.clone());
            }
            if choices.is_empty() {
                list = list.child(
                    row()
                        .key("empty")
                        .w_full()
                        .py(8.0)
                        .center()
                        .child(text(self.empty.clone()).font(t.ty.sm).color(c.muted_foreground)),
                );
            }
            let count = choices.len();
            for (visible, &index) in choices.iter().enumerate() {
                let o = &self.options[index];
                let is_active = active == Some(index);
                let selected = match &self.values {
                    Some(v) => v.contains(&o.id),
                    None => self.value.as_deref() == Some(o.id.as_str()),
                };
                let mut visual = popup_row(t, false)
                    .h(32.0)
                    .child(popup_row_text(t, o.label.clone(), false))
                    .child(spacer().a11y_hidden())
                    .child(popup_check(t, selected));
                if is_active {
                    visual = visual.fill(popup_highlight_fill(t, false));
                }
                if o.disabled {
                    visual = visual.opacity(0.5);
                }
                let mut item = headless::ListboxItem::new(&o.id, &o.label)
                    .disabled(o.disabled)
                    .visual(visual)
                    .build_virtual_option(visible, count, is_active)
                    .key(combobox_option_key(&key, &o.id))
                    .a11y_selected(selected)
                    .preserve_focus_on_press(true);
                if !o.disabled {
                    let (hover_access, hover_options, hover_choices) =
                        (Rc::clone(&self.access), Rc::clone(&self.options), Rc::clone(&choices));
                    let (press_access, choose, id, press_key) =
                        (Rc::clone(&self.access), self.choose.clone(), o.id.clone(), key.clone());
                    item = item
                        .on_hover_handler(TxHandler::from_erased(move |s, _| {
                            on_combobox_option_hover(
                                &mut hover_access(s).inner,
                                &hover_options,
                                &hover_choices,
                                visible,
                            );
                        }))
                        .on_press(TxHandler::from_erased(move |mut s, tx| {
                            {
                                let st = press_access(s.reborrow());
                                if multiple {
                                    // Stay open on a fresh query, ready for the next value.
                                    st.inner.close();
                                    toggle_combobox(&mut st.inner, None, &press_key, tx);
                                    st.pristine = true;
                                } else {
                                    st.inner.close();
                                }
                            }
                            if let Some(choose) = &choose {
                                choose(s, &id, tx);
                            }
                        }));
                }
                list = list.child(item);
            }
            let viewport = col()
                .w_full()
                .max_h(296.0)
                .shrink()
                .min_h(0.0)
                .scroll(rune::ScrollSpec { stick_bottom: false })
                .child(list);
            let surface = popup_surface(t, col().key(headless::content_key(&key)).w(self.width))
                .child(headless::dialog_focus_shield())
                .child(viewport);
            let surface = headless::Dismiss::non_modal_handler(headless::scrim_key(&key), close).mount_anchored(
                surface,
                &trigger_key,
                layer,
            );
            layer.push(popup_anchor(surface, &trigger_key, Placement::BottomStart, POPUP_GAP));
        }
        trigger
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};

    use crate::{Combobox, ComboboxItem, ComboboxState, Theme};

    #[derive(Default)]
    struct App {
        language: ComboboxState,
        value: Option<String>,
        many: ComboboxState,
        values: Vec<String>,
    }

    fn items() -> Vec<ComboboxItem> {
        ["English", "French", "German", "Italian"].into_iter().map(|l| ComboboxItem::new(l.to_lowercase(), l)).collect()
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        let mut layer = Vec::new();
        let one = Combobox::new("language", &s.language, items(), |s: &mut App| &mut s.language)
            .label("Language")
            .value(s.value.as_deref())
            .on_choose(|s: &mut App, id| s.value = Some(id.to_owned()))
            .build(&t, &mut layer);
        let many = Combobox::new("many", &s.many, items(), |s: &mut App| &mut s.many)
            .label("Prompt languages")
            .values(s.values.iter().cloned())
            .on_choose(|s: &mut App, id| match s.values.iter().position(|v| v == id) {
                Some(i) => drop(s.values.remove(i)),
                None => s.values.push(id.to_owned()),
            })
            .on_remove(|s: &mut App, id| s.values.retain(|v| v != id))
            .build(&t, &mut layer);
        crate::root(col().padding(20.0).gap(240.0).child(one).child(many), layer)
    }

    fn settle(rt: &mut Runtime<App>) {
        for _ in 0..30 {
            rt.frame(1.0 / 60.0);
        }
    }

    fn tap(rt: &mut Runtime<App>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element keyed {key:?}"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(rt);
    }

    fn press(rt: &mut Runtime<App>, key: Key) {
        rt.key(KeyEvent { key, mods: Mods::default() });
        settle(rt);
    }

    fn runtime(app: App) -> Runtime<App> {
        let mut rt = Runtime::new(app, view, (480.0, 640.0), Env::new(false, 2.0));
        rt.frame(0.0);
        rt
    }

    #[test]
    fn typing_filters_the_list_and_return_chooses_the_highlighted_option() {
        let mut rt = runtime(App::default());
        tap(&mut rt, "language-trigger");
        assert!(rt.state.language.is_open());
        assert!(rt.find("language-option-italian").is_some(), "an untouched list shows every option");

        rt.paste("ger");
        settle(&mut rt);
        assert_eq!(rt.state.language.query(), "ger");
        assert!(rt.find("language-option-german").is_some());
        assert!(rt.find("language-option-french").is_none(), "options that don't match leave the list");

        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.value.as_deref(), Some("german"));
        assert!(!rt.state.language.is_open(), "choosing closes the list");
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Language, German"), "the field reads its name and value: {tree}");
    }

    #[test]
    fn arrows_move_the_highlight_and_escape_closes_without_choosing() {
        let mut rt = runtime(App { value: Some("english".into()), ..App::default() });
        tap(&mut rt, "language-trigger");
        press(&mut rt, Key::Down);
        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.value.as_deref(), Some("french"), "Down moves on from the current value");

        tap(&mut rt, "language-trigger");
        press(&mut rt, Key::Escape);
        assert!(!rt.state.language.is_open());
        assert_eq!(rt.state.value.as_deref(), Some("french"));
    }

    #[test]
    fn several_values_toggle_stay_open_and_come_out_by_chip_or_backspace() {
        let mut rt = runtime(App::default());
        tap(&mut rt, "many-trigger");
        tap(&mut rt, "many-option-english");
        tap(&mut rt, "many-option-german");
        assert_eq!(rt.state.values, ["english", "german"]);
        assert!(rt.state.many.is_open(), "the list stays open for the next value");

        press(&mut rt, Key::Backspace);
        assert_eq!(rt.state.values, ["english"], "Backspace in an empty field removes the last chip");

        press(&mut rt, Key::Escape);
        tap(&mut rt, "chip-english/remove");
        assert!(rt.state.values.is_empty());
    }
}
