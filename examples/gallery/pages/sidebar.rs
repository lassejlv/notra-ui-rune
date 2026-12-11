//! Gallery page: Sidebar.

use notra_ui::{
    DropdownMenuItem, SIDEBAR_WIDTH, Sidebar, SidebarGroup, SidebarIdentity, SidebarItem, Theme, icons, medium, mix,
    sidebar_inset,
};
use rune::{El, Tx, col, el, row, text};

use crate::frame::{caption, page, section};
use crate::{Scene, State};

pub struct Demo {
    pub collapsed: bool,
    pub width: f32,
    pub active: String,
    pub switcher_open: bool,
    pub user_open: bool,
    pub workspace: &'static str,
    pub note: &'static str,
}

impl Default for Demo {
    fn default() -> Self {
        Demo {
            collapsed: false,
            width: SIDEBAR_WIDTH,
            active: "traffic".into(),
            switcher_open: false,
            user_open: false,
            workspace: "Notra",
            note: "",
        }
    }
}

pub const SCENES: &[Scene] = &[
    ("sidebar_collapsed", |s| {
        s.page = "sidebar";
        s.sidebar.collapsed = true;
        s.sidebar.active = "content".into();
    }),
    ("sidebar_user_menu", |s| {
        s.page = "sidebar";
        s.sidebar.user_open = true;
    }),
    ("sidebar_switcher", |s| {
        s.page = "sidebar";
        s.sidebar.switcher_open = true;
    }),
    ("sidebar_wide", |s| {
        s.page = "sidebar";
        s.sidebar.width = 340.0;
        s.sidebar.active = "prompts".into();
    }),
];

const PAGES: [(&str, &str); 12] = [
    ("overview", "Overview"),
    ("home", "Home"),
    ("traffic", "Traffic"),
    ("analytics", "Analytics"),
    ("prompts", "Prompts"),
    ("competitors", "Competitors"),
    ("improve", "Improve"),
    ("automations", "Automations"),
    ("content", "Content"),
    ("sites", "Sites"),
    ("feedback", "Feedback"),
    ("workspace", "Workspace"),
];

fn title(id: &str) -> &'static str {
    PAGES.iter().find(|(key, _)| *key == id).map_or("Docs", |(_, name)| name)
}

