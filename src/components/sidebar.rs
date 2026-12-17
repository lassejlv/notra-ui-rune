//! Sidebar: the sidebar from the Notra dashboard. A workspace switcher, a search row, groups of
//! navigation items with sub-items and badges, and a user row, which collapses to an icon rail
//! and resizes from its edge.

use std::rc::Rc;

use rune::{
    Anim, Current, Cursor, Drag, El, Icon, Phase, ScrollSpec, Transition, Tx, TxHandler, col, el, icon, row, text,
};
use rune_headless::{self as headless, Acts};

use super::button::{Button, ButtonSize, ButtonVariant};
use super::dropdown_menu::DropdownMenu;
use super::kbd::Kbd;
use super::tooltip::{Tooltip, TooltipSide};
use crate::Placement;
use crate::icons;
use crate::theme::{Theme, black, css, ease, medium, semibold, shadow, tabular};

/// The width a sidebar starts at.
pub const SIDEBAR_WIDTH: f32 = 256.0;
/// The narrowest a sidebar resizes to.
pub const SIDEBAR_MIN_WIDTH: f32 = 240.0;
/// The widest a sidebar resizes to.
pub const SIDEBAR_MAX_WIDTH: f32 = 400.0;
/// The width of the collapsed icon rail.
pub const SIDEBAR_RAIL_WIDTH: f32 = 66.0;

/// The sidebar's own padding on every side.
const PAD: f32 = 8.0;
/// The space between that padding and a row: rows start 16 points in, in both states.
const INSET: f32 = 8.0;
const ITEM_HEIGHT: f32 = 32.0;
const ITEM_RADIUS: f32 = 6.0;
/// An item in the rail: a 16-point icon with 9 points either side.
const RAIL_ITEM: f32 = 34.0;

/// One navigation item of a [`Sidebar`], with optional sub-items.
pub struct SidebarItem {
    id: String,
    label: String,
    icon: Option<&'static Icon>,
    badge: Option<String>,
    children: Vec<SidebarItem>,
    open: Option<bool>,
    disabled: bool,
}

impl SidebarItem {
    /// An item with a stable `id` (what `on_select` receives) and the text it shows.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> SidebarItem {
        SidebarItem {
            id: id.into(),
            label: label.into(),
            icon: None,
            badge: None,
            children: Vec::new(),
            open: None,
            disabled: false,
        }
    }

    /// The icon before the label. It is all the rail shows, so give every top-level item one.
    pub fn icon(mut self, glyph: &'static Icon) -> Self {
        self.icon = Some(glyph);
        self
    }

    /// A small count or word at the item's trailing edge.
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// A sub-item, indented under this one beside a hairline.
    pub fn child(mut self, child: SidebarItem) -> Self {
        self.children.push(child);
        self
    }

    /// Whether the sub-items show. Without it they show while this item or one of them is the
    /// active one, as in Notra's dashboard, and fold away when another item takes over.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A run of items, optionally under a small label.
pub struct SidebarGroup {
    label: Option<String>,
    items: Vec<SidebarItem>,
    bottom: bool,
}

impl SidebarGroup {
    pub fn new() -> SidebarGroup {
        SidebarGroup { label: None, items: Vec::new(), bottom: false }
    }

    /// A small muted label above the items. The rail hides it.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn item(mut self, item: SidebarItem) -> Self {
        self.items.push(item);
        self
    }

    /// Push this group to the bottom of the sidebar, above the footer: settings, docs, help.
    pub fn bottom(mut self) -> Self {
        self.bottom = true;
        self
    }
}

impl Default for SidebarGroup {
    fn default() -> Self {
        SidebarGroup::new()
    }
}

/// Who or what a header or footer row stands for: a lettered tile, a name and a muted line.
pub struct SidebarIdentity {
    initial: String,
    name: String,
    detail: Option<String>,
}

impl SidebarIdentity {
    /// `name` with its first letter in the tile.
    pub fn new(name: impl Into<String>) -> SidebarIdentity {
        let name = name.into();
        let initial = name.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
        SidebarIdentity { initial, name, detail: None }
    }

    /// A muted line under the name: a domain, a plan, an email.
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// The letters in the tile, in place of the name's first letter.
    pub fn initial(mut self, initial: impl Into<String>) -> Self {
        self.initial = initial.into();
        self
    }
}

type Menu<'a> = Box<dyn FnOnce(DropdownMenu) -> DropdownMenu + 'a>;
type SelectWire = Rc<dyn Fn(&str) -> TxHandler>;
type ResizeWire = Box<dyn FnOnce(El, f32) -> El>;

