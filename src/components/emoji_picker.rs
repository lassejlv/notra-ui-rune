//! Emoji Picker: a searchable emoji grid with category tabs and skin tones, the same picker in
//! a popover, a quick-reactions pill, and `:shortcode:` suggestions for a text field.
//!
//! The emoji table is emojibase's (Unicode 15, MIT licence): 1,870 emoji with names, shortcodes,
//! keywords and skin tones, parsed once on first use.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;
use std::sync::LazyLock;

use rune::{
    Anim, AutoComplete, Color, Easing, El, GrowthSpec, Icon, Key, KeyEvent, ScrollSpec, Shadow, StateAccess, TextEdit,
    TextStyle, Transition, Tx, TxHandler, Vec2, VisibleRowsHandler, col, el, icon, row, text,
};
use rune_headless::{self as headless, Placement};

use super::dropdown_menu::{
    POPUP_ROW_RADIUS, popup_anchor, popup_highlight_fill, popup_motion, popup_surface, popup_transition,
};
use super::input::field_editor;
use crate::icons;
use crate::theme::{Finish, Theme, css, ease, inset, white};

const COLUMNS: usize = 7;
const CELL: f32 = 42.0;
const VIEW_ROWS: usize = 7;
const RECENT_LIMIT: usize = 16;
const TONE_SWATCHES: [&str; 6] = ["✋", "✋🏻", "✋🏼", "✋🏽", "✋🏾", "✋🏿"];
const POPULAR: [&str; 40] = [
    "+1",
    "heart",
    "joy",
    "fire",
    "tada",
    "pray",
    "eyes",
    "rocket",
    "white_check_mark",
    "100",
    "sob",
    "rofl",
    "heart_eyes",
    "blush",
    "smile",
    "grin",
    "sweat_smile",
    "slightly_smiling_face",
    "wink",
    "thinking",
    "clap",
    "raised_hands",
    "sparkles",
    "muscle",
    "partying_face",
    "sunglasses",
    "wave",
    "handshake",
    "ok_hand",
    "skull",
    "saluting_face",
    "cry",
    "star",
    "bulb",
    "warning",
    "x",
    "bug",
    "pushpin",
    "laughing",
    "-1",
];

/// One emoji per line: emoji, name, shortcodes, keywords, emojibase group, skin tones (light to
/// dark), tab separated.
static DATA: &str = include_str!("emoji_picker_data.tsv");

/// The sections of the grid, in the order of their tabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EmojiPickerCategory {
    /// The emoji picked most recently. The section shows once there are some.
    Recent,
    Smileys,
    People,
    Nature,
    Food,
    Travel,
    Activities,
    Objects,
    Symbols,
    Flags,
}

impl EmojiPickerCategory {
    /// Every category, in tab order.
    pub const ALL: [EmojiPickerCategory; 10] = [
        EmojiPickerCategory::Recent,
        EmojiPickerCategory::Smileys,
        EmojiPickerCategory::People,
        EmojiPickerCategory::Nature,
        EmojiPickerCategory::Food,
        EmojiPickerCategory::Travel,
        EmojiPickerCategory::Activities,
        EmojiPickerCategory::Objects,
        EmojiPickerCategory::Symbols,
        EmojiPickerCategory::Flags,
    ];

    /// The name assistive technology reads for the category's tab.
    pub fn label(self) -> &'static str {
        match self {
            EmojiPickerCategory::Recent => "Recently used",
            EmojiPickerCategory::Smileys => "Smileys and emotion",
            EmojiPickerCategory::People => "People and body",
            EmojiPickerCategory::Nature => "Animals and nature",
            EmojiPickerCategory::Food => "Food and drink",
            EmojiPickerCategory::Travel => "Travel and places",
            EmojiPickerCategory::Activities => "Activities",
            EmojiPickerCategory::Objects => "Objects",
            EmojiPickerCategory::Symbols => "Symbols",
            EmojiPickerCategory::Flags => "Flags",
        }
    }

    fn id(self) -> &'static str {
        match self {
            EmojiPickerCategory::Recent => "recent",
            EmojiPickerCategory::Smileys => "smileys",
            EmojiPickerCategory::People => "people",
            EmojiPickerCategory::Nature => "nature",
            EmojiPickerCategory::Food => "food",
            EmojiPickerCategory::Travel => "travel",
            EmojiPickerCategory::Activities => "activities",
            EmojiPickerCategory::Objects => "objects",
            EmojiPickerCategory::Symbols => "symbols",
            EmojiPickerCategory::Flags => "flags",
        }
    }

    fn glyph(self) -> &'static Icon {
        match self {
            EmojiPickerCategory::Recent => &icons::CLOCK,
            EmojiPickerCategory::Smileys => &icons::SMILE,
            EmojiPickerCategory::People => &icons::USER,
            EmojiPickerCategory::Nature => &icons::LEAF,
            EmojiPickerCategory::Food => &icons::UTENSILS,
            EmojiPickerCategory::Travel => &icons::PLANE,
            EmojiPickerCategory::Activities => &icons::TROPHY,
            EmojiPickerCategory::Objects => &icons::LIGHTBULB,
            EmojiPickerCategory::Symbols => &icons::HEART,
            EmojiPickerCategory::Flags => &icons::FLAG,
        }
    }

    fn from_group(group: &str) -> Option<EmojiPickerCategory> {
        Some(match group {
            "0" => EmojiPickerCategory::Smileys,
            "1" => EmojiPickerCategory::People,
            "3" => EmojiPickerCategory::Nature,
            "4" => EmojiPickerCategory::Food,
            "5" => EmojiPickerCategory::Travel,
            "6" => EmojiPickerCategory::Activities,
            "7" => EmojiPickerCategory::Objects,
            "8" => EmojiPickerCategory::Symbols,
            "9" => EmojiPickerCategory::Flags,
            _ => return None,
        })
    }
}

/// One emoji in the table.
#[derive(Debug)]
pub struct EmojiPickerEmoji {
    /// The emoji in its default (yellow) tone.
    pub emoji: &'static str,
    /// Its Unicode name, like "grinning face".
    pub name: &'static str,
    /// Its shortcodes without colons, like `tada`.
    pub shortcodes: Vec<&'static str>,
    pub category: EmojiPickerCategory,
    tones: Vec<&'static str>,
    terms: Vec<String>,
    order: usize,
    popularity: usize,
}

impl EmojiPickerEmoji {
    /// The emoji in skin tone `tone`: 0 is the default, 1 to 5 run light to dark. An emoji
    /// without skin tones is returned as it is.
    pub fn with_tone(&self, tone: u8) -> &'static str {
        match tone {
            0 => self.emoji,
            t => self.tones.get(usize::from(t) - 1).copied().unwrap_or(self.emoji),
        }
    }

    /// The shortcode that names this emoji and no other, preferring one that starts with
    /// `prefix`.
    pub fn shortcode(&self, prefix: &str) -> Option<&'static str> {
        let mut own = self
            .shortcodes
            .iter()
            .copied()
            .filter(|code| INDEX.by_shortcode.get(code).is_some_and(|&i| std::ptr::eq(&INDEX.list[i], self)));
        let first = own.next();
        if prefix.is_empty() {
            return first;
        }
        first.filter(|c| c.starts_with(prefix)).or_else(|| own.find(|c| c.starts_with(prefix))).or(first)
    }
}

struct Index {
    list: Vec<EmojiPickerEmoji>,
    /// Every emoji and every tone of it, to its entry.
    by_emoji: HashMap<&'static str, usize>,
    by_shortcode: HashMap<&'static str, usize>,
}

fn words(value: &str) -> impl Iterator<Item = String> + '_ {
    value
        .split(|c: char| {
            c.is_whitespace() || matches!(c, '_' | ':' | ',' | '.' | '(' | ')' | '\'' | '"' | '“' | '”' | '-')
        })
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
}

