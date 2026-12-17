//! Dropdown Menu: a trigger and a menu on Notra's popup card, with icons, shortcuts, labels,
//! separators, checkbox and radio items, destructive and disabled items, and one level of submenu.
//!
//! The popup pieces at the top of this file (`popup_*`) are shared by every component that opens
//! a list on the popup card: Select here, and Combobox, Command and Emoji Picker elsewhere.

use std::rc::Rc;
use std::time::Duration;

use rune::{
    Align, Color, El, HasPopup, Icon, Key, KeyEvent, Mods, Side, Spring, SpringPair, StateAccess, Transition, Tx,
    TxHandler, Vec2, col, el, icon, row, spacer, text,
};
use rune_headless::{self as headless, Acts, Dismiss, FloatingPlacement, Placement, scrim_key, trigger_key};

use crate::icons;
use crate::theme::{Finish, Theme, black, css, ease, inset, medium, shadow, tabular, white};

/// The popup card's CSS radius (`--popup-radius`, 0.875rem).
pub(crate) const POPUP_RADIUS: f32 = 14.0;
/// The gap between a trigger and its popup.
pub(crate) const POPUP_GAP: f32 = 7.0;
/// A row's highlight is 30 points tall and rows sit 2 apart, so two highlighted rows never touch.
pub(crate) const POPUP_ROW_HEIGHT: f32 = 30.0;
/// The CSS radius of a row's highlight.
pub(crate) const POPUP_ROW_RADIUS: f32 = 10.0;
/// Where a label starts in a row that leaves room for an icon it doesn't have.
pub(crate) const POPUP_INSET: f32 = 34.0;

/// The popup card: a panel inside the shell's 2-point rim, with a soft drop shadow. Give it a
/// column of rows from [`popup_list`].
pub(crate) fn popup_surface(t: &Theme, e: El) -> El {
    let c = &t.c;
    // Later shadows paint under earlier ones, as in CSS: the shell rim over its hairline edge.
    let mut e = t.corner(e.fill(c.panel).border(1.0, c.panel_border), POPUP_RADIUS);
    e = e.box_shadow(shadow(0.0, 0.0, 2.0, c.shell)).box_shadow(shadow(0.0, 0.0, 3.0, c.shell_border));
    if t.finish == Finish::Depth {
        e = e.box_shadow(inset(1.0, 0.0, white(if t.dark { 0.06 } else { 0.8 })));
    }
    if t.dark {
        e.box_shadow(shadow(2.0, 4.0, 0.0, black(0.3))).box_shadow(shadow(16.0, 32.0, -8.0, black(0.6)))
    } else {
        e.box_shadow(shadow(1.0, 2.0, 0.0, black(0.05))).box_shadow(shadow(12.0, 32.0, -8.0, black(0.16)))
    }
}

/// The column rows, labels and separators sit in, with the card's inner padding.
pub(crate) fn popup_list() -> El {
    col().w_full().items_stretch().padding(6.0).gap(2.0)
}

/// An empty row: its height, padding, gap and corner. Add [`popup_row_icon`], [`popup_row_text`]
/// and trailing parts, then [`popup_highlight`] if it can be chosen.
pub(crate) fn popup_row(t: &Theme, inset: bool) -> El {
    let e = row().w_full().h(POPUP_ROW_HEIGHT).pl(if inset { POPUP_INSET } else { 10.0 }).pr(10.0).gap(8.0).center_y();
    t.corner(e, POPUP_ROW_RADIUS).hover_group()
}

/// A row's 16-point leading icon: muted, and the text colour while its row is highlighted.
pub(crate) fn popup_row_icon(t: &Theme, glyph: &'static Icon, destructive: bool) -> El {
    let e = icon(glyph, 16.0).key("icon").a11y_hidden();
    if destructive { e.color(t.c.destructive) } else { e.color(t.c.muted_foreground).group_color(t.c.foreground) }
}

/// A row's label.
pub(crate) fn popup_row_text(t: &Theme, label: impl Into<String>, destructive: bool) -> El {
    let ink = if destructive { t.c.destructive } else { t.c.popover_foreground };
    text(label.into()).key("label").font(t.ty.sm).color(ink).truncate().a11y_hidden()
}