/// The sidebar. The app owns its width, whether it is collapsed, the active item and which of
/// its menus are open.
///
/// ```
/// # use notra_ui::{Sidebar, SidebarGroup, SidebarIdentity, SidebarItem, Theme, icons};
/// # struct App { collapsed: bool, width: f32, page: String }
/// # let (t, mut layer) = (Theme::notra(false), Vec::new());
/// # let s = App { collapsed: false, width: 256.0, page: "home".into() };
/// let sidebar = Sidebar::new("nav")
///     .width(s.width)
///     .collapsed(s.collapsed)
///     .active(Some(&s.page))
///     .group(
///         SidebarGroup::new()
///             .item(SidebarItem::new("home", "Home").icon(&icons::HOUSE))
///             .item(SidebarItem::new("settings", "Settings").icon(&icons::SETTINGS)),
///     )
///     .on_select(|s: &mut App, id: &str| s.page = id.to_owned())
///     .on_collapse(|s: &mut App, collapsed| s.collapsed = collapsed)
///     .on_resize(|s: &mut App, width| s.width = width)
///     .build(&t, &mut layer);
/// ```
#[must_use]
pub struct Sidebar<'a> {
    key: String,
    width: f32,
    collapsed: bool,
    active: Option<String>,
    groups: Vec<SidebarGroup>,
    switcher: Option<(SidebarIdentity, Option<Menu<'a>>)>,
    user: Option<(SidebarIdentity, Option<Menu<'a>>)>,
    search: Option<(String, Option<String>)>,
    action: Option<(String, &'static Icon)>,
    select: Option<SelectWire>,
    collapse: Option<TxHandler>,
    search_press: Option<TxHandler>,
    action_press: Option<TxHandler>,
    resize: Option<ResizeWire>,
}

impl<'a> Sidebar<'a> {
    /// A sidebar whose parts are keyed from `key`: `{key}-item-{id}`, `{key}-collapse`,
    /// `{key}-search`, `{key}-action`, `{key}-resize`, and the menus `{key}-switcher` and
    /// `{key}-user`.
    pub fn new(key: impl Into<String>) -> Sidebar<'a> {
        Sidebar {
            key: key.into(),
            width: SIDEBAR_WIDTH,
            collapsed: false,
            active: None,
            groups: Vec::new(),
            switcher: None,
            user: None,
            search: None,
            action: None,
            select: None,
            collapse: None,
            search_press: None,
            action_press: None,
            resize: None,
        }
    }

    /// The expanded width in points, between [`SIDEBAR_MIN_WIDTH`] and [`SIDEBAR_MAX_WIDTH`].
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.clamp(SIDEBAR_MIN_WIDTH, SIDEBAR_MAX_WIDTH);
        self
    }

    /// Show only the icon rail. Items show their label in a tooltip there.
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// The id of the item for the page that shows.
    pub fn active(mut self, id: Option<&str>) -> Self {
        self.active = id.map(str::to_owned);
        self
    }

    pub fn group(mut self, group: SidebarGroup) -> Self {
        self.groups.push(group);
        self
    }

    /// The header row: what workspace this is. Without a menu it is plain.
    pub fn switcher(mut self, identity: SidebarIdentity) -> Self {
        self.switcher = Some((identity, None));
        self
    }

    /// The header row as the trigger of a menu, to switch workspace. `menu` receives a
    /// [`DropdownMenu`] with the trigger set: add `open`, the items and the handlers.
    pub fn switcher_menu(
        mut self,
        identity: SidebarIdentity,
        menu: impl FnOnce(DropdownMenu) -> DropdownMenu + 'a,
    ) -> Self {
        self.switcher = Some((identity, Some(Box::new(menu))));
        self
    }

    /// The footer row: who is signed in.
    pub fn user(mut self, identity: SidebarIdentity) -> Self {
        self.user = Some((identity, None));
        self
    }

    /// The footer row as the trigger of a menu: settings, billing, log out. `menu` receives a
    /// [`DropdownMenu`] with the trigger set: add `open`, the items and the handlers.
    pub fn user_menu(
        mut self,
        identity: SidebarIdentity,
        menu: impl FnOnce(DropdownMenu) -> DropdownMenu + 'a,
    ) -> Self {
        self.user = Some((identity, Some(Box::new(menu))));
        self
    }

    /// A search row under the header, with the keycap of the shortcut that opens search. It is
    /// a button, not a field: open a command palette from [`Sidebar::on_search`].
    pub fn search(mut self, placeholder: impl Into<String>, keys: Option<&str>) -> Self {
        self.search = Some((placeholder.into(), keys.map(str::to_owned)));
        self
    }

    /// One outlined button above the footer, such as "Ask agent".
    pub fn action(mut self, label: impl Into<String>, glyph: &'static Icon) -> Self {
        self.action = Some((label.into(), glyph));
        self
    }

    /// Called with the id of a pressed item or sub-item.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        let f = Rc::new(f);
        self.select = Some(Rc::new(move |id: &str| {
            let (f, id) = (f.clone(), id.to_owned());
            TxHandler::new(move |s: &mut S, tx: &mut Tx| {
                // Sub-items fold and unfold on Notra's 200 ms curve.
                tx.motion_curve(sidebar_disclosure_motion());
                f(s, &id)
            })
        }));
        self
    }

    /// Shows the collapse button in the header. Called with whether the sidebar should now be
    /// collapsed. Bind ⌘B or Ctrl B to the same change yourself, and call
    /// `tx.motion_curve(sidebar_collapse_motion())` there so it moves as the button's press does.
    pub fn on_collapse<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        let next = !self.collapsed;
        self.collapse = Some(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            tx.motion_curve(sidebar_collapse_motion());
            f(s, next)
        }));
        self
    }

    /// Lets the trailing edge be dragged. Called with the new width while it moves. Call it
    /// after [`Sidebar::width`].
    pub fn on_resize<S: 'static>(mut self, f: impl Fn(&mut S, f32) + 'static) -> Self {
        self.resize = Some(Box::new(move |handle: El, width: f32| {
            handle.on_drag(move |s: &mut S, drag: &mut Drag, tx: &mut Tx| {
                if drag.phase == Phase::Down {
                    // Remember the width the gesture started from.
                    drag.data = width;
                    return;
                }
                tx.instant();
                f(s, (drag.data + drag.dx).clamp(SIDEBAR_MIN_WIDTH, SIDEBAR_MAX_WIDTH));
            })
        }));
        self
    }

    /// Called when the search row is pressed.
    pub fn on_search<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.search_press = Some(TxHandler::new(f));
        self
    }

    /// Called when the action button is pressed.
    pub fn on_action<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.action_press = Some(TxHandler::new(f));
        self
    }

    fn press(e: El, label: &str, handler: Option<TxHandler>, disabled: bool) -> El {
        let mut acts = Acts::new();
        if let Some(handler) = handler {
            acts.press_handler(handler);
        }
        headless::Button::new(e).label(label).disabled(disabled).with_acts(acts).build()
    }

    /// A row's surface: hover and active fills, the focus ring, the corner.
    fn surface(t: &Theme, e: El, active: bool) -> El {
        let c = &t.c;
        // Notra's menu buttons have no colour transition: hover and the active fill cut.
        let e = e
            .radius(ITEM_RADIUS)
            .hover_fill(c.sidebar_accent)
            .hover_motion(Anim::INSTANT, Anim::INSTANT)
            .motion(rune::Spring::NONE);
        let e = if active { e.fill(c.sidebar_accent) } else { e };
        e.focus_ring(2.0, -2.0, c.ring)
    }

    /// The lettered tile of a header or footer row.
    fn tile(t: &Theme, identity: &SidebarIdentity, size: f32, ring: bool) -> El {
        let c = &t.c;
        let font = if ring { t.ty.sm } else { semibold(t.ty.xs) };
        let ink = if ring { c.muted_foreground } else { c.sidebar_foreground };
        let e = el().size(size, size).center().radius(8.0).fill(c.muted);
        let e = if ring { e.border(1.0, c.border) } else { e };
        e.child(text(identity.initial.clone()).font(font).color(ink).a11y_hidden())
    }

    /// The width of a row inside the sidebar: the rail's square when collapsed.
    fn row_width(&self) -> f32 {
        if self.collapsed { RAIL_ITEM } else { self.width - 2.0 * PAD - 2.0 * INSET }
    }

    fn item(&self, t: &Theme, item: &SidebarItem, layer: &mut Vec<El>) -> El {
        let c = &t.c;
        let collapsed = self.collapsed;
        let w = self.row_width();
        let key = format!("{}-item-{}", self.key, item.id);
        let active = self.active.as_deref() == Some(item.id.as_str());
        let holds_active = item.children.iter().any(|ch| self.active.as_deref() == Some(ch.id.as_str()));
        let handler = self.select.as_ref().filter(|_| !item.disabled).map(|wire| wire(&item.id));
        let ink = c.sidebar_foreground;

        // One row in both states: the icon keeps its place while the row narrows to the rail's
        // square and the label fades out of it.
        let font = if active || holds_active { medium(t.ty.sm) } else { t.ty.sm };
        let mut line =
            row().w(w).h(ITEM_HEIGHT).pl(8.0).pr(if collapsed { 10.0 } else { 8.0 }).gap(8.0).center_y().clip_x();
        if let Some(glyph) = item.icon.or(collapsed.then_some(&icons::CIRCLE)) {
            line = line.child(icon(glyph, 16.0).key("icon").color(ink).a11y_hidden());
        }
        line = line.child(leaving(
            fitted(text(item.label.clone()).key("label").font(font).color(ink).a11y_hidden(), collapsed),
            collapsed,
        ));
        if let Some(badge) = &item.badge {
            line = line.child(leaving(
                text(badge.clone()).key("badge").font(tabular(medium(t.ty.xs))).color(c.muted_foreground).a11y_hidden(),
                collapsed,
            ));
        }
        let line = Sidebar::surface(t, line, active || (collapsed && holds_active));
        let mut line = Sidebar::press(line, &item.label, handler, item.disabled).key(key.clone());
        if active {
            line = line.current(Current::Page);
        }
        if item.disabled {
            line = line.opacity(0.5);
        }
        // The rail has no labels, so each item says its name on hover and focus. Expanded, the
        // same wrapper stays and its tooltip is never mounted.
        let mut unused = Vec::new();
        let line = Tooltip::new(format!("{key}-tip"), item.label.clone())
            .side(TooltipSide::Right)
            .describe_trigger(false)
            .trigger(line)
            .build(t, if collapsed { layer } else { &mut unused });
        if item.children.is_empty() {
            return line;
        }

        // Sub-items hang off a hairline under the parent's icon. They show while this item or
        // one of them is active and fold away otherwise, and always in the rail.
        let open = !collapsed && item.open.unwrap_or(active || holds_active);
        let mut sub =
            col().ml(15.0).pl(9.0).pr(3.0).py(2.0).gap(4.0).border_sides([0.0, 0.0, 0.0, 1.0], c.sidebar_border);
        for child in &item.children {
            let on = self.active.as_deref() == Some(child.id.as_str());
            let handler = self.select.as_ref().filter(|_| !child.disabled).map(|wire| wire(&child.id));
            let mut e = row().w_full().h(28.0).px(8.0).gap(8.0).center_y().child(
                text(child.label.clone()).font(t.ty.sm).color(ink).truncate().grow(1.0).min_w(0.0).a11y_hidden(),
            );
            if let Some(badge) = &child.badge {
                e = e.child(text(badge.clone()).font(tabular(medium(t.ty.xs))).color(c.muted_foreground).a11y_hidden());
            }
            let e = Sidebar::surface(t, e, on);
            let mut e =
                Sidebar::press(e, &child.label, handler, child.disabled).key(format!("{}-item-{}", self.key, child.id));
            if on {
                e = e.current(Current::Page);
            }
            if child.disabled {
                e = e.opacity(0.5);
            }
            sub = sub.child(e);
        }
        // Notra: `transition-[height,opacity] duration-200` on the panel. Its height follows the
        // change's curve; the fade is its own.
        let mut panel = col()
            .key(format!("{key}-sub"))
            .w(self.width - 2.0 * PAD - 2.0 * INSET)
            .clip_soft(0.0)
            .opacity(if open { 1.0 } else { 0.0 })
            .opacity_motion(sidebar_disclosure_motion())
            .child(sub);
        if !open {
            panel = panel.h(0.0).inert().a11y_hidden();
        }
        col().key(format!("{key}-branch")).w(w).clip_x().child(line).child(panel)
    }

    fn group_el(&self, t: &Theme, group: &SidebarGroup, index: usize, layer: &mut Vec<El>) -> El {
        let collapsed = self.collapsed;
        let mut e = col().key(format!("{}-group-{index}", self.key)).w_full().px(INSET).gap(4.0).role("group");
        if let Some(label) = &group.label {
            e = e.label(label.clone());
            // The label folds up and fades as the sidebar collapses (Notra: `-mt-8 opacity-0`
            // on the sidebar's own 300 ms curve).
            let mut slot = col()
                .key("group-label")
                .clip_soft(0.0)
                .opacity(if collapsed { 0.0 } else { 1.0 })
                .opacity_motion(sidebar_collapse_motion())
                .child(
                    text(label.clone())
                        .font(medium(t.ty.xs))
                        .color(t.c.muted_foreground)
                        .px(8.0)
                        .pt(4.0)
                        .pb(2.0)
                        .a11y_hidden(),
                );
            if collapsed {
                // No height, and no gap after it.
                slot = slot.h(0.0).mb(-4.0);
            }
            e = e.child(slot);
        }
        for item in &group.items {
            e = e.child(self.item(t, item, layer));
        }
        e
    }

    /// A header or footer row: tile, name and detail, as a menu's trigger when it has one.
    fn identity_row(
        &self,
        t: &Theme,
        slot: (SidebarIdentity, Option<Menu<'a>>),
        footer: bool,
        width: f32,
        layer: &mut Vec<El>,
    ) -> El {
        let c = &t.c;
        let collapsed = self.collapsed;
        let (identity, menu) = slot;
        let part = if footer { "user" } else { "switcher" };
        let tile_size = if footer { 32.0 } else { 28.0 };
        let tile = Sidebar::tile(t, &identity, tile_size, footer).key("tile");
        // The tile sits centred in the rail's square and slides to the row's padding as it opens.
        let lead = if collapsed {
            (RAIL_ITEM - tile_size) / 2.0
        } else if footer {
            8.0
        } else {
            6.0
        };
        let mut names = col().key("names");
        names = if collapsed { names } else { names.grow(1.0).min_w(0.0) };
        let line = |e: El| if collapsed { e } else { e.truncate() };
        names = names
            .child(line(text(identity.name.clone()).font(medium(t.ty.sm)).color(c.sidebar_foreground).a11y_hidden()));
        if let Some(detail) = &identity.detail {
            names = names.child(line(text(detail.clone()).font(t.ty.xs).color(c.muted_foreground).a11y_hidden()));
        }
        let mut e =
            row().w(width).h(48.0).pl(lead).gap(8.0).center_y().clip_x().child(tile).child(leaving(names, collapsed));
        if menu.is_some() && !footer {
            e = e.child(leaving(
                icon(&icons::CHEVRONS_UP_DOWN, 16.0).key("chevrons").color(c.muted_foreground).mr(6.0).a11y_hidden(),
                collapsed,
            ));
        }
        let label = match &identity.detail {
            Some(detail) => format!("{}, {detail}", identity.name),
            None => identity.name.clone(),
        };
        let Some(menu) = menu else {
            return e.role("group").label(label).key(format!("{}-{part}", self.key));
        };
        e = Sidebar::surface(t, e, false);
        let trigger = headless::Button::new(e).label(label).build();
        let placement = match (collapsed, footer) {
            (true, true) => Placement::RightEnd,
            (true, false) => Placement::RightStart,
            (false, true) => Placement::TopStart,
            (false, false) => Placement::BottomStart,
        };
        menu(DropdownMenu::new(format!("{}-{part}", self.key)).trigger(trigger).placement(placement).width(224.0))
            .build(t, layer)
    }

    /// Returns the sidebar and pushes what it opens (menus, rail tooltips) into `layer`. Give
    /// it a parent with a bounded height; it fills it.
    ///
    /// Collapsing and expanding keep every row in place and animate it, as Notra's does: the
    /// width over 300 ms on `cubic-bezier(0.22, 1, 0.36, 1)`, labels fading out in 150 ms with a
    /// 2 point slip, group labels and sub-items folding away. The collapse button and the item
    /// handlers set that curve for their own changes; see [`sidebar_collapse_motion`].
    pub fn build(mut self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.c;
        let collapsed = self.collapsed;
        let width = if collapsed { SIDEBAR_RAIL_WIDTH } else { self.width };
        let w = self.row_width();

        // Header: the switcher with the collapse button beside it (below it in the rail), then
        // search. The button is one element that travels between the two places.
        let toggle = self.collapse.take().map(|handler| {
            Button::icon_only(&icons::PANEL_LEFT, if collapsed { "Expand sidebar" } else { "Collapse sidebar" })
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .corner_radius(9.0)
                .build_with(t, Some(handler))
                .key(format!("{}-collapse", self.key))
        });
        let has_toggle = toggle.is_some();
        let mut header = col().key("header").w_full().px(INSET).gap(12.0);
        let switcher = self.switcher.take().map(|slot| {
            let room = if has_toggle && !collapsed { w - 32.0 } else { w };
            self.identity_row(t, slot, false, room, layer)
        });
        if switcher.is_some() || has_toggle {
            let has_switcher = switcher.is_some();
            let mut top = el().key("top").w(w).h(if collapsed && has_switcher && has_toggle { 80.0 } else { 48.0 });
            if let Some(switcher) = switcher {
                top = top.child(el().absolute(0.0, 0.0).child(switcher));
            }
            if let Some(toggle) = toggle {
                let (x, y) = if collapsed { (3.0, if has_switcher { 52.0 } else { 10.0 }) } else { (w - 28.0, 10.0) };
                top = top.child(el().key("toggle-slot").absolute(x, y).child(toggle));
            }
            header = header.child(top);
        }
        if let Some((placeholder, keys)) = self.search.take() {
            let handler = self.search_press.take();
            // One row: a bordered field shape that becomes a plain icon button in the rail.
            let mut e = row()
                .w(w)
                .h(if collapsed { ITEM_HEIGHT } else { 36.0 })
                .pl(9.0)
                .pr(10.0)
                .gap(8.0)
                .center_y()
                .radius(8.0)
                .border(1.0, if collapsed { rune::Color::TRANSPARENT } else { c.border })
                .hover_fill(c.sidebar_accent)
                .focus_ring(2.0, -2.0, c.ring)
                .clip_x()
                .motion(t.motion.fast)
                .child(
                    icon(&icons::SEARCH, 16.0)
                        .color(if collapsed { c.sidebar_foreground } else { c.muted_foreground })
                        .a11y_hidden(),
                )
                .child(leaving(
                    fitted(text(placeholder.clone()).font(t.ty.sm).color(c.muted_foreground).a11y_hidden(), collapsed),
                    collapsed,
                ));
            if let Some(keys) = &keys {
                e = e.child(leaving(Kbd::new(keys.clone()).build(t).a11y_hidden(), collapsed));
            }
            let label = placeholder.trim_end_matches(['…', '.']).to_owned();
            header = header.child(Sidebar::press(e, &label, handler, false).key(format!("{}-search", self.key)));
        }

        // Content: the groups, with the bottom ones pushed down.
        let groups = std::mem::take(&mut self.groups);
        let mut top = col().w_full().gap(16.0);
        let mut bottom = col().key("bottom").w_full().gap(16.0);
        let mut has_bottom = false;
        for (index, group) in groups.iter().enumerate() {
            let e = self.group_el(t, group, index, layer);
            if group.bottom {
                has_bottom = true;
                bottom = bottom.child(e);
            } else {
                top = top.child(e);
            }
        }
        let nav = col()
            .key("content")
            .role("navigation")
            .label("Sidebar")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .pt(8.0)
            .scroll(ScrollSpec { stick_bottom: false })
            .child(top);

        let mut root = col()
            .key(self.key.clone())
            .w(width)
            .h_full()
            .padding(PAD)
            .gap(12.0)
            .fill(c.sidebar)
            .clip_x()
            // What moves when nothing set the change's curve (a shortcut the app bound).
            .motion(rune::Spring::new(0.3, 0.0));
        root = root.child(header).child(nav);
        if has_bottom {
            root = root.child(bottom);
        }
        if let Some((label, glyph)) = self.action.take() {
            let handler = self.action_press.take();
            let mut e = row()
                .w(if collapsed { ITEM_HEIGHT } else { w })
                .h(ITEM_HEIGHT)
                .center()
                .gap(6.0)
                .radius(8.0)
                .fill(c.background)
                .border(1.0, c.border)
                .clip_x();
            e = e
                .hover_fill(c.sidebar_accent)
                .focus_ring(2.0, -2.0, c.ring)
                .child(icon(glyph, 16.0).key("icon").color(c.sidebar_foreground).a11y_hidden());
            if !collapsed {
                // The label leaves the row, so the icon can slide to the middle of the square.
                e = e.child(
                    text(label.clone())
                        .key("label")
                        .font(medium(t.ty.sm))
                        .color(c.sidebar_foreground)
                        .transition(Transition::opacity())
                        .transition_motion(label_motion(), label_motion())
                        .a11y_hidden(),
                );
            }
            let e = Sidebar::press(e, &label, handler, false).key(format!("{}-action", self.key));
            root = root.child(row().key("action-slot").w_full().px(INSET).child(e));
        }
        if let Some(slot) = self.user.take() {
            let e = self.identity_row(t, slot, true, w, layer);
            root = root.child(row().key("user-slot").w_full().px(INSET).child(e));
        }

        if let Some(wire) = self.resize.take().filter(|_| !collapsed) {
            // A 2-point line at the edge that shows under the pointer and while dragging.
            let line = el().w(2.0).h_full().radius(1.0).group_fill(c.sidebar_border);
            let handle = row()
                .key(format!("{}-resize", self.key))
                .role("separator")
                .label("Resize sidebar")
                .pin(None, Some(PAD), Some(0.0), Some(PAD))
                .w(8.0)
                .justify_center()
                .cursor(Cursor::ResizeColumn)
                .hover_group_pointer()
                .child(line);
            root = root.child(wire(handle, self.width));
        }
        root
    }
}