fn sidebar(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let d = &s.sidebar;
    let domain = if d.workspace == "Notra" { "usenotra.com" } else { "acme.com" };
    Sidebar::new("app")
        .width(d.width)
        .collapsed(d.collapsed)
        .active(Some(&d.active))
        .switcher_menu(SidebarIdentity::new(d.workspace).detail(domain), |menu| {
            menu.label("Switch workspace")
                .open(d.switcher_open)
                .group_label("Workspaces")
                .item(DropdownMenuItem::new("Notra", "Notra").radio(d.workspace == "Notra"))
                .item(DropdownMenuItem::new("Acme", "Acme").radio(d.workspace == "Acme"))
                .separator()
                .item(DropdownMenuItem::new("new", "New workspace").icon(&icons::PLUS))
                .on_toggle(|s: &mut State| s.sidebar.switcher_open = !s.sidebar.switcher_open)
                .on_close(|s: &mut State| s.sidebar.switcher_open = false)
                .on_choose(|s: &mut State, id: &str| match id {
                    "Notra" => s.sidebar.workspace = "Notra",
                    "Acme" => s.sidebar.workspace = "Acme",
                    _ => s.sidebar.note = "New workspace",
                })
        })
        .search("Search…", Some(if cfg!(target_os = "macos") { "⌘K" } else { "Ctrl K" }))
        .group(
            SidebarGroup::new()
                .item(
                    SidebarItem::new("overview", "Overview")
                        .icon(&icons::HOUSE)
                        .child(SidebarItem::new("home", "Home"))
                        .child(SidebarItem::new("traffic", "Traffic"))
                        .child(SidebarItem::new("analytics", "Analytics")),
                )
                .item(SidebarItem::new("prompts", "Prompts").icon(&icons::TARGET).badge("12"))
                .item(SidebarItem::new("competitors", "Competitors").icon(&icons::CHART))
                .item(SidebarItem::new("improve", "Improve").icon(&icons::TRENDING_UP))
                .item(SidebarItem::new("automations", "Automations").icon(&icons::WORKFLOW))
                .item(SidebarItem::new("content", "Content").icon(&icons::PENCIL))
                .item(SidebarItem::new("sites", "Sites").icon(&icons::GLOBE))
                .item(SidebarItem::new("feedback", "Feedback").icon(&icons::MESSAGE_SQUARE)),
        )
        .group(
            SidebarGroup::new()
                .bottom()
                .item(SidebarItem::new("workspace", "Workspace").icon(&icons::BUILDING))
                .item(SidebarItem::new("docs", "Docs").icon(&icons::BOOK_OPEN)),
        )
        .action("Ask agent", &icons::SPARKLES)
        .user_menu(SidebarIdentity::new("Ada Lovelace"), |menu| {
            menu.label("Account")
                .open(d.user_open)
                .item(DropdownMenuItem::new("settings", "Settings").icon(&icons::SETTINGS).shortcut("⌘,"))
                .item(DropdownMenuItem::new("billing", "Billing").icon(&icons::FILE))
                .separator()
                .item(DropdownMenuItem::new("logout", "Log out").icon(&icons::LOG_OUT))
                .on_toggle(|s: &mut State| s.sidebar.user_open = !s.sidebar.user_open)
                .on_close(|s: &mut State| s.sidebar.user_open = false)
                .on_choose(|s: &mut State, id: &str| {
                    s.sidebar.note = match id {
                        "settings" => "Settings",
                        "billing" => "Billing",
                        _ => "Logged out",
                    }
                })
        })
        .on_select(|s: &mut State, id: &str| {
            s.sidebar.active = id.to_owned();
            s.sidebar.note = "";
        })
        .on_collapse(|s: &mut State, collapsed| s.sidebar.collapsed = collapsed)
        .on_resize(|s: &mut State, width| s.sidebar.width = width)
        .on_search(|s: &mut State, _: &mut Tx| s.sidebar.note = "Search opened")
        .on_action(|s: &mut State, _: &mut Tx| s.sidebar.note = "Agent asked")
        .build(t, layer)
}

pub fn view(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let d = &s.sidebar;
    let c = &t.c;
    let block = || el().grow(1.0).h(98.0).radius(12.0).fill(mix(c.background, c.muted, 0.6));
    let content = sidebar_inset(t)
        .child(
            row()
                .w_full()
                .h(48.0)
                .px(16.0)
                .center_y()
                .border_sides([0.0, 0.0, 1.0, 0.0], c.border)
                .child(text(title(&d.active)).key("content-title").font(medium(t.ty.sm)).color(c.foreground)),
        )
        .child(
            col()
                .w_full()
                .padding(16.0)
                .gap(16.0)
                .child(row().w_full().gap(16.0).child(block()).child(block()).child(block()))
                .child(el().w_full().h(256.0).radius(12.0).fill(mix(c.background, c.muted, 0.6))),
        );
    let app = row()
        .key("sidebar-stage")
        .w_full()
        .h(736.0)
        .radius(14.0)
        .clip_rounded(14.0)
        .fill(c.sidebar)
        .border(1.0, c.border)
        .child(sidebar(s, t, layer))
        .child(content);
    let note = if d.note.is_empty() {
        format!("{} · {} points wide", if d.collapsed { "Rail" } else { "Expanded" }, d.width.round())
    } else {
        d.note.to_owned()
    };
    page(t, "Sidebar", "The sidebar from the Notra dashboard. It collapses to an icon rail and resizes from its edge.")
        .child(section(t, "App sidebar").child(app).child(caption(t, &note)))
}