static INDEX: LazyLock<Index> = LazyLock::new(|| {
    let mut list = Vec::with_capacity(1900);
    for (order, line) in DATA.lines().enumerate() {
        let mut fields = line.split('\t');
        let (Some(emoji), Some(name)) = (fields.next(), fields.next()) else { continue };
        let codes: Vec<&'static str> = fields.next().unwrap_or("").split(' ').filter(|c| !c.is_empty()).collect();
        let tags = fields.next().unwrap_or("");
        let Some(category) = fields.next().and_then(EmojiPickerCategory::from_group) else { continue };
        let tones: Vec<&'static str> = fields.next().unwrap_or("").split(' ').filter(|t| !t.is_empty()).collect();
        let mut terms: Vec<String> = words(name).collect();
        terms.extend(codes.iter().map(|c| c.to_lowercase()));
        terms.extend(codes.iter().flat_map(|c| words(c)));
        terms.extend(tags.split(' ').filter(|t| !t.is_empty()).map(str::to_lowercase));
        terms.sort();
        terms.dedup();
        list.push(EmojiPickerEmoji {
            emoji,
            name,
            shortcodes: codes,
            category,
            tones,
            terms,
            order,
            popularity: usize::MAX,
        });
    }
    let mut by_emoji = HashMap::new();
    let mut by_shortcode = HashMap::new();
    for (i, item) in list.iter().enumerate() {
        by_emoji.insert(item.emoji, i);
        for tone in &item.tones {
            by_emoji.insert(*tone, i);
        }
        for code in &item.shortcodes {
            by_shortcode.entry(*code).or_insert(i);
        }
    }
    for (rank, code) in POPULAR.iter().enumerate() {
        if let Some(&i) = by_shortcode.get(code) {
            list[i].popularity = list[i].popularity.min(rank);
        }
    }
    Index { list, by_emoji, by_shortcode }
});

/// How many emoji the table holds.
pub fn emoji_picker_count() -> usize {
    INDEX.list.len()
}

/// The emoji a shortcode names, like `tada` (without colons).
pub fn emoji_picker_find(shortcode: &str) -> Option<&'static EmojiPickerEmoji> {
    INDEX.by_shortcode.get(shortcode.to_lowercase().as_str()).map(|&i| &INDEX.list[i])
}

/// The entry for `emoji`, in any skin tone.
pub fn emoji_picker_lookup(emoji: &str) -> Option<&'static EmojiPickerEmoji> {
    INDEX.by_emoji.get(emoji).map(|&i| &INDEX.list[i])
}

fn normalize(query: &str) -> String {
    query.trim().trim_matches(':').to_lowercase()
}

fn score(item: &EmojiPickerEmoji, query: &str, tokens: &[String]) -> Option<u8> {
    let name = item.name.to_lowercase();
    if item.shortcodes.contains(&query) || name == query {
        return Some(0);
    }
    if item.shortcodes.iter().any(|c| c.starts_with(query)) || name.starts_with(query) {
        return Some(1);
    }
    if tokens.iter().all(|token| item.terms.iter().any(|term| term.starts_with(token.as_str()))) {
        let first = tokens.first().map_or("", String::as_str);
        return Some(if words(item.name).any(|w| w.starts_with(first)) { 2 } else { 3 });
    }
    if tokens.len() == 1
        && query.len() >= 3
        && (name.contains(query) || item.shortcodes.iter().any(|c| c.contains(query)))
    {
        return Some(4);
    }
    None
}

fn search_indices(query: &str, limit: usize) -> Vec<usize> {
    let query = normalize(query);
    let tokens: Vec<String> = words(&query).collect();
    if tokens.is_empty() {
        return Vec::new();
    }
    let mut scored: Vec<(u8, usize, usize, usize)> = INDEX
        .list
        .iter()
        .enumerate()
        .filter_map(|(i, item)| score(item, &query, &tokens).map(|s| (s, item.popularity, item.order, i)))
        .collect();
    scored.sort_unstable();
    scored.into_iter().take(limit).map(|(_, _, _, i)| i).collect()
}

/// The emoji that match `query`, best first: exact shortcodes and names, then prefixes, then
/// keywords. At most `limit` of them.
pub fn emoji_picker_search(query: &str, limit: usize) -> Vec<&'static EmojiPickerEmoji> {
    search_indices(query, limit).into_iter().map(|i| &INDEX.list[i]).collect()
}

/// A picker's query, skin tone, highlight and recently used emoji. The app keeps one
/// (`EmojiPickerState::default()`) and can save [`EmojiPickerState::tone`] and
/// [`EmojiPickerState::recent`] between runs.
#[derive(Clone, Debug, Default)]
pub struct EmojiPickerState {
    query: TextEdit,
    tone: u8,
    tone_open: bool,
    active: Option<String>,
    recent: Vec<&'static str>,
    category: Option<EmojiPickerCategory>,
    /// The query the grid last showed, and where each emoji stood in its first rows: what the
    /// cells of the next layout glide from.
    shown: String,
    from: Rc<HashMap<String, (usize, usize)>>,
}

impl EmojiPickerState {
    /// What is typed in the search field.
    pub fn query(&self) -> &str {
        &self.query.text
    }

    /// The chosen skin tone: 0 is the default, 1 to 5 run light to dark.
    pub fn tone(&self) -> u8 {
        self.tone
    }

    /// Sets the skin tone, as when restoring a saved one.
    pub fn set_tone(&mut self, tone: u8) {
        self.tone = tone.min(5);
    }

    /// The recently picked emoji, newest first.
    pub fn recent(&self) -> &[&'static str] {
        &self.recent
    }

    /// Restores a saved list of recently picked emoji, newest first. Unknown ones are dropped.
    pub fn set_recent<'a>(&mut self, emoji: impl IntoIterator<Item = &'a str>) {
        self.recent =
            emoji.into_iter().filter_map(|e| emoji_picker_lookup(e).map(|i| i.emoji)).take(RECENT_LIMIT).collect();
    }

    /// Moves `emoji` to the front of the recently used list. The picker calls it for every pick.
    pub fn remember(&mut self, emoji: &str) {
        if let Some(item) = emoji_picker_lookup(emoji) {
            self.recent.retain(|e| *e != item.emoji);
            self.recent.insert(0, item.emoji);
            self.recent.truncate(RECENT_LIMIT);
        }
    }

    /// Empties the search, drops the highlight and focuses the search field. Call it when the
    /// picker's popover opens.
    pub fn reset(&mut self) {
        self.query = TextEdit::new("");
        self.query.focused = true;
        self.active = None;
        self.tone_open = false;
        self.category = None;
        // A picker that opens afresh has nothing to glide from.
        self.shown = String::new();
        self.from = Rc::default();
    }

    /// Notes where the emoji on screen stand before the grid changes to the current query, so
    /// the ones that stay can glide to their new places. Call it right after changing the query.
    fn retarget(&mut self) {
        let old =
            if normalize(&self.shown).is_empty() { Layout::browse(&self.recent) } else { Layout::search(&self.shown) };
        let mut from = HashMap::new();
        for (r, cells) in old.rows.iter().take(VIEW_ROWS + 3).enumerate() {
            for (c, cell) in cells.iter().enumerate() {
                from.insert(cell.id(), (r, c));
            }
        }
        self.from = Rc::new(from);
        self.shown = self.query.text.clone();
    }
}

/// The curve the picker's own motion runs on: `cubic-bezier(0.2, 0, 0, 1)`.
const EMOJI_EASE: Easing = Easing::cubic(0.2, 0.0, 0.0, 1.0);
/// A cell that stays glides to its new place in 220 ms, if that is within two cells.
const EMOJI_MOVE_MS: f32 = 220.0;
/// A cell that arrives fades in over 140 ms from 0.94 of its size.
const EMOJI_FADE_MS: f32 = 140.0;
/// A cell that leaves a spot that stays empty fades out over 120 ms.
const EMOJI_GHOST_MS: f32 = 120.0;

