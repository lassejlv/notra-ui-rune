//! Command: a command palette. A search field over grouped results with the item highlight of
//! the dropdown menus, inline on the popup surface or in a dialog that ⌘K opens.

use std::rc::Rc;

use rune::{
    Anim, AutoComplete, Chord, El, Icon, Key, KeyEvent, LoopSpec, ScrollSpec, StateAccess, TextEdit, Transition, Tx,
    TxHandler, col, el, icon, row, text,
};
use rune_headless as headless;

use super::dialog::{DIALOG_ENTER_MS, DIALOG_EXIT_MS, Dialog};
use super::dropdown_menu::{
    POPUP_ROW_RADIUS, popup_check, popup_highlight_fill, popup_label, popup_row_icon, popup_surface,
};
use super::input::field_editor;
use super::kbd::Kbd;
use crate::icons;
use crate::theme::{Finish, Theme, css, ease, inset, white};

/// One command.
#[derive(Clone, Debug)]
pub struct CommandItem {
    id: String,
    label: String,
    description: Option<String>,
    glyph: Option<&'static Icon>,
    shortcut: Option<String>,
    checked: Option<bool>,
    keywords: Vec<String>,
    disabled: bool,
}

impl CommandItem {
    /// A command with a stable `id`, reported to [`Command::on_run`], and the `label` that is
    /// shown and searched.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> CommandItem {
        CommandItem {
            id: id.into(),
            label: label.into(),
            description: None,
            glyph: None,
            shortcut: None,
            checked: None,
            keywords: Vec::new(),
            disabled: false,
        }
    }

    /// An icon on the left. It stays muted until the item is highlighted.
    pub fn icon(mut self, glyph: &'static Icon) -> Self {
        self.glyph = Some(glyph);
        self
    }

    /// A second line under the label, in muted text. Search doesn't read it.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// A keycap on the right, like "⌘N" or "Ctrl N". Bind the shortcut yourself.
    pub fn shortcut(mut self, keys: impl Into<String>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }

    /// Draws a check at the end of the row. `false` leaves the space empty so rows line up.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// More words search matches, like "dark mode" for a theme toggle.
    pub fn keywords<I: Into<String>>(mut self, words: impl IntoIterator<Item = I>) -> Self {
        self.keywords = words.into_iter().map(Into::into).collect();
        self
    }

    /// Dims the item; the highlight skips it and it can't be run.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn matches(&self, query: &str) -> bool {
        query.is_empty()
            || headless::score_combobox_match(query, &self.label).is_some()
            || self.keywords.iter().any(|k| headless::score_combobox_match(query, k).is_some())
    }
}

/// A run of commands under an optional heading.
#[derive(Clone, Debug, Default)]
pub struct CommandGroup {
    heading: Option<String>,
    separated: bool,
    items: Vec<CommandItem>,
}

impl CommandGroup {
    /// A group under a small uppercase heading.
    pub fn new(heading: impl Into<String>) -> CommandGroup {
        CommandGroup { heading: Some(heading.into()), separated: false, items: Vec::new() }
    }

    /// A group without a heading.
    pub fn plain() -> CommandGroup {
        CommandGroup::default()
    }

    /// Draws a hairline above the group when another group shows before it.
    pub fn separated(mut self) -> Self {
        self.separated = true;
        self
    }

    pub fn item(mut self, item: CommandItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = CommandItem>) -> Self {
        self.items.extend(items);
        self
    }
}

/// A palette's query and highlight. The app keeps one per palette (`CommandState::default()`).
#[derive(Clone, Debug, Default)]
pub struct CommandState {
    query: TextEdit,
    active: Option<String>,
}

impl CommandState {
    /// What is typed in the search field.
    pub fn query(&self) -> &str {
        &self.query.text
    }

    /// The id of the item the keys or the pointer highlighted, if one was.
    pub fn active(&self) -> Option<&str> {
        self.active.as_deref()
    }

    /// Empties the query, drops the highlight and focuses the search field. Call it when the
    /// palette's dialog opens.
    pub fn reset(&mut self) {
        self.query = TextEdit::new("");
        self.query.focused = true;
        self.active = None;
    }
}

/// How the results ease to a new height as the query changes: 150 ms on Notra's ease-out.
fn command_resize() -> Anim {
    css(150.0, ease::OUT)
}

