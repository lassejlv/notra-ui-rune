//! Gallery page: Badge.

use notra_ui::{Badge, BadgeSize, BadgeTrend, BadgeVariant, Theme, icons, medium, tabular};
use rune::{El, col, row, text};

use crate::frame::{caption, page, section, stage};
use crate::{Scene, State};

pub struct Demo {
    pub domains: Vec<&'static str>,
}

impl Default for Demo {
    fn default() -> Self {
        Demo { domains: vec!["usenotra.com", "docs.usenotra.com", "example.com"] }
    }
}

pub const SCENES: &[Scene] = &[];

fn deployments(t: &Theme) -> El {
    let c = &t.c;
    let rows: [(&str, El, Option<&str>); 3] = [
        (
            "deploy-1",
            Badge::status("Successful").variant(BadgeVariant::Success).square_icon(&icons::CHECK).build(t),
            Some("11s"),
        ),
        ("deploy-2", Badge::status("Superseded").build(t), None),
        ("deploy-3", Badge::status("Skipped").build(t), None),
    ];
    let head = |label: &str, w: f32| text(label.to_owned()).w(w).font(medium(t.ty.sm)).color(c.muted_foreground);
    let mut body = col().w_full().radius(13.0).fill(c.panel).border(1.0, c.panel_border).clip_rounded(13.0);
    for (i, (key, status, took)) in rows.into_iter().enumerate() {
        let mut cell = row().gap(8.0).center_y().child(status);
        if let Some(took) = took {
            cell = cell.child(text(took.to_owned()).font(tabular(t.ty.sm)).color(c.muted_foreground));
        }
        let mut line = row()
            .key(key)
            .w_full()
            .h(48.0)
            .px(16.0)
            .center_y()
            .child(row().w(252.0).child(Badge::status("Production").icon(&icons::ROCKET).build(t)))
            .child(cell);
        if i > 0 {
            line = line.border_sides([1.0, 0.0, 0.0, 0.0], c.row_border);
        }
        body = body.child(line);
    }
    col()
        .w_full()
        .max_w(574.0)
        .padding(3.0)
        .radius(16.0)
        .fill(c.shell)
        .border(1.0, c.shell_border)
        .child(row().h(34.0).px(14.0).center_y().child(head("Environment", 252.0)).child(head("Status", 120.0)))
        .child(body)
}

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let statuses = row()
        .gap(8.0)
        .flex_wrap()
        .child(Badge::status("Queued").variant(BadgeVariant::Info).icon(&icons::CLOCK).build(t))
        .child(
            Badge::status("Building").variant(BadgeVariant::Warning).icon(&icons::LOADER_SPOKES).spin(true).build(t),
        )
        .child(Badge::status("Failed").variant(BadgeVariant::Destructive).square_icon(&icons::X).build(t))
        .child(Badge::status("Canceled").build(t))
        .child(Badge::status("Merged").variant(BadgeVariant::Merged).build(t));

    let trends = col()
        .gap(12.0)
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(Badge::trend(BadgeTrend::Up, "+12.4%").build(t))
                .child(Badge::trend(BadgeTrend::Down, "\u{2212}3.2%").build(t))
                .child(Badge::trend(BadgeTrend::Flat, "0%").build(t))
                .child(Badge::trend(BadgeTrend::Up, "New").no_icon().build(t)),
        )
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(Badge::trend(BadgeTrend::Up, "+8 pts").size(BadgeSize::Sm).build(t))
                .child(Badge::trend(BadgeTrend::Up, "+8 pts").build(t))
                .child(Badge::trend(BadgeTrend::Up, "+8 pts").size(BadgeSize::Md).build(t))
                .child(Badge::trend(BadgeTrend::Flat, "Learning").no_icon().build(t)),
        )
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(Badge::trend(BadgeTrend::Up, "12.4%").plain().build(t))
                .child(Badge::trend(BadgeTrend::Down, "3.2%").plain().build(t))
                .child(Badge::trend(BadgeTrend::Flat, "0%").plain().build(t)),
        );

    let variants = row()
        .gap(8.0)
        .center_y()
        .flex_wrap()
        .child(Badge::new("Default").variant(BadgeVariant::Default).build(t))
        .child(Badge::new("Secondary").build(t))
        .child(Badge::new("Muted").variant(BadgeVariant::Muted).build(t))
        .child(Badge::new("Outline").variant(BadgeVariant::Outline).build(t))
        .child(Badge::new("Success").variant(BadgeVariant::Success).build(t))
        .child(Badge::new("Warning").variant(BadgeVariant::Warning).build(t))
        .child(Badge::new("Info").variant(BadgeVariant::Info).build(t))
        .child(Badge::new("Merged").variant(BadgeVariant::Merged).build(t))
        .child(Badge::new("Destructive").variant(BadgeVariant::Destructive).build(t));

    let mut chips = row().key("chips").gap(8.0).center_y().flex_wrap();
    for &d in &s.badge.domains {
        chips = chips.child(
            Badge::status(d)
                .on_remove(format!("Remove {d}"), move |s: &mut State| s.badge.domains.retain(|x| *x != d))
                .build(t)
                .key(format!("domain-{d}")),
        );
    }
    if s.badge.domains.is_empty() {
        chips = chips.child(caption(t, "No domains left."));
    }

    page(t, "Status & Trend Badges", "Badges for deployment states, content statuses and metric changes.")
        .child(section(t, "Status").child(stage(t).child(col().w_full().gap(24.0).items_center().child(deployments(t)))))
        .child(section(t, "Status variants").child(stage(t).center().child(statuses)))
        .child(section(t, "Trends").child(stage(t).center().child(trends)))
        .child(section(t, "Variants").child(stage(t).center().child(variants)))
        .child(section(t, "Removable").child(stage(t).center().child(chips)))
}