type StateLens = Rc<dyn for<'a> Fn(StateAccess<'a>) -> &'a mut EmojiPickerState>;
type EmojiHandler = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
type PickHandler = Rc<dyn Fn(StateAccess<'_>, usize, &mut Tx)>;
type StageHandler = Rc<dyn Fn(StateAccess<'_>, EmojiPickerStage, &mut Tx)>;

fn pin_lens<T: 'static, F: for<'a> Fn(StateAccess<'a>) -> &'a mut T + 'static>(f: F) -> F {
    f
}

#[derive(Clone, Copy)]
struct Cell {
    index: usize,
    recent: bool,
}

impl Cell {
    fn id(self) -> String {
        let emoji = INDEX.list[self.index].emoji;
        if self.recent { format!("recent:{emoji}") } else { emoji.to_owned() }
    }
}

struct Layout {
    rows: Vec<Vec<Cell>>,
    sections: Vec<(EmojiPickerCategory, usize)>,
}

impl Layout {
    fn search(query: &str) -> Layout {
        let cells: Vec<Cell> =
            search_indices(query, usize::MAX).into_iter().map(|index| Cell { index, recent: false }).collect();
        Layout { rows: cells.chunks(COLUMNS).map(<[Cell]>::to_vec).collect(), sections: Vec::new() }
    }

    fn browse(recent: &[&'static str]) -> Layout {
        let mut rows = Vec::new();
        let mut sections = Vec::new();
        for category in EmojiPickerCategory::ALL {
            let cells: Vec<Cell> = if category == EmojiPickerCategory::Recent {
                recent.iter().filter_map(|e| INDEX.by_emoji.get(e)).map(|&index| Cell { index, recent: true }).collect()
            } else {
                INDEX
                    .list
                    .iter()
                    .enumerate()
                    .filter(|(_, item)| item.category == category)
                    .map(|(index, _)| Cell { index, recent: false })
                    .collect()
            };
            if cells.is_empty() {
                continue;
            }
            sections.push((category, rows.len()));
            rows.extend(cells.chunks(COLUMNS).map(<[Cell]>::to_vec));
        }
        Layout { rows, sections }
    }

    fn position(&self, id: &str) -> Option<(usize, usize)> {
        self.rows.iter().enumerate().find_map(|(r, cells)| cells.iter().position(|c| c.id() == id).map(|c| (r, c)))
    }

    fn section_at(&self, row: usize) -> Option<EmojiPickerCategory> {
        self.sections.iter().rev().find(|(_, start)| *start <= row).map(|(category, _)| *category)
    }
}

fn glyph(emoji: &str, size: f32) -> El {
    text(emoji.to_owned()).font(TextStyle::new(size, 400.0).lh(size)).a11y_hidden()
}

fn round_button(t: &Theme, side: f32, content: El) -> El {
    el().size(side, side)
        .center()
        .radius(side / 2.0)
        .hover_fill(t.c.muted)
        .focus_ring(2.0, 0.0, t.c.ring)
        .child(content)
}

/// A categorized emoji picker with search and skin-tone selection.
///
/// ```
/// use notra_ui::{EmojiPicker, EmojiPickerState, Theme};
///
/// struct App { picker: EmojiPickerState }
/// let t = Theme::notra(false);
/// let state = EmojiPickerState::default();
/// let _el = EmojiPicker::new("emoji", &state, |s: &mut App| &mut s.picker).build(&t);
/// ```
#[must_use]
pub struct EmojiPicker {
    key: String,
    state: EmojiPickerState,
    access: StateLens,
    select: Option<EmojiHandler>,
    back: Option<TxHandler>,
}

impl EmojiPicker {
    /// A picker keyed `key`. `state` is the app's [`EmojiPickerState`] and `access` says where
    /// it lives, so typing, tabs and the skin tone can change it.
    pub fn new<S: 'static>(
        key: impl Into<String>,
        state: &EmojiPickerState,
        access: impl for<'a> Fn(&'a mut S) -> &'a mut EmojiPickerState + 'static,
    ) -> EmojiPicker {
        EmojiPicker {
            key: key.into(),
            state: state.clone(),
            access: Rc::new(pin_lens(move |s| access(s.downcast::<S>()))),
            select: None,
            back: None,
        }
    }

    /// Called with the picked emoji, in the chosen skin tone.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.select = Some(Rc::new(move |s, emoji, _| f(s.downcast::<S>(), emoji)));
        self
    }

    /// [`EmojiPicker::on_select`] with the change's `Tx`.
    pub fn on_select_tx<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.select = Some(Rc::new(move |s, emoji, tx| f(s.downcast::<S>(), emoji, tx)));
        self
    }

    /// Shows a back arrow before the search field and calls `f` when it is pressed.
    pub fn on_back<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.back = Some(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)));
        self
    }

    /// The picker, 314 by 398 points, without a surface: put it in a card or use
    /// [`EmojiPickerPopover`].
    pub fn build(self, t: &Theme) -> El {
        let c = &t.c;
        let key = self.key.clone();
        let viewport_key = format!("{key}-grid");
        let searching = !normalize(&self.state.query.text).is_empty();
        let browse = Rc::new(Layout::browse(&self.state.recent));
        let layout = if searching { Rc::new(Layout::search(&self.state.query.text)) } else { Rc::clone(&browse) };
        // The highlighted cell: the one the arrow keys chose, or the best match while searching.
        let active: Option<String> = self
            .state
            .active
            .clone()
            .filter(|id| layout.position(id).is_some())
            .or_else(|| searching.then(|| layout.rows.first().and_then(|r| r.first()).map(|c| c.id())).flatten());
        let tone = self.state.tone;

        let pick: PickHandler = {
            let (access, select) = (Rc::clone(&self.access), self.select.clone());
            Rc::new(move |mut s: StateAccess<'_>, index: usize, tx: &mut Tx| {
                let item = &INDEX.list[index];
                let emoji = {
                    let st = access(s.reborrow());
                    st.remember(item.emoji);
                    item.with_tone(st.tone)
                };
                if let Some(select) = &select {
                    select(s, emoji, tx);
                }
            })
        };

        // The header: an optional back arrow, the search pill (or the skin tones in its place)
        // and the skin tone button.
        let mut header = row().key("header").w_full().pt(10.0).px(10.0).pb(8.0).gap(6.0).center_y();
        if let Some(back) = self.back {
            let b = round_button(t, 36.0, icon(&icons::ARROW_LEFT, 20.0).color(c.muted_foreground).a11y_hidden());
            header =
                header.child(headless::Button::new(b).label("Back").on_press(back).build().key(format!("{key}-back")));
        }
        let pill = row()
            .key("search-pill")
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .h(36.0)
            .radius(18.0)
            .fill(c.muted)
            .center_y()
            // The search and the tones slide in and out under the pill's edge.
            .clip_rounded(18.0);
        let pill = if self.state.tone_open {
            // Notra: the tones fan out from the hand, the nearest first (40 ms, then one every
            // 22), each over 200 ms from 16 points to the right at 0.75; they leave together in
            // 100 ms. The row carries the exit, since what is removed is the row.
            let fold = Transition::offset(16.0, 0.0).combined(Transition::scale(0.75).allow_small_scale());
            let mut swatches = row()
                .key("tones")
                .role("radiogroup")
                .label("Skin tone")
                .w_full()
                .px(4.0)
                .center_y()
                .justify_between()
                .transition(Transition::asymmetric(Transition::identity(), fold))
                .transition_motion(css(200.0, EMOJI_EASE), css(100.0, ease::OUT));
            for (i, swatch) in TONE_SWATCHES.iter().enumerate() {
                let on = usize::from(tone) == i;
                let access = Rc::clone(&self.access);
                let b = el()
                    .size(28.0, 28.0)
                    .center()
                    .radius(14.0)
                    .fill(if on { c.background } else { Color::TRANSPARENT })
                    .hover_fill(if on { c.background } else { c.background.alpha(0.7) })
                    .focus_ring(2.0, 0.0, c.ring)
                    .child(glyph(swatch, 16.0))
                    .transition(fold)
                    .transition_motion(css(200.0, EMOJI_EASE), css(100.0, ease::OUT))
                    .enter_delay((40.0 + (TONE_SWATCHES.len() - 1 - i) as f32 * 22.0) / 1000.0);
                swatches = swatches.child(
                    b.key(format!("{key}-tone-{i}"))
                        .role("radio")
                        .label(["Default", "Light", "Medium-light", "Medium", "Medium-dark", "Dark"][i])
                        .checked(on)
                        .focusable(true)
                        .on_press(TxHandler::from_erased(move |s, _| {
                            let st = access(s);
                            st.tone = i as u8;
                            st.tone_open = false;
                            st.query.focused = true;
                        })),
                );
            }
            pill.child(swatches)
        } else {
            let (edit_access, change_access, key_access) =
                (Rc::clone(&self.access), Rc::clone(&self.access), Rc::clone(&self.access));
            let (key_layout, key_active, key_pick, key_name) =
                (Rc::clone(&layout), active.clone(), Rc::clone(&pick), key.clone());
            let change_viewport = viewport_key.clone();
            let mut field = headless::TextField::input(&self.state.query, t.ty.sm)
                .key(format!("{key}-search"))
                .label("Search emoji")
                .auto_complete(AutoComplete::List)
                .on_edit_lens(rune::EditLens::from_erased(pin_lens(move |s| &mut edit_access(s).query)))
                .on_change_handler(TxHandler::from_erased(move |s, tx| {
                    let st = change_access(s);
                    st.active = None;
                    st.retarget();
                    tx.scroll_to_instant(change_viewport.clone(), 0.0, 0.0);
                }))
                .on_key_handler(rune::KeyHandler::from_erased(move |mut s, ev: &KeyEvent, tx| {
                    let at = key_active.as_deref().and_then(|id| key_layout.position(id));
                    let rows = &key_layout.rows;
                    let to = match ev.key {
                        Key::Enter => {
                            if let Some((r, col)) = at {
                                key_pick(s, rows[r][col].index, tx);
                            }
                            return true;
                        }
                        Key::Escape => {
                            let st = key_access(s.reborrow());
                            if st.query.text.is_empty() {
                                return false;
                            }
                            st.query = TextEdit::new("");
                            st.query.focused = true;
                            st.active = None;
                            st.retarget();
                            return true;
                        }
                        _ if rows.is_empty() => return false,
                        Key::Down => at.map_or((0, 0), |(r, col)| {
                            let r = (r + 1).min(rows.len() - 1);
                            (r, col.min(rows[r].len() - 1))
                        }),
                        Key::Up => match at {
                            Some((r, col)) if r > 0 => (r - 1, col.min(rows[r - 1].len() - 1)),
                            other => other.unwrap_or((0, 0)),
                        },
                        // Left and right move the caret until a cell is highlighted.
                        Key::Right => match at {
                            Some((r, col)) if col + 1 < rows[r].len() => (r, col + 1),
                            Some((r, _)) if r + 1 < rows.len() => (r + 1, 0),
                            Some(at) => at,
                            None => return false,
                        },
                        Key::Left => match at {
                            Some((r, col)) if col > 0 => (r, col - 1),
                            Some((r, _)) if r > 0 => (r - 1, rows[r - 1].len() - 1),
                            Some(at) => at,
                            None => return false,
                        },
                        _ => return false,
                    };
                    tx.scroll_into_view(format!("{key_name}-row-{}", to.0));
                    key_access(s.reborrow()).active = Some(rows[to.0][to.1].id());
                    true
                }));
            if let Some(id) = &active {
                field = field.active_descendant(Some(format!("{key}-cell-{id}")));
            }
            let mut inner = row()
                .w_full()
                .h(36.0)
                .pl(12.0)
                .pr(8.0)
                .gap(8.0)
                .center_y()
                .child(icon(&icons::SEARCH, 16.0).color(c.muted_foreground).a11y_hidden())
                .child(
                    // Typing lands the text at once and lets the grid under it glide.
                    field_editor(t, field, "Search emoji".to_owned())
                        .controls(viewport_key.clone())
                        .animate_edit_layout()
                        .grow(1.0)
                        .shrink(),
                );
            if !self.state.query.text.is_empty() {
                let access = Rc::clone(&self.access);
                let clear = el()
                    .size(18.0, 18.0)
                    .center()
                    .radius(9.0)
                    .fill(c.muted_foreground)
                    .focus_ring(2.0, 0.0, c.ring)
                    .child(icon(&icons::X, 10.0).color(c.muted).a11y_hidden())
                    // Notra: `transition-[opacity,scale] duration-150 ease-out`, from 0.75.
                    .transition(Transition::scale(0.75).allow_small_scale())
                    .transition_motion(css(150.0, ease::OUT), css(150.0, ease::OUT));
                inner = inner.child(
                    headless::Button::new(clear)
                        .label("Clear search")
                        .on_press(TxHandler::from_erased(move |s, _| {
                            let st = access(s);
                            st.query = TextEdit::new("");
                            st.query.focused = true;
                            st.active = None;
                            st.retarget();
                        }))
                        .build()
                        .key(format!("{key}-clear")),
                );
            }
            // Notra: the search slides 12 points left and fades in 100 ms as the tones open, and
            // comes back over 200 ms once they have mostly gone (60 ms later).
            let inner = inner
                .key("search-row")
                .transition(Transition::offset(-12.0, 0.0).combined(Transition::opacity()))
                .transition_motion(css(200.0, EMOJI_EASE), css(100.0, ease::OUT))
                .enter_delay(0.06);
            pill.child(headless::TextField::textbox_container(inner))
        };
        header = header.child(pill);
        let tone_access = Rc::clone(&self.access);
        let tone_button = round_button(t, 36.0, glyph(TONE_SWATCHES[usize::from(tone)], 18.0));
        let tone_button = if self.state.tone_open { tone_button.fill(c.muted) } else { tone_button };
        header = header.child(
            headless::Button::new(tone_button)
                .label("Skin tone")
                .expanded(self.state.tone_open)
                .on_press(TxHandler::from_erased(move |s, _| {
                    let st = tone_access(s);
                    st.tone_open = !st.tone_open;
                }))
                .build()
                .key(format!("{key}-tone")),
        );

        // The grid: rows of seven cells, mounted only while they are near the viewport.
        let grid_height = CELL * VIEW_ROWS as f32;
        let grid = if layout.rows.is_empty() {
            col()
                .key(viewport_key.clone())
                .w_full()
                .h(grid_height)
                .center()
                .px(24.0)
                .child(text("No emoji found").key("empty").font(t.ty.sm).color(c.muted_foreground))
        } else {
            let theme = *t;
            let (row_layout, row_key, row_active, row_pick) =
                (Rc::clone(&layout), key.clone(), active.clone(), Rc::clone(&pick));
            let key_prefix = key.clone();
            // How the grid moves when the query changes it (Notra's `useEmojiGridMotion`): an
            // emoji that stays in its row glides to its new place in 220 ms; one that arrives
            // fades in over 140 ms from 0.94, starting at 0.7 when it lands on a spot that
            // already showed one, which swaps at once instead of crossfading; one that leaves a
            // spot that stays empty fades out in 120 ms. An emoji that changes rows arrives like a
            // new one: Notra glides it when it lands within two cells, which a virtual row here
            // cannot hand over. A picker that has not changed yet has nothing to move from, and
            // its cells just appear.
            let from = Rc::clone(&self.state.from);
            let taken: Rc<HashSet<(usize, usize)>> = Rc::new(from.values().copied().collect());
            let last_row = layout.rows.len() - 1;
            let mut rows = col()
                .key(format!("{key}-rows"))
                .role("listbox")
                .label("Emoji")
                .w_full()
                .growth(GrowthSpec::default())
                .virtual_rows_erased(
                    layout.rows.len(),
                    CELL,
                    move |_, i| format!("{key_prefix}-row-{i}").into(),
                    move |_, i| {
                        let t = &theme;
                        let moves = !from.is_empty();
                        let mut line = row().w_full().h(CELL);
                        if moves {
                            // Emoji replaced in this row go at once; past the end of the last row
                            // nothing replaces them, so they fade where they stood.
                            let leave = if i == last_row { css(EMOJI_GHOST_MS, EMOJI_EASE) } else { Anim::INSTANT };
                            // A virtual row's contents land at once unless it says otherwise.
                            line = line
                                .animate_layout()
                                .child_exit_motion(leave)
                                .transition(Transition::opacity())
                                .transition_motion(css(EMOJI_FADE_MS, EMOJI_EASE), css(EMOJI_GHOST_MS, EMOJI_EASE));
                        }
                        for (j, cell) in row_layout.rows[i].iter().enumerate() {
                            let item = &INDEX.list[cell.index];
                            let id = cell.id();
                            let on = row_active.as_deref() == Some(id.as_str());
                            let (pick, index) = (Rc::clone(&row_pick), cell.index);
                            let mut e = el()
                                .key(format!("{row_key}-cell-{id}"))
                                .role("option")
                                .label(item.name)
                                .size(CELL, CELL)
                                .center()
                                .radius(12.0)
                                .fill(if on { t.c.muted } else { Color::TRANSPARENT })
                                .hover_fill(t.c.muted)
                                .a11y_selected(on)
                                .preserve_focus_on_press(true)
                                .on_press(TxHandler::from_erased(move |s, tx| pick(s, index, tx)))
                                .child(glyph(item.with_tone(tone), 28.0));
                            if moves {
                                let mut arrive = Transition::scale(0.94);
                                if taken.contains(&(i, j)) {
                                    arrive.insertion.opacity = 0.7;
                                }
                                e = e
                                    .transition(arrive)
                                    .transition_motion(css(EMOJI_FADE_MS, EMOJI_EASE), css(EMOJI_GHOST_MS, EMOJI_EASE))
                                    .frame_motion(css(EMOJI_MOVE_MS, EMOJI_EASE));
                            }
                            line = line.child(e);
                        }
                        line
                    },
                )
                .virtual_row_heights_erased(|_, _| CELL);
            if !searching {
                let (access, visible_layout) = (Rc::clone(&self.access), Rc::clone(&layout));
                rows = rows.on_visible_rows_handler(VisibleRowsHandler::from_erased(move |s, range: Range<usize>| {
                    let st = access(s);
                    let section = visible_layout.section_at(range.start);
                    if st.category == section {
                        return false;
                    }
                    st.category = section;
                    true
                }));
            }
            col()
                .key(viewport_key.clone())
                .w_full()
                .h(grid_height)
                .px(10.0)
                .scroll(ScrollSpec { stick_bottom: false })
                .child(rows)
        };

        // The category tabs. While searching every tab leads back to its section.
        let current = if searching { None } else { self.state.category.or(browse.sections.first().map(|(c, _)| *c)) };
        let mut tabs = row()
            .key("categories")
            .role("tablist")
            .label("Categories")
            .w_full()
            .px(10.0)
            .pt(8.0)
            .pb(10.0)
            .justify_between();
        for (category, start) in browse.sections.iter().copied() {
            let on = current == Some(category);
            let (access, viewport) = (Rc::clone(&self.access), viewport_key.clone());
            let ink = if on { c.foreground } else { c.muted_foreground };
            let tab = el()
                .size(32.0, 32.0)
                .center()
                .radius(16.0)
                .fill(if on { c.muted } else { Color::TRANSPARENT })
                .hover_group_pointer()
                .focus_ring(2.0, 0.0, c.ring)
                .motion(t.motion.control)
                .child(icon(category.glyph(), 18.0).color(ink).group_color(c.foreground).a11y_hidden());
            tabs = tabs.child(
                tab.key(format!("{key}-category-{}", category.id()))
                    .role("tab")
                    .label(category.label())
                    .a11y_selected(on)
                    .focusable(true)
                    .on_press(TxHandler::from_erased(move |s, tx| {
                        let st = access(s);
                        st.query = TextEdit::new("");
                        st.active = None;
                        st.category = Some(category);
                        st.retarget();
                        tx.scroll_to_instant(viewport.clone(), 0.0, start as f32 * CELL);
                    })),
            );
        }

        col().key(key).w(CELL * COLUMNS as f32 + 20.0).child(header).child(grid).child(tabs)
    }
}