/// The fill of a highlighted row.
pub(crate) fn popup_highlight_fill(t: &Theme, destructive: bool) -> Color {
    if destructive { t.c.destructive.alpha(0.1) } else { t.c.shell }
}

/// Makes `row` highlight under the pointer and the keyboard alike: the pointer moves focus to
/// the row it is over, so there is only ever one highlight, and it lands at once.
pub(crate) fn popup_highlight(t: &Theme, row: El, destructive: bool) -> El {
    row.focus_highlight(popup_highlight_fill(t, destructive)).no_focus_ring()
}

/// The check that marks a selected row, in a 16-point slot that keeps its place when hidden.
pub(crate) fn popup_check(t: &Theme, on: bool) -> El {
    icon(&icons::CHECK, 16.0).key("indicator").color(t.c.foreground).opacity(if on { 1.0 } else { 0.0 }).a11y_hidden()
}

/// A hairline between groups of rows. `margin` is the space it keeps from the card's sides
/// (6 in a menu, 8 in a select).
pub(crate) fn popup_separator(t: &Theme, margin: f32) -> El {
    el().h(1.0).mx(margin).my(3.0).fill(t.c.row_border).a11y_hidden()
}

/// A group's label: a small uppercase eyebrow.
pub(crate) fn popup_label(t: &Theme, label: &str, inset: bool) -> El {
    let font = medium(t.ty.xs2).lh(16.5).tracking(0.55);
    row()
        .pl(if inset { POPUP_INSET } else { 10.0 })
        .pr(10.0)
        .pt(7.0)
        .pb(3.0)
        .child(text(label.to_uppercase()).font(font).color(t.c.subtle_foreground).label(label.to_owned()))
}

/// A keycap for a row's shortcut.
pub(crate) fn popup_keycap(t: &Theme, keys: &str) -> El {
    let font = tabular(medium(t.ty.xs)).lh(12.0);
    let e = row()
        .key("shortcut")
        .h(20.0)
        .min_w(20.0)
        .px(6.0)
        .center()
        .fill(t.c.background)
        .border(1.0, t.c.border)
        .box_shadow(shadow(1.0, 2.0, 0.0, black(0.06)))
        .child(text(keys.to_owned()).font(font).color(t.c.muted_foreground))
        .a11y_hidden();
    t.corner(e, 6.0)
}

/// How a popup arrives and leaves: a fade with a slight scale from the edge that faces its
/// trigger. Give the element [`popup_motion`] too, which sets the timing. Reduce Motion leaves
/// only the fade.
pub(crate) fn popup_transition(side: Side, align: Align) -> Transition {
    let along = match align {
        Align::Start => 0.0,
        Align::Center => 0.5,
        Align::End => 1.0,
    };
    let origin = match side {
        Side::Top => Vec2::new(along, 1.0),
        Side::Bottom => Vec2::new(along, 0.0),
        Side::Left => Vec2::new(1.0, along),
        Side::Right => Vec2::new(0.0, along),
    };
    // The springs are what a caller without `popup_motion` falls back to.
    Transition::scale_anchor(0.97, origin).springs(SpringPair::new(Spring::new(0.15, 0.0), Spring::new(0.1, 0.0)))
}

/// The timing of [`popup_transition`], as Notra's popups have it: 150 ms in and 100 ms out, both
/// on the strong ease-out.
pub(crate) fn popup_motion(surface: El) -> El {
    surface.transition_motion(css(POPUP_ENTER_MS, ease::OUT), css(POPUP_EXIT_MS, ease::OUT))
}

/// A popup takes 150 ms to arrive.
pub(crate) const POPUP_ENTER_MS: f32 = 150.0;
/// A popup takes 100 ms to leave.
pub(crate) const POPUP_EXIT_MS: f32 = 100.0;