type StateLens = Rc<dyn for<'a> Fn(StateAccess<'a>) -> &'a mut CommandState>;
type IdHandler = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;

fn pin_lens<F: for<'a> Fn(StateAccess<'a>) -> &'a mut CommandState + 'static>(f: F) -> F {
    f
}

fn pin_edit<F: for<'a> Fn(StateAccess<'a>) -> &'a mut TextEdit + 'static>(f: F) -> F {
    f
}

fn item_key(key: &str, id: &str) -> String {
    format!("{key}-item-{id}")
}

/// A filterable command list, used inline or inside [`CommandDialog`].
///
/// ```
/// use notra_ui::{Command, CommandGroup, CommandItem, CommandState, Theme};
///
/// struct App { cmd: CommandState }
/// let t = Theme::notra(false);
/// let state = CommandState::default();
/// let groups = [CommandGroup::new("Actions").item(CommandItem::new("new", "New issue"))];
/// let _el = Command::new("cmd", &state, groups, |s: &mut App| &mut s.cmd).build(&t);
/// ```
#[must_use]
pub struct Command {
    key: String,
    state: CommandState,
    groups: Vec<CommandGroup>,
    access: StateLens,
    placeholder: String,
    label: String,
    empty: String,
    loading: Option<String>,
    filter: bool,
    width: Option<f32>,
    max_height: f32,
    run: Option<IdHandler>,
}