/// The curve the sidebar collapses and expands on: Notra's `--sidebar-duration` (300 ms) and
/// `--sidebar-ease` (`cubic-bezier(0.22, 1, 0.36, 1)`). The collapse button sets it for its own
/// press. Set it yourself where you change `collapsed` from somewhere else, such as a ⌘B
/// handler: `tx.motion_curve(sidebar_collapse_motion())`.
pub fn sidebar_collapse_motion() -> Anim {
    css(300.0, ease::OUT_EXPO)
}

/// The curve sub-items fold and unfold on when the active item changes: 200 ms on the sidebar's
/// ease. Item presses set it for their own change.
pub fn sidebar_disclosure_motion() -> Anim {
    css(200.0, ease::OUT_EXPO)
}

/// Labels fade on this as the sidebar collapses: 150 ms on the sidebar's ease.
fn label_motion() -> Anim {
    css(150.0, ease::OUT_EXPO)
}

/// A row's text: it takes the room left and truncates while expanded. In the rail it keeps its
/// own width instead, so the narrowing row clips it as it fades rather than squeezing it to "…".
fn fitted(e: El, collapsed: bool) -> El {
    if collapsed { e } else { e.truncate().grow(1.0).min_w(0.0) }
}

/// Text that leaves when the sidebar collapses to its rail: it fades and slips 2 points along,
/// and comes back the same way (Notra's `transition-[opacity,translate] duration-150`).
fn leaving(e: El, collapsed: bool) -> El {
    e.opacity(if collapsed { 0.0 } else { 1.0 })
        .offset(if collapsed { 2.0 } else { 0.0 }, 0.0)
        .opacity_motion(label_motion())
        .offset_motion(label_motion())
}