/// Places `surface` against the element keyed `anchor_key` and gives it [`popup_transition`]. It
/// flips to the other side when it doesn't fit and stays inside the window. Push the result
/// into the overlay layer.
pub(crate) fn popup_anchor(surface: El, anchor_key: &str, placement: Placement, gap: f32) -> El {
    let (side, align) = placement.split();
    popup_motion(
        FloatingPlacement::new(placement).gap(gap).apply(surface, anchor_key).transition(popup_transition(side, align)),
    )
    .instant_changes()
}

type IdHandler = Rc<dyn Fn(StateAccess<'_>, &str, &mut Tx)>;
type SubHandler = Rc<dyn Fn(StateAccess<'_>, Option<&str>, &mut Tx)>;

fn plain(ev: &KeyEvent) -> bool {
    ev.mods == Mods::default()
}

fn is_space(key: &Key) -> bool {
    matches!(key, Key::Text(t) if t == " ")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Check {
    None,
    Checkbox(bool),
    Radio(bool),
}

/// One row of a [`DropdownMenu`].
pub struct DropdownMenuItem {
    id: String,
    label: String,
    glyph: Option<&'static Icon>,
    shortcut: Option<String>,
    check: Check,
    destructive: bool,
    disabled: bool,
    inset: bool,
    keep_open: Option<bool>,
    sub: Option<Vec<DropdownMenuItem>>,
    acts: Acts,
}

impl DropdownMenuItem {
    /// A row with a stable `id` (what `on_choose` receives) and the text it shows.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> DropdownMenuItem {
        DropdownMenuItem {
            id: id.into(),
            label: label.into(),
            glyph: None,
            shortcut: None,
            check: Check::None,
            destructive: false,
            disabled: false,
            inset: false,
            keep_open: None,
            sub: None,
            acts: Acts::default(),
        }
    }

    /// An icon before the label.
    pub fn icon(mut self, glyph: &'static Icon) -> Self {
        self.glyph = Some(glyph);
        self
    }

    /// A keycap at the row's trailing edge, such as "⌘,". It is a hint: bind the key yourself.
    pub fn shortcut(mut self, keys: impl Into<String>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }

    /// A toggle: the row shows a check while `checked`, and choosing it leaves the menu open.
    pub fn checkbox(mut self, checked: bool) -> Self {
        self.check = Check::Checkbox(checked);
        self
    }

    /// One choice of several: the row shows a check while `selected`, and choosing it leaves the
    /// menu open.
    pub fn radio(mut self, selected: bool) -> Self {
        self.check = Check::Radio(selected);
        self
    }

    /// Draw the row in the destructive colour.
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Start the label where it would start after an icon, to line up with rows that have one.
    pub fn inset(mut self) -> Self {
        self.inset = true;
        self
    }

    /// Whether choosing this row leaves the menu open. Plain rows close it; checkbox and radio
    /// rows keep it open.
    pub fn keep_open(mut self, keep_open: bool) -> Self {
        self.keep_open = Some(keep_open);
        self
    }

    /// Rows that open beside this one. The menu shows them while its `open_sub` is this row's
    /// id; wire [`DropdownMenu::on_sub`] to keep that in state.
    pub fn submenu(mut self, items: impl IntoIterator<Item = DropdownMenuItem>) -> Self {
        self.sub = Some(items.into_iter().collect());
        self
    }

    /// Called when this row is chosen, before the menu's own `on_choose`.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.press(f);
        self
    }

    /// [`Self::on_select`] with the change's [`Tx`].
    pub fn on_select_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.press_tx(f);
        self
    }
}

enum Entry {
    Item(Box<DropdownMenuItem>),
    Label(String),
    Separator,
}