impl Command {
    /// A palette keyed `key` over `groups`. `state` is the app's [`CommandState`] and `access`
    /// says where it lives, so typing and the arrow keys can change it.
    pub fn new<S: 'static>(
        key: impl Into<String>,
        state: &CommandState,
        groups: impl IntoIterator<Item = CommandGroup>,
        access: impl for<'a> Fn(&'a mut S) -> &'a mut CommandState + 'static,
    ) -> Command {
        Command {
            key: key.into(),
            state: state.clone(),
            groups: groups.into_iter().collect(),
            access: Rc::new(pin_lens(move |s| access(s.downcast::<S>()))),
            placeholder: "Type a command or search…".into(),
            label: "Command palette".into(),
            empty: "No results found.".into(),
            loading: None,
            filter: true,
            width: None,
            max_height: 320.0,
            run: None,
        }
    }

    /// Whether `ev` is the shortcut that opens a palette: ⌘K on a Mac, Ctrl K elsewhere. Call
    /// it from the window's `on_key` and flip your open flag.
    pub fn is_shortcut(ev: &KeyEvent, tx: &Tx) -> bool {
        Chord::parse("mod+k").is_ok_and(|chord| chord.matches_tx(ev, tx))
    }

    /// Shown in the empty search field.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// The palette's accessible name: "Command palette" by default.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// The line shown when nothing matches.
    pub fn empty(mut self, empty: impl Into<String>) -> Self {
        self.empty = empty.into();
        self
    }

    /// A spinner row above the results while more are on the way, like "Searching…".
    pub fn loading(mut self, loading: Option<&str>) -> Self {
        self.loading = loading.map(str::to_owned);
        self
    }

    /// Whether the palette narrows `groups` to what matches the query. On by default; turn it
    /// off when the app filters and passes only what should show.
    pub fn filter(mut self, filter: bool) -> Self {
        self.filter = filter;
        self
    }

    /// A fixed width in points. Without it the palette fills its parent.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// The most height the results take before they scroll: 320 points by default.
    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = max_height;
        self
    }

    /// Called with an item's id when it is pressed, or when Return is pressed while it is
    /// highlighted.
    pub fn on_run<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.run = Some(Rc::new(move |s, id, _| f(s.downcast::<S>(), id)));
        self
    }

    /// [`Command::on_run`] with the change's `Tx`.
    pub fn on_run_tx<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.run = Some(Rc::new(move |s, id, tx| f(s.downcast::<S>(), id, tx)));
        self
    }

    /// The palette on its own popup surface, for a page or a popover.
    pub fn build(self, t: &Theme) -> El {
        let focused = self.state.query.focused;
        let width = self.width;
        let body = self.body(t, 44.0);
        let mut surface = popup_surface(t, col().items_stretch());
        if focused {
            surface = surface.border(1.0, t.c.ring);
            surface = match t.finish {
                Finish::Depth => surface.outline(3.0, 3.0, t.c.ring.alpha(0.25)),
                Finish::Flat => surface,
            };
        }
        let surface = surface.frame_motion(command_resize()).child(body);
        match width {
            Some(w) => surface.w(w),
            None => surface.w_full(),
        }
    }

    /// The input row and the results, without a surface.
    fn body(self, t: &Theme, input_height: f32) -> El {
        let c = &t.c;
        let key = self.key.clone();
        let list_key = format!("{key}-list");
        let query = self.state.query.text.trim().to_owned();

        // What shows, group by group, and the enabled ids in order for the arrow keys.
        let visible: Vec<(usize, Vec<&CommandItem>)> = self
            .groups
            .iter()
            .enumerate()
            .map(|(g, group)| (g, group.items.iter().filter(|i| !self.filter || i.matches(&query)).collect::<Vec<_>>()))
            .filter(|(_, items)| !items.is_empty())
            .collect();
        let enabled: Rc<[String]> =
            visible.iter().flat_map(|(_, items)| items.iter().filter(|i| !i.disabled).map(|i| i.id.clone())).collect();
        let active: Option<String> = self
            .state
            .active
            .as_ref()
            .filter(|id| enabled.iter().any(|e| e == *id))
            .or_else(|| enabled.first())
            .cloned();
        let count: usize = visible.iter().map(|(_, items)| items.len()).sum();

        let (edit_access, change_access, key_access) =
            (Rc::clone(&self.access), Rc::clone(&self.access), Rc::clone(&self.access));
        let (key_enabled, key_active, key_run, key_name) =
            (Rc::clone(&enabled), active.clone(), self.run.clone(), key.clone());
        let mut field = headless::TextField::input(&self.state.query, t.ty.sm)
            .key(format!("{key}-search"))
            .label(self.label.clone())
            .auto_complete(AutoComplete::List)
            .on_edit_lens(rune::EditLens::from_erased(pin_edit(move |s| &mut edit_access(s).query)))
            .on_change_handler(TxHandler::from_erased(move |s, _| change_access(s).active = None))
            .on_key_handler(rune::KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                let at = key_active.as_ref().and_then(|a| key_enabled.iter().position(|e| e == a));
                let n = key_enabled.len();
                let to = match ev.key {
                    Key::Enter => {
                        if let (Some(run), Some(id)) = (&key_run, &key_active) {
                            run(s, id, tx);
                        }
                        return true;
                    }
                    _ if n == 0 => return false,
                    Key::Down => at.map_or(0, |i| (i + 1) % n),
                    Key::Up => at.map_or(n - 1, |i| (i + n - 1) % n),
                    Key::Home => 0,
                    Key::End => n - 1,
                    Key::PageDown => at.map_or(0, |i| (i + 8).min(n - 1)),
                    Key::PageUp => at.map_or(0, |i| i.saturating_sub(8)),
                    _ => return false,
                };
                let id = key_enabled[to].clone();
                tx.scroll_into_view(item_key(&key_name, &id));
                key_access(s.reborrow()).active = Some(id);
                true
            }));
        if let Some(a) = &active {
            field = field.active_descendant(Some(item_key(&key, a)));
        }
        let input = row()
            .key("input")
            .w_full()
            .h(input_height)
            .px(14.0)
            .gap(8.0)
            .center_y()
            .border_sides([0.0, 0.0, 1.0, 0.0], c.border)
            .child(icon(&icons::SEARCH, 16.0).color(c.muted_foreground).a11y_hidden())
            // Typing lands the text at once and lets the results below ease to their new height.
            .child(
                field_editor(t, field, self.placeholder.clone())
                    .controls(list_key.clone())
                    .animate_edit_layout()
                    .grow(1.0)
                    .shrink(),
            );
        let input = headless::TextField::textbox_container(input);

        let mut list = col().key(list_key).role("listbox").label(self.label).w_full().items_stretch().padding(4.0);
        if let Some(loading) = &self.loading {
            list = list.child(
                row()
                    .key("loading")
                    .w_full()
                    .min_h(32.0)
                    .px(10.0)
                    .gap(8.0)
                    .center_y()
                    .child(
                        icon(&icons::LOADER, 16.0)
                            .color(c.muted_foreground)
                            .looping(LoopSpec::rotation(1.0))
                            .a11y_hidden(),
                    )
                    .child(text(loading.clone()).font(t.ty.sm).color(c.muted_foreground)),
            );
        } else if visible.is_empty() {
            list = list.child(
                row()
                    .key("empty")
                    .w_full()
                    .px(10.0)
                    .py(24.0)
                    .center()
                    .child(text(self.empty.clone()).font(t.ty.sm).color(c.muted_foreground)),
            );
        }
        let mut position = 0;
        for (shown, (g, items)) in visible.iter().enumerate() {
            let group = &self.groups[*g];
            if group.separated && shown > 0 {
                list = list.child(el().h(1.0).mx(-4.0).my(4.0).fill(c.border).a11y_hidden());
            }
            if let Some(heading) = &group.heading {
                list = list.child(popup_label(t, heading, false).key(format!("{key}-group-{g}")));
            }
            for item in items {
                let is_active = active.as_deref() == Some(item.id.as_str());
                let two_lines = item.description.is_some();
                let mut texts = col().grow(1.0).shrink().min_w(0.0).child(
                    text(item.label.clone()).key("label").font(t.ty.sm).color(c.foreground).truncate().a11y_hidden(),
                );
                if let Some(d) = &item.description {
                    texts = texts.child(
                        text(d.clone())
                            .key("description")
                            .font(t.ty.xs)
                            .color(c.muted_foreground)
                            .truncate()
                            .a11y_hidden(),
                    );
                }
                let mut visual =
                    row().w_full().min_h(32.0).px(10.0).py(if two_lines { 7.0 } else { 5.0 }).gap(8.0).center_y();
                visual = t.corner(visual, POPUP_ROW_RADIUS);
                if let Some(g) = item.glyph {
                    let glyph = popup_row_icon(t, g, false);
                    visual = visual.child(if is_active { glyph.color(c.foreground) } else { glyph });
                }
                visual = visual.child(texts);
                if let Some(keys) = &item.shortcut {
                    visual = visual.child(Kbd::new(keys.clone()).build(t).ml(8.0).a11y_hidden());
                }
                if let Some(checked) = item.checked {
                    visual = visual.child(popup_check(t, checked));
                }
                if is_active {
                    visual = visual.fill(popup_highlight_fill(t, false));
                    if t.dark && t.finish == Finish::Depth {
                        visual = visual.box_shadow(inset(1.0, 0.0, white(0.04)));
                    }
                }
                if item.disabled {
                    visual = visual.opacity(0.5);
                }
                let mut option = headless::ListboxItem::new(&item.id, &item.label).disabled(item.disabled);
                if let Some(d) = &item.description {
                    option = option.description(d);
                }
                let mut e = option
                    .visual(visual)
                    .build_virtual_option(position, count, is_active)
                    .key(item_key(&key, &item.id))
                    .preserve_focus_on_press(true);
                if let Some(checked) = item.checked {
                    e = e.a11y_selected(checked);
                }
                if !item.disabled {
                    let (hover_access, hover_id) = (Rc::clone(&self.access), item.id.clone());
                    e = e.on_hover_handler(TxHandler::from_erased(move |s, _| {
                        let st = hover_access(s);
                        if st.active.as_deref() != Some(hover_id.as_str()) {
                            st.active = Some(hover_id.clone());
                        }
                    }));
                    if let Some(run) = &self.run {
                        let (run, id) = (Rc::clone(run), item.id.clone());
                        e = e.on_press(TxHandler::from_erased(move |s, tx| run(s, &id, tx)));
                    }
                }
                list = list.child(e);
                position += 1;
            }
        }
        // Notra: `transition-[height] duration-150 ease-out` on the list. The rows swap at once
        // and the viewport eases to their height, with the palette's own frames following on
        // the same curve.
        let results = col()
            .key("results")
            .w_full()
            .max_h(self.max_height)
            .shrink()
            .min_h(0.0)
            .scroll(ScrollSpec { stick_bottom: false })
            .frame_motion(command_resize())
            .child(list.instant_changes());
        col()
            .key(key)
            .w_full()
            .min_h(0.0)
            .shrink()
            .items_stretch()
            .frame_motion(command_resize())
            .child(input)
            .child(results)
    }
}