/// How the picker's card arrives in a popover, Notra's `bloom`: from 0.9 about the corner that
/// faces its trigger, 200 ms in and 120 ms out on the picker's own curve. It grows further and
/// leaves sooner than a menu, so it can take over from the row of reactions on the same trigger.
fn emoji_bloom(surface: El, side: rune::Side, align: rune::Align) -> El {
    let along = match align {
        rune::Align::Start => 0.0,
        rune::Align::Center => 0.5,
        rune::Align::End => 1.0,
    };
    let origin = match side {
        rune::Side::Top => Vec2::new(along, 1.0),
        rune::Side::Bottom => Vec2::new(along, 0.0),
        rune::Side::Left => Vec2::new(1.0, along),
        rune::Side::Right => Vec2::new(0.0, along),
    };
    surface
        .transition(Transition::scale_anchor(0.9, origin))
        .transition_motion(css(200.0, EMOJI_EASE), css(120.0, EMOJI_EASE))
}

/// The floating card a picker sits in.
fn picker_surface(t: &Theme, content: El) -> El {
    t.floating(col().radius(16.0)).clip_rounded(16.0).child(headless::dialog_focus_shield()).child(content)
}

/// An [`EmojiPicker`] in a popover that opens from a trigger.
#[must_use]
pub struct EmojiPickerPopover {
    picker: EmojiPicker,
    trigger: Option<El>,
    open: bool,
    placement: Placement,
    close: Option<TxHandler>,
}