/// A menu that opens from a trigger. The app owns whether it is open:
///
/// ```
/// # use notra_ui::{Button, ButtonVariant, DropdownMenu, DropdownMenuItem, Theme};
/// # struct App { menu: bool }
/// # let (t, s, mut layer) = (Theme::notra(false), App { menu: true }, Vec::new());
/// let trigger = DropdownMenu::new("actions")
///     .trigger(Button::new("Actions").variant(ButtonVariant::Outline).build(&t))
///     .open(s.menu)
///     .item(DropdownMenuItem::new("rename", "Rename"))
///     .separator()
///     .item(DropdownMenuItem::new("delete", "Delete").destructive())
///     .on_toggle(|s: &mut App| s.menu = !s.menu)
///     .on_close(|s: &mut App| s.menu = false)
///     .on_choose(|_: &mut App, id: &str| println!("chose {id}"))
///     .build(&t, &mut layer);
/// ```
#[must_use]
pub struct DropdownMenu {
    key: String,
    label: Option<String>,
    trigger: Option<El>,
    open: bool,
    disabled: bool,
    entries: Vec<Entry>,
    width: Option<f32>,
    placement: Placement,
    open_sub: Option<String>,
    toggle: Option<TxHandler>,
    close: Option<TxHandler>,
    choose: Option<IdHandler>,
    sub: Option<SubHandler>,
}

impl DropdownMenu {
    /// A closed menu. Its parts are keyed from `key`: `{key}-trigger`, `{key}-content`,
    /// `{key}-item-{id}` and `{key}-sub`.
    pub fn new(key: impl Into<String>) -> DropdownMenu {
        DropdownMenu {
            key: key.into(),
            label: None,
            trigger: None,
            open: false,
            disabled: false,
            entries: Vec::new(),
            width: None,
            placement: Placement::BottomStart,
            open_sub: None,
            toggle: None,
            close: None,
            choose: None,
            sub: None,
        }
    }

    /// The menu's name for assistive technology.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The element that opens the menu, usually an outline [`Button`](crate::Button). The menu
    /// adds its own press handler and popup state to it.
    pub fn trigger(mut self, trigger: El) -> Self {
        self.trigger = Some(trigger);
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// A disabled menu's trigger ignores presses and the menu stays closed.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The popup's width. Without one it is as wide as its widest row, and at least 128 points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Where the popup opens against the trigger: below its start edge unless set. It flips
    /// when it doesn't fit.
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }

    pub fn item(mut self, item: DropdownMenuItem) -> Self {
        self.entries.push(Entry::Item(Box::new(item)));
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = DropdownMenuItem>) -> Self {
        self.entries.extend(items.into_iter().map(|i| Entry::Item(Box::new(i))));
        self
    }