/// A [`Command`] palette in a dialog near the top of the window, so the search field stays put
/// while the results under it grow and shrink.
#[must_use]
pub struct CommandDialog {
    command: Command,
    open: bool,
    width: f32,
    close: Option<TxHandler>,
}

impl CommandDialog {
    /// Wraps `command`. Open it from [`Command::is_shortcut`] in the window's `on_key`, and
    /// call [`CommandState::reset`] as you do, so it opens empty with its field focused.
    pub fn new(command: Command) -> CommandDialog {
        CommandDialog { command, open: false, width: 512.0, close: None }
    }

    /// Whether the dialog shows. The app owns this.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The dialog's width in points: 512 by default.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Called on Escape and on a press outside. Set your open flag false there, and in
    /// [`Command::on_run`] when a command should close the palette.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.close = Some(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)));
        self
    }

    /// Pushes the dialog into `layer` while it is open.
    pub fn build(self, t: &Theme, layer: &mut Vec<El>) {
        if !self.open {
            // Nothing to mount, and nothing to compute for a closed palette.
            return;
        }
        let c = &t.c;
        let key = format!("{}-palette", self.command.key);
        let label = self.command.label.clone();
        let body = self.command.body(t, 48.0);
        // The frame Dialog draws, around the palette, on Dialog's motion: 200 ms in from 0.96 and
        // 150 ms out, on Notra's ease-out. The palette sits near the top of its layer, so it
        // scales about itself on the way in; on the way out the layer plays the exit for it.
        let (enter, exit) = (css(DIALOG_ENTER_MS, ease::OUT), css(DIALOG_EXIT_MS, ease::OUT));
        let panel = Dialog::surface(t, col().w(self.width).shrink().min_h(0.0).padding(2.0))
            .clip_rounded(16.0)
            .frame_motion(command_resize())
            .child(body)
            .transition(Transition::scale(0.96))
            .transition_motion(enter, exit)
            .transition_opacity_motion(Anim::INSTANT, Anim::INSTANT);
        let scrim =
            el().fill(c.scrim).backdrop_blur(2.0).transition(Transition::opacity()).transition_motion(enter, exit);
        let mut dialog = headless::Dialog::new(key)
            .open(true)
            .label(label)
            .scrim(scrim)
            // 15% of the window down, capped at 128 points; the results scroll before the
            // dialog reaches the bottom edge.
            .layer_box(
                col()
                    .items_center()
                    .pt(112.0)
                    .pb(16.0)
                    .px(16.0)
                    .transition(Transition::opacity())
                    .transition_motion(enter, exit),
            )
            .content(panel);
        if let Some(close) = self.close {
            dialog = dialog.on_close_handler(close);
        }
        dialog.build(layer);
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};

    use crate::{Command, CommandDialog, CommandGroup, CommandItem, CommandState, Theme};

    #[derive(Default)]
    struct App {
        inline: CommandState,
        palette: CommandState,
        open: bool,
        ran: Vec<String>,
    }

    fn groups() -> Vec<CommandGroup> {
        vec![
            CommandGroup::new("Create").item(CommandItem::new("new-post", "New changelog post").shortcut("C")),
            CommandGroup::new("Navigate")
                .item(CommandItem::new("sites", "Go to Sites"))
                .item(CommandItem::new("billing", "Go to Billing").disabled(true))
                .item(CommandItem::new("github", "Connect GitHub")),
            CommandGroup::new("Account")
                .separated()
                .item(CommandItem::new("theme", "Toggle theme").keywords(["dark mode"])),
        ]
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        let mut layer = Vec::new();
        let inline = Command::new("inline", &s.inline, groups(), |s: &mut App| &mut s.inline)
            .on_run(|s: &mut App, id| s.ran.push(id.to_owned()))
            .width(420.0)
            .build(&t);
        CommandDialog::new(Command::new("cmdk", &s.palette, groups(), |s: &mut App| &mut s.palette).on_run(
            |s: &mut App, id| {
                s.ran.push(id.to_owned());
                s.open = false;
            },
        ))
        .open(s.open)
        .on_close(|s: &mut App| s.open = false)
        .build(&t, &mut layer);
        crate::root(col().padding(20.0).child(inline), layer)
    }

    fn settle(rt: &mut Runtime<App>) {
        for _ in 0..30 {
            rt.frame(1.0 / 60.0);
        }
    }

    fn press(rt: &mut Runtime<App>, key: Key) {
        rt.key(KeyEvent { key, mods: Mods::default() });
        settle(rt);
    }

    fn tap(rt: &mut Runtime<App>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element keyed {key:?}"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(rt);
    }

    fn runtime(app: App) -> Runtime<App> {
        let mut rt = Runtime::new(app, view, (720.0, 640.0), Env::new(false, 2.0));
        rt.frame(0.0);
        rt
    }

    #[test]
    fn arrows_skip_disabled_items_and_return_runs_the_highlighted_one() {
        let mut rt = runtime(App::default());
        tap(&mut rt, "inline-search");
        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.ran, ["new-post"], "the first item is highlighted to begin with");

        press(&mut rt, Key::Down);
        press(&mut rt, Key::Down);
        assert_eq!(rt.state.inline.active(), Some("github"), "Down steps over the disabled item");
        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.ran, ["new-post", "github"]);

        tap(&mut rt, "inline-item-billing");
        assert_eq!(rt.state.ran.len(), 2, "a disabled item can't be run");
    }

    #[test]
    fn typing_filters_by_label_and_keywords_and_shows_the_empty_line() {
        let mut rt = runtime(App::default());
        tap(&mut rt, "inline-search");
        rt.paste("dark");
        settle(&mut rt);
        assert!(rt.find("inline-item-theme").is_some(), "keywords match");
        assert!(rt.find("inline-item-sites").is_none());
        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.ran, ["theme"]);

        rt.paste("zzz");
        settle(&mut rt);
        assert!(rt.find("inline-list/empty").is_some());
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Command palette"), "the field is named: {tree}");
    }

    #[test]
    fn the_dialog_runs_a_pressed_item_and_closes_on_escape() {
        let mut app = App { open: true, ..App::default() };
        app.palette.reset();
        let mut rt = runtime(app);
        settle(&mut rt);
        tap(&mut rt, "cmdk-item-sites");
        assert_eq!(rt.state.ran, ["sites"]);
        assert!(!rt.state.open, "the app closed the palette from on_run");

        rt.state.open = true;
        rt.state.palette.reset();
        rt.update(|_, _| {});
        settle(&mut rt);
        press(&mut rt, Key::Escape);
        assert!(!rt.state.open);
    }

    #[test]
    fn the_results_ease_to_their_new_height_in_150_ms_while_the_rows_swap_at_once() {
        // Notra: `transition-[height] duration-150 ease-out` on the list.
        let mut rt = runtime(App::default());
        tap(&mut rt, "inline-search");
        let height = |rt: &Runtime<App>, key: &str| rt.presented(key).expect("drawn").0[3];
        let (from, frame_from) = (height(&rt, "inline/results"), height(&rt, "inline"));
        rt.paste("theme");
        let mut seen = Vec::new();
        for _ in 0..10 {
            rt.frame(1.0 / 60.0);
            assert!(rt.presented("inline-item-sites").is_none(), "filtered rows leave at once");
            seen.push((height(&rt, "inline/results"), height(&rt, "inline")));
        }
        let to = seen[9].0;
        assert!(to < from - 100.0, "one result is much shorter than six: {from} to {to}");
        for frame in [1usize, 3, 6] {
            let p = crate::ease::OUT.eval((frame as f32 / 60.0) / 0.15);
            let (results, palette) = seen[frame - 1];
            assert!((results - (from + (to - from) * p)).abs() < 0.1, "frame {frame}: {seen:?}");
            // The surface around the list follows on the same curve.
            assert!((palette - results - (frame_from - from)).abs() < 0.1, "frame {frame}: {seen:?}");
        }
        assert_eq!(seen[8].0, to, "landed after 150 ms");
    }

    #[test]
    fn the_dialog_fades_in_over_200_ms_with_its_backdrop() {
        let mut rt = runtime(App::default());
        rt.update(|s, _| s.open = true);
        for frame in 1..=12 {
            rt.frame(1.0 / 60.0);
            let p = crate::ease::OUT.eval((frame as f32 / 60.0 / 0.2).min(1.0));
            let (panel, scrim) =
                (rt.presented("cmdk-palette-dialog").unwrap().1, rt.presented("cmdk-palette-scrim").unwrap().1);
            assert!(
                (panel - p).abs() < 0.01 && (scrim - p).abs() < 0.01,
                "frame {frame}: {panel} {scrim}, expected {p}"
            );
        }
    }
}
