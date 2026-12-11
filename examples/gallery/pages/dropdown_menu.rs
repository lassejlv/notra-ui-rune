//! Gallery page: Dropdown Menu.

use notra_ui::{Button, ButtonVariant, DropdownMenu, DropdownMenuItem, Theme, icons};
use rune::{El, Icon};

use crate::frame::{caption, page, section, stage};
use crate::{Scene, State};

static GEAR: Icon = Icon {
    name: "gallery-gear",
    view: 24.0,
    body: r#"<g fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9.671 4.136a2.34 2.34 0 0 1 4.659 0 2.34 2.34 0 0 0 3.319 1.915 2.34 2.34 0 0 1 2.33 4.033 2.34 2.34 0 0 0 0 3.831 2.34 2.34 0 0 1-2.33 4.033 2.34 2.34 0 0 0-3.319 1.915 2.34 2.34 0 0 1-4.659 0 2.34 2.34 0 0 0-3.32-1.915 2.34 2.34 0 0 1-2.33-4.033 2.34 2.34 0 0 0 0-3.831A2.34 2.34 0 0 1 6.35 6.051a2.34 2.34 0 0 0 3.319-1.915"/><circle cx="12" cy="12" r="3"/></g>"#,
};
static USERS: Icon = Icon {
    name: "gallery-users",
    view: 24.0,
    body: r#"<g fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M22 21v-2a4 4 0 0 0-3-3.87"/><path d="M16 3.13a4 4 0 0 1 0 7.75"/></g>"#,
};
static DOWNLOAD: Icon = Icon {
    name: "gallery-download",
    view: 24.0,
    body: r#"<g fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><path d="m7 10 5 5 5-5"/><path d="M12 15V3"/></g>"#,
};

pub struct Demo {
    pub open: bool,
    pub sub: Option<String>,
    pub activity: bool,
    pub view: &'static str,
    pub last: Option<String>,
}

impl Default for Demo {
    fn default() -> Self {
        Demo { open: false, sub: None, activity: true, view: "team", last: None }
    }
}

pub const SCENES: &[Scene] = &[
    ("dropdown_menu_open", |s| {
        s.page = "dropdown_menu";
        s.dropdown_menu.open = true;
    }),
    ("dropdown_menu_sub", |s| {
        s.page = "dropdown_menu";
        s.dropdown_menu.open = true;
        s.dropdown_menu.sub = Some("export".to_owned());
    }),
];

pub fn view(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let d = &s.dropdown_menu;
    let menu = DropdownMenu::new("workspace-menu")
        .label("Workspace")
        .trigger(Button::new("Open menu").variant(ButtonVariant::Outline).build(t))
        .open(d.open)
        .open_sub(d.sub.as_deref())
        .width(224.0)
        .group_label("Workspace")
        .item(DropdownMenuItem::new("settings", "Settings").icon(&GEAR).shortcut("⌘,"))
        .item(DropdownMenuItem::new("invite", "Invite members").icon(&USERS))
        .item(DropdownMenuItem::new("export", "Export").icon(&DOWNLOAD).submenu([
            DropdownMenuItem::new("markdown", "Markdown"),
            DropdownMenuItem::new("csv", "CSV"),
            DropdownMenuItem::new("pdf", "PDF").disabled(true),
        ]))
        .separator()
        .item(DropdownMenuItem::new("activity", "Show activity").checkbox(d.activity))
        .separator()
        .group_label("View")
        .item(DropdownMenuItem::new("team", "Team").radio(d.view == "team"))
        .item(DropdownMenuItem::new("personal", "Personal").radio(d.view == "personal"))
        .separator()
        .item(DropdownMenuItem::new("delete", "Delete workspace").icon(&icons::TRASH).destructive())
        .on_toggle(|s: &mut State| s.dropdown_menu.open = !s.dropdown_menu.open)
        .on_close(|s: &mut State| s.dropdown_menu.open = false)
        .on_sub(|s: &mut State, id: Option<&str>| s.dropdown_menu.sub = id.map(str::to_owned))
        .on_choose(|s: &mut State, id: &str| {
            let d = &mut s.dropdown_menu;
            match id {
                "activity" => d.activity = !d.activity,
                "team" => d.view = "team",
                "personal" => d.view = "personal",
                _ => d.last = Some(id.to_owned()),
            }
        })
        .build(t, layer);

    let note = match &d.last {
        Some(id) => format!("Last chosen: {id}"),
        None => "Arrow keys move between rows, Right opens a submenu, Escape closes.".to_owned(),
    };

    page(t, "Dropdown Menu", "A menu on the popup card, with submenus and selection items.").child(
        section(t, "Menu")
            .child(stage(t).min_h(420.0).justify_center().child(menu))
            .child(caption(t, &note).key("dropdown-menu-last")),
    )
}