impl EmojiPickerPopover {
    /// Wraps `picker`. Call [`EmojiPickerState::reset`] as you open it, so it opens empty with
    /// its search focused.
    pub fn new(picker: EmojiPicker) -> EmojiPickerPopover {
        EmojiPickerPopover { picker, trigger: None, open: false, placement: Placement::BottomStart, close: None }
    }

    /// The control that opens the picker, already built with its own press handler: a ghost
    /// icon button, say.
    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    /// Whether the picker shows. The app owns this.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Where the picker sits against its trigger: below, at its start, by default.
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Called on Escape and on a press outside. Set your open flag false there, and in the
    /// picker's `on_select` when a pick should close it.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.close = Some(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)));
        self
    }

    /// Returns the trigger and, while open, pushes the picker into `layer`.
    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let key = format!("{}-popover", self.picker.key);
        let (side, align) = self.placement.split();
        let open = self.open;
        let picker = self.picker;
        let theme = *t;
        let mut popover = headless::Popover::new(key)
            .open(open)
            .label("Emoji picker")
            .placement(self.placement)
            .gap(7.0)
            .content_with(move || emoji_bloom(picker_surface(&theme, picker.build(&theme)), side, align));
        if let Some(trigger) = self.trigger {
            popover = popover.trigger(trigger);
        }
        if let Some(close) = self.close {
            popover = popover.on_close_handler(close);
        }
        popover.build(layer)
    }
}

/// What a reactions popover shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmojiPickerStage {
    #[default]
    Closed,
    /// The pill of quick reactions.
    Pill,
    /// The full picker, with a back arrow that returns to the pill.
    Picker,
}

/// A pill of quick reactions that opens from a trigger. Its last button turns the pill into the
/// full picker.
#[must_use]
pub struct EmojiPickerReactions {
    key: String,
    reactions: Vec<(String, String)>,
    selected: Vec<String>,
    stage: EmojiPickerStage,
    state: EmojiPickerState,
    access: StateLens,
    trigger: Option<El>,
    placement: Placement,
    select: Option<EmojiHandler>,
    set_stage: Option<StageHandler>,
}