/// The content area beside a sidebar: a card on the sidebar's colour with 8 points around it,
/// none on the sidebar's side. Put the page in it.
pub fn sidebar_inset(t: &Theme) -> El {
    let c = &t.c;
    let e =
        col().grow(1.0).min_w(0.0).self_stretch().radius(12.0).fill(c.background).border(1.0, c.border).my(8.0).mr(8.0);
    if t.dark { e } else { e.box_shadow(shadow(1.0, 2.0, 0.0, black(0.04))) }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, El, Env, Runtime, row};

    use crate::{DropdownMenuItem, Sidebar, SidebarGroup, SidebarIdentity, SidebarItem, Theme, icons, sidebar_inset};

    struct App {
        collapsed: bool,
        width: f32,
        page: String,
        user_open: bool,
        chosen: Option<String>,
        searches: u32,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        let mut layer = Vec::new();
        let sidebar = Sidebar::new("nav")
            .width(s.width)
            .collapsed(s.collapsed)
            .active(Some(&s.page))
            .switcher(SidebarIdentity::new("Notra").detail("usenotra.com"))
            .search("Search…", Some("⌘K"))
            .group(
                SidebarGroup::new()
                    .item(
                        SidebarItem::new("overview", "Overview")
                            .icon(&icons::HOUSE)
                            .child(SidebarItem::new("home", "Home"))
                            .child(SidebarItem::new("traffic", "Traffic")),
                    )
                    .item(SidebarItem::new("prompts", "Prompts").icon(&icons::SEARCH).badge("12")),
            )
            .user_menu(SidebarIdentity::new("Ada Lovelace"), |menu| {
                menu.open(s.user_open)
                    .item(DropdownMenuItem::new("settings", "Settings"))
                    .item(DropdownMenuItem::new("logout", "Log out"))
                    .on_toggle(|s: &mut App| s.user_open = !s.user_open)
                    .on_close(|s: &mut App| s.user_open = false)
                    .on_choose(|s: &mut App, id: &str| s.chosen = Some(id.to_owned()))
            })
            .on_select(|s: &mut App, id: &str| s.page = id.to_owned())
            .on_collapse(|s: &mut App, collapsed| s.collapsed = collapsed)
            .on_resize(|s: &mut App, width| s.width = width)
            .on_search(|s: &mut App, _| s.searches += 1)
            .build(&t, &mut layer);
        crate::root(row().w_full().h_full().fill(t.c.sidebar).child(sidebar).child(sidebar_inset(&t)), layer)
    }

    fn runtime() -> Runtime<App> {
        let app =
            App { collapsed: false, width: 256.0, page: "home".into(), user_open: false, chosen: None, searches: 0 };
        let mut rt = Runtime::new(app, view, (720.0, 520.0), Env::new(false, 2.0));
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
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(rt);
    }

    #[test]
    fn items_and_sub_items_select_and_the_search_row_is_a_button() {
        let mut rt = runtime();
        tap(&mut rt, "nav-item-traffic");
        assert_eq!(rt.state.page, "traffic");
        tap(&mut rt, "nav-item-prompts");
        assert_eq!(rt.state.page, "prompts");
        tap(&mut rt, "nav-search");
        assert_eq!(rt.state.searches, 1);
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Prompts") && tree.contains("Search"), "items and the search row are named: {tree}");
    }

    #[test]
    fn the_collapse_button_switches_to_the_rail_and_back() {
        let mut rt = runtime();
        let wide = rt.presented("nav").expect("the sidebar is drawn").0[2];
        tap(&mut rt, "nav-collapse");
        assert!(rt.state.collapsed);
        let rail = rt.presented("nav").unwrap().0[2];
        assert!(
            (wide - 256.0).abs() < 0.5 && (rail - 66.0).abs() < 0.5,
            "256 wide, then a 66-point rail: {wide} → {rail}"
        );
        tap(&mut rt, "nav-item-prompts");
        assert_eq!(rt.state.page, "prompts", "rail items still select");
        tap(&mut rt, "nav-collapse");
        assert!(!rt.state.collapsed);
    }

    #[test]
    fn dragging_the_edge_resizes_within_the_limits() {
        let mut rt = runtime();
        let (x, y) = rt.find("nav-resize").expect("the resize handle is drawn");
        rt.pointer_down(x, y);
        rt.pointer_move(x + 60.0, y);
        rt.frame(1.0 / 60.0);
        assert!((rt.state.width - 316.0).abs() < 1.0, "60 points wider: {}", rt.state.width);
        rt.pointer_move(x + 400.0, y);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.width, 400.0, "it stops at the maximum");
        rt.pointer_up(x + 400.0, y);
        settle(&mut rt);
    }

    #[test]
    fn the_user_row_opens_its_menu_and_reports_the_choice() {
        let mut rt = runtime();
        tap(&mut rt, "nav-user-trigger");
        assert!(rt.state.user_open);
        tap(&mut rt, "nav-user-item-logout");
        assert_eq!(rt.state.chosen.as_deref(), Some("logout"));
        assert!(!rt.state.user_open, "choosing a row closes the menu");
    }

    /// Progress of a CSS transition `ms` in, on the sidebar's ease.
    fn eased(ms: f32, of: f32) -> f32 {
        crate::ease::OUT_EXPO.eval(ms / of)
    }

    #[test]
    fn collapsing_narrows_on_notras_curve_keeps_icons_still_and_fades_labels() {
        let mut rt = runtime();
        let icon_x = rt.presented("nav-item-prompts/icon").expect("the icon is drawn").0[0];
        let (x, y) = rt.find("nav-collapse").expect("the collapse button is drawn");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        let mut widths = Vec::new();
        let mut labels = Vec::new();
        for _ in 0..24 {
            rt.frame(1.0 / 60.0);
            widths.push(rt.presented("nav").expect("the sidebar is drawn").0[2]);
            labels.push(rt.presented("nav-item-prompts/label").map_or(0.0, |p| p.1));
            let now = rt.presented("nav-item-prompts/icon").expect("the icon stays").0[0];
            assert!((now - icon_x).abs() < 0.01, "the icon holds its place while the row narrows: {icon_x} -> {now}");
        }
        let travelled = |frame: usize| (256.0 - widths[frame - 1]) / (256.0 - crate::SIDEBAR_RAIL_WIDTH);
        for (frame, ms) in [(6, 100.0), (12, 200.0)] {
            let (got, want) = (travelled(frame), eased(ms, 300.0));
            assert!((got - want).abs() < 0.03, "{ms} ms into the 300 ms collapse: {got} of the way, Notra is {want}");
        }
        assert!(
            (widths[18] - crate::SIDEBAR_RAIL_WIDTH).abs() < 0.01,
            "it lands on the rail at 300 ms: {}",
            widths[18]
        );
        let (got, want) = (1.0 - labels[5], eased(100.0, 150.0));
        assert!((got - want).abs() < 0.03, "labels are {got} faded at 100 ms of 150, Notra is {want}");
        assert!(labels[9] < 0.01, "and gone at 150 ms: {}", labels[9]);
    }

    #[test]
    fn sub_items_fold_away_in_200_ms_when_another_item_takes_over() {
        let mut rt = runtime();
        let height = |rt: &Runtime<App>| rt.presented("nav-item-overview-sub").expect("the panel stays mounted").0[3];
        let open = height(&rt);
        assert!(open > 50.0, "the active branch shows its sub-items: {open}");
        let (x, y) = rt.find("nav-item-prompts").expect("the row is drawn");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        let mut heights = Vec::new();
        for _ in 0..14 {
            rt.frame(1.0 / 60.0);
            heights.push(height(&rt));
        }
        let (got, want) = (1.0 - heights[5] / open, eased(100.0, 200.0));
        assert!((got - want).abs() < 0.03, "100 ms into the 200 ms fold: {got} closed, Notra is {want}");
        assert!(heights[12] < 0.01, "closed at 200 ms: {}", heights[12]);
    }
}