    /// A small uppercase label above the rows that follow.
    pub fn group_label(mut self, label: impl Into<String>) -> Self {
        self.entries.push(Entry::Label(label.into()));
        self
    }

    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }

    /// The id of the row whose submenu is open.
    pub fn open_sub(mut self, id: Option<&str>) -> Self {
        self.open_sub = id.map(str::to_owned);
        self
    }

    /// Called when the trigger is pressed: flip your open state.
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.toggle = Some(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Called when the menu should close: Escape, a press outside, or a chosen row.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.close = Some(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Called with the id of a chosen row, after the row's own `on_select`.
    pub fn on_choose<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.choose = Some(Rc::new(move |s, id, _| f(s.downcast::<S>(), id)));
        self
    }

    /// [`Self::on_choose`] with the change's [`Tx`].
    pub fn on_choose_tx<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.choose = Some(Rc::new(move |s, id, tx| f(s.downcast::<S>(), id, tx)));
        self
    }

    /// Called when a submenu should open (`Some(id)` of its row) or close (`None`): store it and
    /// pass it back through [`Self::open_sub`]. Without it submenus never open.
    pub fn on_sub<S: 'static>(mut self, f: impl Fn(&mut S, Option<&str>) + 'static) -> Self {
        self.sub = Some(Rc::new(move |s, id, _| f(s.downcast::<S>(), id)));
        self
    }

    /// Returns the trigger and, while open, pushes the menu into `layer`.
    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let anchor_key = trigger_key(&self.key);
        let content_key = headless::content_key(&self.key);
        let menu_key = [self.key.as_str(), "-menu"].concat();
        let open = self.open && !self.disabled;

        let trigger = self.trigger.map(|trigger| {
            let trigger = trigger.expanded(open).has_popup(HasPopup::Menu).controls(menu_key.clone());
            match (&self.toggle, self.disabled) {
                (Some(toggle), false) => trigger.chain_on_press(toggle.clone()),
                _ => trigger,
            }
        });
        // The anchor hugs its trigger, so a parent that stretches its children doesn't move the menu.
        let anchor = headless::anchor_trigger(anchor_key.clone(), trigger).w_fit().h_fit();
        if !open {
            return anchor;
        }

        // Closing the menu closes its submenu with it.
        let close_all = {
            let (close, sub) = (self.close.clone(), self.sub.clone());
            TxHandler::from_erased(move |mut s, tx| {
                if let Some(sub) = &sub {
                    sub(s.reborrow(), None, tx);
                }
                if let Some(close) = &close {
                    close.call(s, tx);
                }
            })
        };
        let wiring = Wiring {
            key: self.key.clone(),
            choose: self.choose.clone(),
            sub: self.sub.clone(),
            close_all: close_all.clone(),
            has_sub: self.entries.iter().any(|e| matches!(e, Entry::Item(i) if i.sub.is_some())),
            open_sub: self.open_sub.clone(),
        };

        let mut frame = col().items_stretch();
        frame = match self.width {
            Some(w) => frame.w(w),
            None => frame.min_w(128.0),
        };
        let mut container = headless::Menu::new(&self.key).container(popup_list()).emit_orientation(false);
        if let Some(label) = &self.label {
            container = container.label(label.clone());
        }
        let mut list = container.build().key(menu_key);
        let mut sub_surface = None;
        for entry in self.entries {
            list = list.child(match entry {
                Entry::Label(l) => popup_label(t, &l, false),
                Entry::Separator => popup_separator(t, 6.0),
                Entry::Item(item) => {
                    let (row, sub) = wiring.row(t, *item, None);
                    sub_surface = sub_surface.or(sub);
                    row
                }
            });
        }
        frame = popup_surface(t, frame.child(list)).key(content_key).focus_return(&anchor_key);
        if let Some(label) = self.label {
            frame = frame.label(label);
        }
        // The submenu is a child of the menu, so the menu's focus trap and outside press cover both.
        if let Some(sub) = sub_surface {
            frame = frame.child(sub);
        }

        let surface = if self.close.is_some() || self.sub.is_some() {
            Dismiss::modal_handler(scrim_key(&self.key), close_all).mount_anchored(frame, &anchor_key, layer)
        } else {
            frame
        };
        layer.push(popup_anchor(surface, &anchor_key, self.placement, POPUP_GAP));
        anchor
    }
}

/// What every row of one menu needs to wire itself.
struct Wiring {
    key: String,
    choose: Option<IdHandler>,
    sub: Option<SubHandler>,
    close_all: TxHandler,
    has_sub: bool,
    open_sub: Option<String>,
}

impl Wiring {
    fn item_key(&self, id: &str) -> String {
        [self.key.as_str(), "-item-", id].concat()
    }