impl EmojiPickerReactions {
    /// A reactions popover keyed `key`, offering `reactions` as `(emoji, name)` pairs. `state`
    /// is the [`EmojiPickerState`] of the full picker behind the last button.
    pub fn new<S: 'static, E: Into<String>, N: Into<String>>(
        key: impl Into<String>,
        reactions: impl IntoIterator<Item = (E, N)>,
        state: &EmojiPickerState,
        access: impl for<'a> Fn(&'a mut S) -> &'a mut EmojiPickerState + 'static,
    ) -> EmojiPickerReactions {
        EmojiPickerReactions {
            key: key.into(),
            reactions: reactions.into_iter().map(|(e, n)| (e.into(), n.into())).collect(),
            selected: Vec::new(),
            stage: EmojiPickerStage::Closed,
            state: state.clone(),
            access: Rc::new(pin_lens(move |s| access(s.downcast::<S>()))),
            trigger: None,
            placement: Placement::Top,
            select: None,
            set_stage: None,
        }
    }

    /// The emoji the viewer already reacted with: they show as pressed.
    pub fn selected<I: Into<String>>(mut self, emoji: impl IntoIterator<Item = I>) -> Self {
        self.selected = emoji.into_iter().map(Into::into).collect();
        self
    }

    /// What shows: nothing, the pill or the full picker. The app owns this.
    pub fn stage(mut self, stage: EmojiPickerStage) -> Self {
        self.stage = stage;
        self
    }

    /// The control that opens the pill, already built with its own press handler.
    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    /// Where the pill sits against its trigger: above, centred, by default.
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    /// Called with the emoji of a pressed reaction, or one picked in the full picker. Toggle
    /// the viewer's reaction there.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.select = Some(Rc::new(move |s, emoji, _| f(s.downcast::<S>(), emoji)));
        self
    }

    /// Called when the popover wants another stage: the last button asks for the picker, its
    /// back arrow for the pill, and Escape or a press outside for closed. Store it.
    pub fn on_stage<S: 'static>(mut self, f: impl Fn(&mut S, EmojiPickerStage) + 'static) -> Self {
        self.set_stage = Some(Rc::new(move |s, stage, _| f(s.downcast::<S>(), stage)));
        self
    }

    /// Returns the trigger and, while open, pushes the pill or the picker into `layer`.
    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.c;
        let (side, align) = self.placement.split();
        let go = |stage: EmojiPickerStage| {
            self.set_stage.clone().map(|f| TxHandler::from_erased(move |s, tx| f(s, stage, tx)))
        };
        let surface = match self.stage {
            EmojiPickerStage::Closed => None,
            EmojiPickerStage::Pill => {
                let mut pill = t.floating(
                    row().key("reactions").role("group").label("Reactions").padding(3.0).gap(2.0).radius(17.0),
                );
                for (emoji, name) in &self.reactions {
                    let on = self.selected.iter().any(|s| s == emoji);
                    let mut b =
                        el().size(28.0, 28.0).center().radius(14.0).hover_fill(c.muted).focus_ring(2.0, 0.0, c.ring);
                    if on {
                        b = b.fill(c.muted).box_shadow(Shadow {
                            x: 0.0,
                            y: 0.0,
                            blur: 0.0,
                            spread: 1.0,
                            color: t.ink(0.2),
                            inset: true,
                        });
                    }
                    let mut toggle = headless::Toggle::new(on, b.child(glyph(emoji, 16.0))).label(name.clone());
                    if let Some(select) = &self.select {
                        let (select, emoji) = (Rc::clone(select), emoji.clone());
                        toggle = toggle.on_toggle_handler(TxHandler::from_erased(move |s, tx| select(s, &emoji, tx)));
                    }
                    pill = pill.child(toggle.build().key(format!("{}-reaction-{emoji}", self.key)));
                }
                let more = el()
                    .size(28.0, 28.0)
                    .center()
                    .radius(14.0)
                    .hover_fill(c.muted)
                    .focus_ring(2.0, 0.0, c.ring)
                    .child(icon(&icons::PLUS, 16.0).color(c.muted_foreground).a11y_hidden());
                let mut more = headless::Button::new(more).label("More emoji");
                if let Some(to_picker) = go(EmojiPickerStage::Picker) {
                    let access = Rc::clone(&self.access);
                    more = more.on_press(TxHandler::from_erased(move |mut s, tx| {
                        access(s.reborrow()).reset();
                        to_picker.call(s, tx);
                    }));
                }
                Some(pill.child(more.build().key(format!("{}-more", self.key))))
            }
            EmojiPickerStage::Picker => {
                let mut picker = EmojiPicker {
                    key: format!("{}-picker", self.key),
                    state: self.state,
                    access: self.access,
                    select: self.select,
                    back: None,
                };
                picker.back = go(EmojiPickerStage::Pill);
                Some(picker_surface(t, picker.build(t)))
            }
        };
        let mut popover = headless::Popover::new(format!("{}-popover", self.key))
            .open(surface.is_some())
            .label("Reactions")
            .placement(self.placement)
            .gap(8.0);
        if let Some(surface) = surface {
            // The row of reactions grows from its trigger like any popup; the full picker blooms.
            popover = popover.content(if self.stage == EmojiPickerStage::Picker {
                emoji_bloom(surface, side, align)
            } else {
                popup_motion(surface.transition(popup_transition(side, align)))
            });
        }
        if let Some(trigger) = self.trigger {
            popover = popover.trigger(trigger);
        }
        if let Some(close) = go(EmojiPickerStage::Closed) {
            popover = popover.on_close_handler(close);
        }
        popover.build(layer)
    }
}

/// A reaction under a message: an emoji and how many people chose it.
#[must_use]
pub struct EmojiPickerChip {
    emoji: String,
    count: u32,
    pressed: bool,
    press: Option<TxHandler>,
}

impl EmojiPickerChip {
    pub fn new(emoji: impl Into<String>, count: u32) -> EmojiPickerChip {
        EmojiPickerChip { emoji: emoji.into(), count, pressed: false, press: None }
    }

    /// The viewer is among those who reacted with this emoji.
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    /// Called when the chip is pressed. Toggle the viewer's reaction there.
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press = Some(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.c;
        let mut e = row().h(24.0).px(8.0).gap(4.0).center().radius(6.0).motion(t.motion.fast);
        e = if self.pressed {
            e.fill(c.muted).border(1.0, t.ink(0.2))
        } else {
            e.border(1.0, c.border).hover_fill(c.muted)
        };
        e = t
            .focus_ring(e)
            .child(glyph(&self.emoji, 12.0))
            .child(text(self.count.to_string()).font(crate::theme::tabular(t.ty.xs)).color(c.foreground).a11y_hidden());
        let name = emoji_picker_lookup(&self.emoji).map_or(self.emoji.as_str(), |i| i.name);
        let mut toggle = headless::Toggle::new(self.pressed, e).label(format!("{name}, {}", self.count));
        if let Some(press) = self.press {
            toggle = toggle.on_toggle_handler(press);
        }
        toggle.build()
    }
}

/// Where a `:shortcode` being typed sits in a field's text.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ShortcodeMatch {
    start: usize,
    end: usize,
    query: String,
}

fn is_code_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '+' | '-')
}

fn opens_code(before: &str) -> bool {
    before.chars().next_back().is_none_or(|c| c.is_whitespace() || matches!(c, '(' | '[' | '{'))
}

/// The `:query` that ends at `caret`, if the caret sits in one.
fn open_shortcode(text: &str, caret: usize) -> Option<ShortcodeMatch> {
    let head = text.get(..caret)?;
    let word = head.trim_end_matches(is_code_char);
    let before = word.strip_suffix(':')?;
    opens_code(before).then(|| ShortcodeMatch { start: before.len(), end: caret, query: head[word.len()..].to_owned() })
}

/// The finished `:code:` that ends at `caret`.
fn closed_shortcode(text: &str, caret: usize) -> Option<ShortcodeMatch> {
    let head = text.get(..caret)?.strip_suffix(':')?;
    let word = head.trim_end_matches(is_code_char);
    let before = word.strip_suffix(':')?;
    let query = &head[word.len()..];
    (!query.is_empty() && opens_code(before)).then(|| ShortcodeMatch {
        start: before.len(),
        end: caret,
        query: query.to_owned(),
    })
}

fn caret(edit: &TextEdit) -> Option<usize> {
    (edit.anchor == edit.focus).then_some(edit.focus)
}

fn replace(edit: &mut TextEdit, range: Range<usize>, with: &str) {
    edit.set_selection(range.start, range.end);
    edit.insert(with);
}

/// The highlight of a field's emoji suggestions, and the `:` they were dismissed at. The app
/// keeps one per field (`EmojiPickerSuggestState::default()`).
#[derive(Clone, Debug, Default)]
pub struct EmojiPickerSuggestState {
    active: Option<usize>,
    dismissed_at: Option<usize>,
}

type FieldLens = Rc<dyn for<'a> Fn(StateAccess<'a>) -> (&'a mut TextEdit, &'a mut EmojiPickerSuggestState)>;

fn pin_field<F: for<'a> Fn(StateAccess<'a>) -> (&'a mut TextEdit, &'a mut EmojiPickerSuggestState) + 'static>(
    f: F,
) -> F {
    f
}

/// `:shortcode:` suggestions for a text field. Typing `:` lists recent and popular emoji, letters
/// narrow the list, Return or Tab picks the highlighted one, and a finished `:tada:` turns into
/// 🎉 on the spot.
///
/// The list is one half; the field's handlers are the other. Call
/// [`EmojiPickerSuggestions::handle_key`] from the field's `on_key` and
/// [`EmojiPickerSuggestions::handle_change`] from its `on_change`.
#[must_use]
pub struct EmojiPickerSuggestions {
    key: String,
    anchor: String,
    edit: TextEdit,
    state: EmojiPickerSuggestState,
    access: FieldLens,
    recent: Vec<&'static str>,
    tone: u8,
    limit: usize,
}

