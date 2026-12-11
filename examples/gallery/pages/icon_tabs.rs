//! Gallery page: Icon Tabs.

use notra_ui::{IconTabs, IconTabsIcons, IconTabsTab, Theme, icons};
use rune::{El, col, text};

use crate::frame::{page, section, specimen};
use crate::{Scene, State};

pub struct Demo {
    pub tab: String,
    pub active_only: String,
}

impl Default for Demo {
    fn default() -> Self {
        Demo { tab: "deliveries".into(), active_only: "deliveries".into() }
    }
}

pub const SCENES: &[Scene] = &[("icon_tabs_endpoints", |s| {
    s.page = "icon_tabs";
    s.icon_tabs.tab = "endpoints".into();
    s.icon_tabs.active_only = "logs".into();
})];

fn content(t: &Theme, tab: &str) -> El {
    let line = match tab {
        "deliveries" => "Every webhook sent in the last 24 hours, newest first.",
        "endpoints" => "The URLs that receive your events.",
        _ => "What each endpoint answered, attempt by attempt.",
    };
    text(line).key(format!("panel-{tab}")).font(t.ty.sm).color(t.c.muted_foreground)
}

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let d = &s.icon_tabs;
    let all = col()
        .gap(12.0)
        .items_center()
        .child(
            IconTabs::new("views")
                .label("Webhook views")
                .tab(IconTabsTab::new("deliveries", "Deliveries", &icons::SEND))
                .tab(IconTabsTab::new("endpoints", "Endpoints", &icons::LINK))
                .selected(&d.tab)
                .on_select(|s: &mut State, id| s.icon_tabs.tab = id.to_owned())
                .build(t),
        )
        .child(content(t, &d.tab));

    let active = col()
        .gap(12.0)
        .items_center()
        .child(
            IconTabs::new("views-active")
                .label("Webhook views")
                .icons(IconTabsIcons::Active)
                .tab(IconTabsTab::new("deliveries", "Deliveries", &icons::SEND))
                .tab(IconTabsTab::new("endpoints", "Endpoints", &icons::LINK))
                .tab(IconTabsTab::new("logs", "Logs", &icons::ACTIVITY))
                .tab(IconTabsTab::new("archive", "Archive", &icons::FILE).disabled(true))
                .selected(&d.active_only)
                .on_select(|s: &mut State, id| s.icon_tabs.active_only = id.to_owned())
                .build(t),
        )
        .child(content(t, &d.active_only));

    page(t, "Icon Tabs", "A segmented tab selector with an icon beside each label, or only on the active one.")
        .child(section(t, "Every icon").child(specimen(t, all)))
        .child(section(t, "Active icon only").child(specimen(t, active)))
}