    /// Builds one row, and its submenu's surface when that is open. `parent` is the id of the
    /// row whose submenu this row sits in.
    fn row(&self, t: &Theme, item: DropdownMenuItem, parent: Option<&str>) -> (El, Option<El>) {
        let key = self.item_key(&item.id);
        let enabled = !item.disabled;
        let sub_open = item.sub.is_some() && self.open_sub.as_deref() == Some(item.id.as_str());

        let mut e = popup_row(t, item.inset && item.glyph.is_none());
        if let Some(g) = item.glyph {
            e = e.child(popup_row_icon(t, g, item.destructive));
        }
        e = e.child(popup_row_text(t, item.label.clone(), item.destructive)).child(spacer().a11y_hidden());
        if let Some(keys) = &item.shortcut {
            e = e.child(popup_keycap(t, keys));
        }
        match item.check {
            Check::Checkbox(on) | Check::Radio(on) => e = e.child(popup_check(t, on)),
            Check::None => {}
        }
        if item.sub.is_some() {
            e = e.pr(8.0).child(icon(&icons::CHEVRON_RIGHT, 16.0).key("chevron").color(t.c.foreground).a11y_hidden());
        }
        if !enabled {
            e = e.opacity(0.5);
        } else if sub_open {
            e = e.fill(popup_highlight_fill(t, false)).no_focus_ring();
        } else {
            e = popup_highlight(t, e, item.destructive);
        }

        let mut wired = headless::MenuItem::new(&item.id, &item.label).disabled(item.disabled).visual(e);
        wired = match item.check {
            Check::Checkbox(on) => wired.checked(on),
            Check::Radio(on) => wired.radio(on),
            Check::None => wired,
        };
        if let Some(keys) = &item.shortcut {
            wired = wired.shortcut(keys.clone());
        }
        if item.sub.is_some() {
            wired = wired.has_popup(HasPopup::Menu).expanded(sub_open);
        }
        let mut e = wired.build_menu_item(key.clone(), false);

        let mut surface = None;
        if let Some(children) = item.sub {
            if enabled && let Some(sub) = &self.sub {
                let first = children.iter().find(|c| !c.disabled).map(|c| self.item_key(&c.id));
                let open_it = {
                    let (sub, id) = (sub.clone(), item.id.clone());
                    move |s: StateAccess<'_>, tx: &mut Tx, focus: bool| {
                        sub(s, Some(&id), tx);
                        if focus && let Some(first) = &first {
                            tx.focus_when_shown(first.clone(), true);
                        }
                    }
                };
                let press = open_it.clone();
                e = e.on_press(TxHandler::from_erased(move |s, tx| press(s, tx, true)));
                let keys = open_it.clone();
                e = e.on_key_handler(rune::KeyHandler::from_erased(move |s, ev, tx| {
                    if !plain(ev) || !(ev.key == Key::Right || ev.key == Key::Enter || is_space(&ev.key)) {
                        return false;
                    }
                    keys(s, tx, true);
                    true
                }));
                if !sub_open {
                    // Base UI opens a submenu after the pointer has rested on its row for 100 ms.
                    e = e.hover_delays(Duration::from_millis(100), Duration::ZERO).on_hover_change_handler(
                        rune::BoolHandler::from_erased(move |s, inside, tx| {
                            if inside {
                                open_it(s, tx, false);
                            }
                        }),
                    );
                }
            }
            if sub_open {
                surface = Some(self.submenu(t, &item.id, &item.label, &key, children));
            }
        } else if enabled {
            let (acts, choose, close) = (item.acts, self.choose.clone(), self.close_all.clone());
            let closes = item.keep_open.map_or(item.check == Check::None, |keep| !keep);
            let id = item.id.clone();
            e = acts.apply(e, true).chain_on_press(TxHandler::from_erased(move |mut s, tx| {
                if let Some(choose) = &choose {
                    choose(s.reborrow(), &id, tx);
                }
                if closes {
                    close.call(s, tx);
                }
            }));
        }
        // Resting on another row of the main menu closes an open submenu.
        if parent.is_none()
            && self.has_sub
            && self.open_sub.is_some()
            && !sub_open
            && let Some(sub) = self.sub.clone()
        {
            e = e.hover_delays(Duration::from_millis(150), Duration::ZERO).on_hover_change_handler(
                rune::BoolHandler::from_erased(move |s, inside, tx| {
                    if inside {
                        sub(s, None, tx);
                    }
                }),
            );
        }
        (e, surface)
    }

    /// The submenu of the row keyed `row_key`: a second card beside it.
    fn submenu(&self, t: &Theme, id: &str, label: &str, row_key: &str, children: Vec<DropdownMenuItem>) -> El {
        let sub_key = [self.key.as_str(), "-sub"].concat();
        let mut list =
            headless::Menu::new(&sub_key).label(label).container(popup_list()).emit_orientation(false).build();
        for child in children {
            list = list.child(self.row(t, child, Some(id)).0);
        }
        // Left and Escape go back to the row that opened it.
        if let Some(sub) = self.sub.clone() {
            let back = row_key.to_owned();
            list = list.on_key_handler(rune::KeyHandler::from_erased(move |s, ev, tx| {
                if !plain(ev) || !(ev.key == Key::Left || ev.key == Key::Escape) {
                    return false;
                }
                sub(s, None, tx);
                tx.focus(back.clone(), true);
                true
            }));
        }
        let surface = popup_surface(t, col().min_w(160.0).items_stretch().child(list)).key(sub_key);
        // Notra opens it level with its row, 3 points up so the first rows line up.
        popup_anchor(surface, row_key, Placement::RightStart, 1.0).offset(0.0, -3.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Button, ButtonVariant};
    use rune::{Cx, Env, Runtime};

    #[derive(Default)]
    struct App {
        open: bool,
        sub: Option<String>,
        activity: bool,
        chosen: Vec<String>,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        let mut layer = Vec::new();
        let trigger = DropdownMenu::new("menu")
            .label("Workspace")
            .trigger(Button::new("Open menu").variant(ButtonVariant::Outline).build(&t).key("open"))
            .open(s.open)
            .open_sub(s.sub.as_deref())
            .width(224.0)
            .group_label("Workspace")
            .item(DropdownMenuItem::new("settings", "Settings").shortcut("⌘,"))
            .item(DropdownMenuItem::new("export", "Export").submenu([
                DropdownMenuItem::new("markdown", "Markdown"),
                DropdownMenuItem::new("pdf", "PDF").disabled(true),
            ]))
            .separator()
            .item(DropdownMenuItem::new("activity", "Show activity").checkbox(s.activity))
            .item(DropdownMenuItem::new("billing", "Billing").disabled(true))
            .on_toggle(|s: &mut App| s.open = !s.open)
            .on_close(|s: &mut App| s.open = false)
            .on_sub(|s: &mut App, id: Option<&str>| s.sub = id.map(str::to_owned))
            .on_choose(|s: &mut App, id: &str| {
                s.chosen.push(id.to_owned());
                if id == "activity" {
                    s.activity = !s.activity;
                }
            })
            .build(&t, &mut layer);
        crate::root(col().padding(24.0).child(trigger), layer)
    }

    fn runtime() -> Runtime<App> {
        let mut rt = Runtime::new(App::default(), view, (480.0, 420.0), Env::new(false, 2.0));
        rt.frame(0.0);
        rt
    }

    fn settle(rt: &mut Runtime<App>) {
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
    }

    fn tap(rt: &mut Runtime<App>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element keyed {key:?}"));
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(rt);
    }

    #[test]
    fn the_trigger_opens_the_menu_and_a_plain_row_chooses_and_closes() {
        let mut rt = runtime();
        assert!(rt.find("menu-content").is_none());
        tap(&mut rt, "open");
        assert!(rt.state.open);
        assert!(rt.find("menu-item-settings").is_some());
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Settings") && tree.contains("Show activity"), "rows are named: {tree}");

        tap(&mut rt, "menu-item-settings");
        assert_eq!(rt.state.chosen, ["settings"]);
        assert!(!rt.state.open, "a plain row closes the menu");
        assert!(rt.find("menu-content").is_none());
    }

    #[test]
    fn a_checkbox_row_toggles_and_keeps_the_menu_open_and_a_disabled_row_does_nothing() {
        let mut rt = runtime();
        tap(&mut rt, "open");
        tap(&mut rt, "menu-item-activity");
        assert!(rt.state.activity);
        assert!(rt.state.open);
        tap(&mut rt, "menu-item-billing");
        assert_eq!(rt.state.chosen, ["activity"]);
        assert!(rt.state.open);
    }

    #[test]
    fn a_press_outside_closes_the_menu() {
        let mut rt = runtime();
        tap(&mut rt, "open");
        rt.pointer_down(440.0, 400.0);
        rt.pointer_up(440.0, 400.0);
        settle(&mut rt);
        assert!(!rt.state.open);
    }

    fn key(rt: &mut Runtime<App>, key: Key) {
        rt.key(KeyEvent { key, mods: Mods::default() });
        settle(rt);
    }

    fn focused(rt: &Runtime<App>) -> Option<String> {
        rt.elements().into_iter().find(|e| e.focused).and_then(|e| e.key.clone())
    }

    #[test]
    fn arrows_move_between_rows_return_chooses_and_escape_closes() {
        let mut rt = runtime();
        tap(&mut rt, "open");
        assert_eq!(focused(&rt).as_deref(), Some("menu-item-settings"), "the menu opens on its first row");
        key(&mut rt, Key::Down);
        key(&mut rt, Key::Down);
        assert_eq!(focused(&rt).as_deref(), Some("menu-item-export"));
        key(&mut rt, Key::Up);
        key(&mut rt, Key::Enter);
        assert_eq!(rt.state.chosen, ["settings"], "Return chooses the focused row");
        assert!(!rt.state.open);
        assert_eq!(focused(&rt).as_deref(), Some("open"), "focus returns to the trigger");

        tap(&mut rt, "open");
        key(&mut rt, Key::Escape);
        assert!(!rt.state.open, "Escape closes the menu");
    }

    #[test]
    fn return_on_a_submenu_row_opens_it_with_focus_on_its_first_row() {
        let mut rt = runtime();
        tap(&mut rt, "open");
        rt.update(|_, tx| tx.focus("menu-item-export", true));
        settle(&mut rt);
        key(&mut rt, Key::Enter);
        assert_eq!(rt.state.sub.as_deref(), Some("export"));
        assert_eq!(focused(&rt).as_deref(), Some("menu-item-markdown"));
    }

    #[test]
    fn right_opens_a_submenu_from_the_keyboard_and_left_goes_back() {
        let mut rt = runtime();
        tap(&mut rt, "open");
        rt.update(|_, tx| tx.focus("menu-item-export", true));
        settle(&mut rt);
        key(&mut rt, Key::Right);
        assert_eq!(rt.state.sub.as_deref(), Some("export"));
        key(&mut rt, Key::Left);
        assert_eq!(rt.state.sub, None);
        assert!(rt.state.open, "Left closes only the submenu");
    }

    #[test]
    fn a_submenu_opens_from_its_row_and_its_rows_choose() {
        let mut rt = runtime();
        tap(&mut rt, "open");
        tap(&mut rt, "menu-item-export");
        assert_eq!(rt.state.sub.as_deref(), Some("export"));
        assert!(rt.state.open);
        assert!(rt.find("menu-sub").is_some());
        tap(&mut rt, "menu-item-markdown");
        assert_eq!(rt.state.chosen, ["markdown"]);
        assert!(!rt.state.open);
        assert_eq!(rt.state.sub, None, "closing the menu closes its submenu");
    }

    /// The opacity of the element keyed `key` on each of the next `frames` 60 Hz frames.
    fn fade(rt: &mut Runtime<App>, key: &str, frames: usize) -> Vec<f32> {
        (0..frames)
            .map(|_| {
                rt.frame(1.0 / 60.0);
                rt.presented(key).map_or(-1.0, |(_, opacity)| opacity)
            })
            .collect()
    }

    #[test]
    fn the_popup_fades_in_over_150_ms_and_out_over_100_on_the_strong_ease_out() {
        // Notra: `transition-[opacity,scale] duration-150 ease-[cubic-bezier(0.23,1,0.32,1)]`,
        // `data-ending-style:duration-100`.
        let at = |ms: f32, frame: usize| ease::OUT.eval(((frame as f32 / 60.0) / (ms / 1000.0)).min(1.0));
        let mut rt = runtime();
        rt.update(|s, _| s.open = true);
        let seen = fade(&mut rt, "menu-content", 12);
        for frame in [1, 3, 6] {
            assert!((seen[frame - 1] - at(150.0, frame)).abs() < 0.01, "enter frame {frame}: {seen:?}");
        }
        assert_eq!(seen[9], 1.0, "landed by 150 ms: {seen:?}");

        rt.update(|s, _| s.open = false);
        let seen = fade(&mut rt, "menu-content", 9);
        for frame in [1, 2, 4] {
            assert!((seen[frame - 1] - (1.0 - at(100.0, frame))).abs() < 0.01, "exit frame {frame}: {seen:?}");
        }
        assert_eq!(seen[7], -1.0, "gone by 100 ms: {seen:?}");
    }
}