impl EmojiPickerSuggestions {
    /// Suggestions keyed `key` for the field keyed `anchor`, over the field's `edit`. `access`
    /// says where the field's `TextEdit` and the suggestions' state live.
    pub fn new<S: 'static>(
        key: impl Into<String>,
        anchor: impl Into<String>,
        edit: &TextEdit,
        state: &EmojiPickerSuggestState,
        access: impl for<'a> Fn(&'a mut S) -> (&'a mut TextEdit, &'a mut EmojiPickerSuggestState) + 'static,
    ) -> EmojiPickerSuggestions {
        EmojiPickerSuggestions {
            key: key.into(),
            anchor: anchor.into(),
            edit: edit.clone(),
            state: state.clone(),
            access: Rc::new(pin_field(move |s| access(s.downcast::<S>()))),
            recent: Vec::new(),
            tone: 0,
            limit: 6,
        }
    }

    /// Takes the skin tone and the recently used emoji from a picker's state, so both agree.
    pub fn picker(mut self, picker: &EmojiPickerState) -> Self {
        self.recent = picker.recent.clone();
        self.tone = picker.tone;
        self
    }

    /// The most suggestions shown: 6 by default.
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = limit.max(1);
        self
    }

    fn results(text: &str, at: usize, recent: &[&'static str], limit: usize) -> Option<(ShortcodeMatch, Vec<usize>)> {
        let found = open_shortcode(text, at)?;
        let results: Vec<usize> = if found.query.is_empty() {
            let mut all: Vec<usize> = recent.iter().filter_map(|e| INDEX.by_emoji.get(e).copied()).collect();
            all.extend(POPULAR.iter().filter_map(|code| INDEX.by_shortcode.get(code).copied()));
            let mut seen = Vec::new();
            all.retain(|i| {
                !seen.contains(i) && {
                    seen.push(*i);
                    true
                }
            });
            all.truncate(limit);
            all
        } else {
            search_indices(&found.query, limit)
        };
        (!results.is_empty()).then_some((found, results))
    }

    fn apply(edit: &mut TextEdit, found: &ShortcodeMatch, index: usize, tone: u8) {
        let spacer = if edit.text[found.end..].chars().next().is_some_and(char::is_whitespace) { "" } else { " " };
        let emoji = INDEX.list[index].with_tone(tone);
        replace(edit, found.start..found.end, &format!("{emoji}{spacer}"));
    }

    /// Call from the field's `on_key`. While the list shows, Up and Down move its highlight,
    /// Return and Tab put the highlighted emoji in the field, and Escape hides the list. Returns
    /// true when it took the key. `picker` supplies the skin tone and learns the pick.
    pub fn handle_key(
        edit: &mut TextEdit,
        state: &mut EmojiPickerSuggestState,
        picker: &mut EmojiPickerState,
        ev: &KeyEvent,
    ) -> bool {
        if ev.mods != rune::Mods::default() {
            return false;
        }
        let Some(at) = caret(edit) else { return false };
        let Some((found, results)) = Self::results(&edit.text, at, &picker.recent, 6) else { return false };
        if state.dismissed_at == Some(found.start) {
            return false;
        }
        let n = results.len();
        let active = state.active.or((!found.query.is_empty()).then_some(0)).map(|i| i.min(n - 1));
        match ev.key {
            Key::Down => state.active = Some(active.map_or(0, |i| (i + 1) % n)),
            Key::Up => state.active = Some(active.map_or(n - 1, |i| (i + n - 1) % n)),
            Key::Enter | Key::Tab => {
                let Some(i) = active else { return false };
                Self::apply(edit, &found, results[i], picker.tone);
                picker.remember(INDEX.list[results[i]].emoji);
                state.active = None;
            }
            Key::Escape => state.dismissed_at = Some(found.start),
            _ => return false,
        }
        true
    }

    /// Call from the field's `on_change`. It turns a just-finished `:shortcode:` into its emoji
    /// and resets the list's highlight for the new query. Returns true when it replaced text.
    pub fn handle_change(
        edit: &mut TextEdit,
        state: &mut EmojiPickerSuggestState,
        picker: &mut EmojiPickerState,
    ) -> bool {
        state.active = None;
        let Some(at) = caret(edit) else { return false };
        match open_shortcode(&edit.text, at) {
            Some(found) if state.dismissed_at != Some(found.start) => {}
            Some(_) => {}
            None => state.dismissed_at = None,
        }
        let Some(found) = closed_shortcode(&edit.text, at) else { return false };
        let Some(item) = emoji_picker_find(&found.query) else { return false };
        replace(edit, found.start..found.end, item.with_tone(picker.tone));
        picker.remember(item.emoji);
        true
    }

    /// Pushes the list into `layer` while the caret sits in a `:shortcode` with matches.
    pub fn build(self, t: &Theme, layer: &mut Vec<El>) {
        let c = &t.c;
        if !self.edit.focused {
            return;
        }
        let Some(at) = caret(&self.edit) else { return };
        let Some((found, results)) = Self::results(&self.edit.text, at, &self.recent, self.limit) else { return };
        if self.state.dismissed_at == Some(found.start) {
            return;
        }
        let n = results.len();
        let active = self.state.active.or((!found.query.is_empty()).then_some(0)).map(|i| i.min(n - 1));
        let mut list = col()
            .key(format!("{}-list", self.key))
            .role("listbox")
            .label("Emoji suggestions")
            .w_full()
            .items_stretch()
            .padding(4.0);
        for (i, &index) in results.iter().enumerate() {
            let item = &INDEX.list[index];
            let on = active == Some(i);
            let code = item.shortcode(&found.query).unwrap_or(item.name);
            let mut visual = row()
                .w_full()
                .h(32.0)
                .px(8.0)
                .gap(10.0)
                .center_y()
                .child(glyph(item.with_tone(self.tone), 18.0))
                .child(text(format!(":{code}:")).font(t.ty.sm).color(c.popover_foreground).truncate().a11y_hidden());
            visual = t.corner(visual, POPUP_ROW_RADIUS).hover_fill(popup_highlight_fill(t, false));
            if on {
                visual = visual.fill(popup_highlight_fill(t, false));
                if t.dark && t.finish == Finish::Depth {
                    visual = visual.box_shadow(inset(1.0, 0.0, white(0.04)));
                }
            }
            let (access, found, tone) = (Rc::clone(&self.access), found.clone(), self.tone);
            list = list.child(
                headless::ListboxItem::new(item.emoji, item.name)
                    .visual(visual)
                    .build_virtual_option(i, n, on)
                    .key(format!("{}-option-{i}", self.key))
                    .preserve_focus_on_press(true)
                    .on_press(TxHandler::from_erased(move |s, _| {
                        let (edit, state) = access(s);
                        EmojiPickerSuggestions::apply(edit, &found, index, tone);
                        edit.focused = true;
                        state.active = None;
                    })),
            );
        }
        let surface = popup_surface(t, col().key(format!("{}-content", self.key)).w(256.0)).child(list);
        // Notra: `animate-in fade-in-0 zoom-in-[0.98] duration-100 ease-out`, and gone at once.
        layer.push(
            popup_anchor(surface, &self.anchor, Placement::TopStart, 7.0)
                .transition(Transition::scale(0.98))
                .transition_motion(css(100.0, ease::OUT), Anim::INSTANT),
        );
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, TextEdit, col};

    use super::{closed_shortcode, open_shortcode};
    use crate::{
        EmojiPicker, EmojiPickerReactions, EmojiPickerStage, EmojiPickerState, EmojiPickerSuggestState,
        EmojiPickerSuggestions, Textarea, Theme, emoji_picker_count, emoji_picker_find, emoji_picker_search,
    };

    #[test]
    fn the_table_loads_and_search_ranks_exact_shortcodes_first() {
        assert_eq!(emoji_picker_count(), 1870);
        assert_eq!(emoji_picker_find("tada").map(|e| e.emoji), Some("🎉"));
        assert_eq!(emoji_picker_search("fire", 3)[0].emoji, "🔥");
        assert!(emoji_picker_search("hand", 80).len() > 40, "keywords and names match too");
        assert_eq!(emoji_picker_find("wave").map(|e| e.with_tone(3)), Some("👋🏽"));
        assert!(emoji_picker_search("zzzz", 10).is_empty());
    }

    #[test]
    fn shortcodes_are_found_at_the_caret_only_after_a_boundary() {
        let m = open_shortcode("ship it :ta", 11).expect("a shortcode is open");
        assert_eq!((m.start, m.query.as_str()), (8, "ta"));
        assert!(open_shortcode("12:30", 5).is_none(), "a colon inside a word opens nothing");
        assert_eq!(closed_shortcode("(:tada:", 7).map(|m| m.query), Some("tada".to_owned()));
        assert!(closed_shortcode("::", 2).is_none());
    }

    #[derive(Default)]
    struct App {
        picker: EmojiPickerState,
        picked: Vec<String>,
        stage: EmojiPickerStage,
        reacted: Vec<String>,
        note: TextEdit,
        suggest: EmojiPickerSuggestState,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        let mut layer = Vec::new();
        let picker = EmojiPicker::new("emoji", &s.picker, |s: &mut App| &mut s.picker)
            .on_select(|s: &mut App, e| s.picked.push(e.to_owned()))
            .build(&t);
        let reactions =
            EmojiPickerReactions::new("react", [("❤️", "Heart"), ("🔥", "Fire")], &s.picker, |s: &mut App| {
                &mut s.picker
            })
            .selected(s.reacted.iter().cloned())
            .stage(s.stage)
            .trigger(
                crate::Button::new("React")
                    .on_press(|s: &mut App| s.stage = EmojiPickerStage::Pill)
                    .build(&t)
                    .key("react-open"),
            )
            .on_select(|s: &mut App, e| match s.reacted.iter().position(|r| r == e) {
                Some(i) => drop(s.reacted.remove(i)),
                None => s.reacted.push(e.to_owned()),
            })
            .on_stage(|s: &mut App, stage| s.stage = stage)
            .build(&t, &mut layer);
        let note = Textarea::new(&s.note)
            .label("Note")
            .on_edit(|s: &mut App| &mut s.note)
            .on_key(|s: &mut App, ev, _| {
                EmojiPickerSuggestions::handle_key(&mut s.note, &mut s.suggest, &mut s.picker, ev)
            })
            .on_change(|s: &mut App, _| {
                EmojiPickerSuggestions::handle_change(&mut s.note, &mut s.suggest, &mut s.picker);
            })
            .build(&t)
            .key("note");
        EmojiPickerSuggestions::new("suggest", "note", &s.note, &s.suggest, |s: &mut App| {
            (&mut s.note, &mut s.suggest)
        })
        .picker(&s.picker)
        .build(&t, &mut layer);
        crate::root(
            col().padding(20.0).gap(16.0).child(reactions).child(picker).child(col().w(320.0).child(note)),
            layer,
        )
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

    fn runtime() -> Runtime<App> {
        let mut rt = Runtime::new(App::default(), view, (480.0, 760.0), Env::new(false, 2.0));
        rt.frame(0.0);
        settle(&mut rt);
        rt
    }

    #[test]
    fn a_pressed_cell_is_picked_in_the_chosen_tone_and_remembered() {
        let mut rt = runtime();
        tap(&mut rt, "emoji-cell-😀");
        assert_eq!(rt.state.picked, ["😀"]);
        assert_eq!(rt.state.picker.recent(), ["😀"]);
        assert!(rt.find("emoji-cell-recent:😀").is_some(), "a recent section appears");

        tap(&mut rt, "emoji-tone");
        tap(&mut rt, "emoji-tone-4");
        assert_eq!(rt.state.picker.tone(), 4);
        tap(&mut rt, "emoji-search");
        rt.paste("wave");
        settle(&mut rt);
        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.picked.last().map(String::as_str), Some("👋🏾"), "Return picks the best match, toned");
    }

    #[test]
    fn arrows_move_the_highlight_and_tabs_jump_to_their_section() {
        let mut rt = runtime();
        tap(&mut rt, "emoji-search");
        press(&mut rt, Key::Down);
        press(&mut rt, Key::Right);
        press(&mut rt, Key::Down);
        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.picked, ["🙂"], "second row, second column of the first section");

        tap(&mut rt, "emoji-category-flags");
        assert!(rt.find("emoji-cell-🏁").is_some(), "the flags section scrolled into view");
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Search emoji") && tree.contains("Flags"), "search and tabs are named: {tree}");
    }

    #[test]
    fn the_reactions_pill_toggles_a_reaction_and_opens_the_full_picker() {
        let mut rt = runtime();
        tap(&mut rt, "react-open");
        tap(&mut rt, "react-reaction-🔥");
        assert_eq!(rt.state.reacted, ["🔥"]);
        tap(&mut rt, "react-more");
        assert_eq!(rt.state.stage, EmojiPickerStage::Picker);
        tap(&mut rt, "react-picker-back");
        assert_eq!(rt.state.stage, EmojiPickerStage::Pill);
        press(&mut rt, Key::Escape);
        assert_eq!(rt.state.stage, EmojiPickerStage::Closed);
    }

    #[test]
    fn a_shortcode_in_a_field_suggests_and_a_finished_one_converts() {
        let mut rt = runtime();
        tap(&mut rt, "note");
        rt.paste("Shipped :fi");
        settle(&mut rt);
        assert!(rt.find("suggest-option-0").is_some(), "the list shows for an open shortcode");
        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.note.text, "Shipped 🔥 ");
        assert!(rt.find("suggest-option-0").is_none());

        rt.paste(":tada:");
        settle(&mut rt);
        assert_eq!(rt.state.note.text, "Shipped 🔥 🎉", "a finished shortcode turns into its emoji");
    }

    /// The picker's own curve, `frame` 60 Hz frames into a `ms` tween.
    fn eased(ms: f32, frame: usize) -> f32 {
        super::EMOJI_EASE.eval(((frame as f32 / 60.0) / (ms / 1000.0)).min(1.0))
    }

    fn cell(rt: &Runtime<App>, emoji: &str) -> Option<([f32; 4], f32)> {
        rt.presented(&format!("emoji-cell-{emoji}"))
    }

    #[test]
    fn narrowing_the_search_glides_what_stays_and_fades_in_what_arrives() {
        let mut rt = runtime();
        tap(&mut rt, "emoji-search");
        rt.paste("grin");
        settle(&mut rt);
        // "grin" shows 😁 😄 😅 😆 😀 😃 😺 over 😸 🤩 😬; "grinn" moves 😁 down a row.
        let from = cell(&rt, "😺").expect("shown").0[0];
        rt.paste("n");
        let mut seen = Vec::new();
        for _ in 0..15 {
            rt.frame(1.0 / 60.0);
            seen.push((
                cell(&rt, "😺").expect("it stays in its row"),
                cell(&rt, "😸").expect("it arrives in the first row"),
            ));
        }
        let to = seen[14].0.0[0];
        assert!((from - to - 42.0).abs() < 0.01, "😺 moves one cell left: {from} to {to}");
        // Notra: `EMOJI_MOVE_ANIMATION`, 220 ms on cubic-bezier(0.2, 0, 0, 1).
        for frame in [1, 4, 8] {
            let x = seen[frame - 1].0.0[0];
            let want = from + (to - from) * eased(220.0, frame);
            assert!((x - want).abs() < 0.1, "glide at frame {frame}: {x}, expected {want}");
            assert_eq!(seen[frame - 1].0.1, 1.0, "a cell that stays never fades");
        }
        // 😸 lands on the spot 😺 left: `EMOJI_FADE_ANIMATION`, 140 ms, from 0.7 and 0.94.
        for frame in [1, 3, 6] {
            let (rect, opacity) = seen[frame - 1].1;
            let p = eased(140.0, frame);
            assert!((opacity - (0.7 + 0.3 * p)).abs() < 0.01, "swap at frame {frame}: {opacity}");
            assert!((rect[2] - 42.0 * (0.94 + 0.06 * p)).abs() < 0.05, "swap at frame {frame}: {rect:?}");
        }
        assert_eq!(seen[14].1.1, 1.0);
    }

    #[test]
    fn the_skin_tones_fan_out_from_the_hand_and_the_search_slides_away() {
        let mut rt = runtime();
        let (x, y) = rt.find("emoji-tone").expect("the skin tone button");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        let mut seen = Vec::new();
        for _ in 0..30 {
            rt.frame(1.0 / 60.0);
            let tone = |i: usize| rt.presented(&format!("emoji-tone-{i}")).map(|p| p.1);
            seen.push((rt.presented("search-pill/search-row").map(|p| p.1), tone(5), tone(0)));
        }
        // Notra: the search leaves in 100 ms; the tones follow 40 ms later, the one nearest the
        // hand first and the furthest 110 ms after it, each over 200 ms.
        let out = |frame: usize| 1.0 - crate::ease::OUT.eval(frame as f32 / 60.0 / 0.1);
        assert!(seen[0].0.is_some_and(|o| (o - out(1)).abs() < 0.01), "the search fades on 100 ms: {seen:?}");
        assert!(seen[2].0.is_none_or(|o| o < 0.05), "and is gone by 50 ms: {seen:?}");
        assert_eq!(seen[1].1, Some(0.0), "the nearest tone waits 40 ms: {seen:?}");
        assert!(seen[4].1.is_some_and(|o| o > 0.0), "and has started by 83 ms: {seen:?}");
        assert_eq!(seen[7].2, Some(0.0), "the furthest waits 150 ms: {seen:?}");
        assert!(seen[11].2.is_some_and(|o| o > 0.0), "and has started by 200 ms: {seen:?}");
        assert_eq!((seen[29].1, seen[29].2), (Some(1.0), Some(1.0)), "all shown: {seen:?}");
    }
}
