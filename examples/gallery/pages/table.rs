//! Gallery page: Table.

use std::collections::HashSet;

use notra_ui::{
    Badge, BadgeTrend, BadgeVariant, Button, ButtonSize, DataTable, DataTableColumn, DataTablePagination, Table,
    TableColumn, TableSortDir, TableWidth, Theme, icons, medium, table_empty, table_muted, table_text,
};
use rune::{El, col, el, icon, row, text};

use crate::frame::{page, section, stage};
use crate::{Scene, State};

#[derive(Clone)]
pub struct Prompt {
    id: u32,
    prompt: &'static str,
    engine: &'static str,
    position: Option<u32>,
}

pub struct Visit {
    id: u32,
    crawler: &'static str,
    path: &'static str,
    status: u16,
}

pub struct Demo {
    pub prompts: Vec<Prompt>,
    pub sort: Option<(String, TableSortDir)>,
    pub selected: HashSet<String>,
    pub page: usize,
    pub page_size: usize,
    pub size_open: bool,
    pub loading: bool,
    pub visits: Vec<Visit>,
    pub snippet_added: bool,
}

const PROMPTS: [&str; 6] = [
    "best AI meeting notes app for remote teams",
    "alternatives to Quillboard for startups",
    "privacy-friendly note taker for EU companies",
    "tools that summarize Zoom calls",
    "how to build a team knowledge base",
    "AI notes that integrate with Slack and Linear",
];
const ENGINES: [&str; 4] = ["ChatGPT", "Claude", "Gemini", "Perplexity"];
const CRAWLERS: [&str; 4] = ["GPTBot", "ClaudeBot", "PerplexityBot", "Googlebot"];
const PATHS: [&str; 6] = ["/", "/pricing", "/blog/ai-notes", "/docs", "/changelog", "/customers"];

fn visits(from: u32, count: u32) -> impl Iterator<Item = Visit> {
    (from..from + count).map(|n| Visit {
        id: n,
        crawler: CRAWLERS[n as usize % 4],
        path: PATHS[(n as usize * 5 + 1) % 6],
        status: if n % 11 == 0 { 404 } else { 200 },
    })
}

impl Default for Demo {
    fn default() -> Self {
        let prompts = (0..37u32)
            .map(|n| Prompt {
                id: n + 1,
                prompt: PROMPTS[n as usize % 6],
                engine: ENGINES[(n as usize * 3 + n as usize / 4) % 4],
                position: if n % 3 == 1 { None } else { Some(n % 5 + 1) },
            })
            .collect();
        Demo {
            prompts,
            sort: None,
            selected: HashSet::new(),
            page: 1,
            page_size: 10,
            size_open: false,
            loading: false,
            visits: visits(1, 40).collect(),
            snippet_added: false,
        }
    }
}

pub const SCENES: &[Scene] = &[
    ("table_selected", |s| {
        s.page = "table";
        s.table.selected = ["2", "3", "5"].into_iter().map(String::from).collect();
    }),
    ("table_sorted", |s| {
        s.page = "table";
        sort(&mut s.table, "position", Some(TableSortDir::Descending));
        s.table.page = 2;
    }),
    ("table_loading", |s| {
        s.page = "table";
        s.table.loading = true;
    }),
    ("table_page_size", |s| {
        s.page = "table";
        s.table.size_open = true;
    }),
];

fn sort(d: &mut Demo, column: &str, next: Option<TableSortDir>) {
    d.sort = next.map(|dir| (column.to_owned(), dir));
    d.page = 1;
    d.prompts.sort_by(|a, b| match (column, next) {
        ("prompt", Some(dir)) => dir.apply(a.prompt.cmp(b.prompt)),
        ("engine", Some(dir)) => dir.apply(a.engine.cmp(b.engine)),
        // Unranked prompts sort after every ranked one.
        ("position", Some(dir)) => dir.apply(a.position.unwrap_or(u32::MAX).cmp(&b.position.unwrap_or(u32::MAX))),
        _ => a.id.cmp(&b.id),
    });
}

fn prompts_table(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let d = &s.table;
    let pages = d.prompts.len().div_ceil(d.page_size).max(1);
    let page = d.page.min(pages);
    let shown: Vec<Prompt> = d.prompts.iter().skip((page - 1) * d.page_size).take(d.page_size).cloned().collect();
    DataTable::new("prompts", &shown)
        .label("Tracked prompts")
        .row_id(|p: &Prompt| p.id.to_string())
        .row_label(|p: &Prompt| format!("{} on {}", p.prompt, p.engine))
        .column(
            DataTableColumn::text("prompt", "Prompt", |p: &Prompt| p.prompt.to_owned()).width(TableWidth::Fr(2.0)).sortable(true),
        )
        .column(DataTableColumn::text("engine", "Engine", |p: &Prompt| p.engine.to_owned()).width(TableWidth::Px(120.0)).sortable(true))
        .column(
            DataTableColumn::new("mention", "Mention", |p: &Prompt, t: &Theme| match p.position {
                Some(_) => Badge::new("Mentioned").variant(BadgeVariant::Secondary).build(t),
                None => Badge::new("Not mentioned").variant(BadgeVariant::Outline).build(t),
            })
            .width(TableWidth::Px(144.0)),
        )
        .column(
            DataTableColumn::text("position", "Position", |p: &Prompt| p.position.map_or("–".to_owned(), |n| format!("#{n}")))
                .end()
                .sortable(true)
                .hint("Where your brand appears in the answer"),
        )
        .sort(d.sort.as_ref().map(|(id, dir)| (id.as_str(), *dir)))
        .on_sort(|s: &mut State, column: &str, next| sort(&mut s.table, column, next))
        .selection(&d.selected)
        .on_select(|s: &mut State, id: &str, on: bool| {
            if on {
                s.table.selected.insert(id.to_owned());
            } else {
                s.table.selected.remove(id);
            }
        })
        .on_select_all(|s: &mut State, on: bool| {
            let d = &mut s.table;
            let first = (d.page.max(1) - 1) * d.page_size;
            for p in d.prompts.iter().skip(first).take(d.page_size) {
                if on {
                    d.selected.insert(p.id.to_string());
                } else {
                    d.selected.remove(&p.id.to_string());
                }
            }
        })
        .pagination(DataTablePagination::new(page, pages, d.page_size).size_open(d.size_open))
        .on_page(|s: &mut State, page| s.table.page = page)
        .on_page_size(
            |s: &mut State, open| s.table.size_open = open,
            |s: &mut State, size| {
                s.table.page_size = size;
                s.table.page = 1;
            },
        )
        .loading(d.loading)
        .build(t, layer)
}

fn visit_columns() -> Vec<DataTableColumn<Visit>> {
    vec![
        DataTableColumn::new("crawler", "Crawler", |v: &Visit, t: &Theme| {
            row()
                .gap(8.0)
                .center_y()
                .child(icon(&icons::SPARKLES, 16.0).color(t.c.muted_foreground))
                .child(table_text(t, v.crawler))
        })
        .width(TableWidth::Px(176.0)),
        DataTableColumn::text("page", "Page", |v: &Visit| v.path.to_owned()),
        DataTableColumn::new("status", "Status", |v: &Visit, t: &Theme| {
            if v.status == 200 { table_text(t, "200") } else { table_muted(t, v.status.to_string()) }
        })
        .end()
        .width(TableWidth::Px(96.0)),
    ]
}

pub fn view(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let d = &s.table;
    let c = &t.c;

    let selected = match d.selected.len() {
        0 => "Nothing selected".to_owned(),
        1 => "1 prompt selected".to_owned(),
        n => format!("{n} prompts selected"),
    };
    let data = col()
        .w_full()
        .gap(10.0)
        .child(prompts_table(s, t, layer))
        .child(text(selected).key("selection-note").font(t.ty.xs).color(c.muted_foreground));

    let infinite = DataTable::new("visits", &d.visits)
        .label("Crawler visits")
        .row_id(|v: &Visit| v.id.to_string())
        .columns(visit_columns())
        .height(336.0)
        .infinite(|s: &State| &s.table.visits)
        .on_end_reached(|s: &mut State| {
            let n = s.table.visits.len() as u32;
            if n < 400 {
                s.table.visits.extend(visits(n + 1, 40));
            }
        })
        .build(t, layer);
    let loaded = text(format!("{} visits loaded", d.visits.len())).font(t.ty.xs).color(c.muted_foreground);

    let none: [Visit; 0] = [];
    let add = Button::new(if d.snippet_added { "Snippet added" } else { "Add snippet" })
        .size(ButtonSize::Sm)
        .icon(&icons::PLUS)
        .disabled(d.snippet_added)
        .on_press(|s: &mut State| s.table.snippet_added = true)
        .build(t)
        .key("add-snippet");
    let empty = DataTable::new("no-visits", &none)
        .label("Crawler visits")
        .columns(visit_columns())
        .height(240.0)
        .empty(table_empty(
            t,
            &icons::SEARCH,
            "No crawler visits yet",
            "Add the tracking snippet to your site and visits show up here within a minute.",
            Some(add),
        ))
        .build(t, layer);
    let skeleton =
        DataTable::new("loading-visits", &none).label("Crawler visits").columns(visit_columns()).loading(true).build(t, layer);

    let divider = el().w(1.0).h(12.0).fill(c.border);
    let label = |s: &str| text(s.to_owned()).font(t.ty.sm).color(c.muted_foreground);
    let toolbar = row()
        .gap(16.0)
        .center_y()
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(label("Mentions"))
                .child(Badge::trend(BadgeTrend::Up, "1").build(t))
                .child(Badge::trend(BadgeTrend::Down, "2").build(t)),
        )
        .child(divider)
        .child(row().gap(8.0).center_y().child(label("Position")).child(Badge::trend(BadgeTrend::Up, "3").build(t)));
    struct Change {
        kind: &'static str,
        good: bool,
        engine: &'static str,
        prompt: &'static str,
        position: &'static str,
    }
    let changes = [
        Change { kind: "Mention gained", good: true, engine: "ChatGPT", prompt: PROMPTS[0], position: "#3" },
        Change { kind: "Mention lost", good: false, engine: "Gemini", prompt: PROMPTS[1], position: "–" },
        Change { kind: "Position up", good: true, engine: "Perplexity", prompt: PROMPTS[3], position: "#5 → #2" },
        Change { kind: "Mention lost", good: false, engine: "Claude", prompt: PROMPTS[2], position: "–" },
    ];
    let with_toolbar = DataTable::new("changes", &changes)
        .label("Changes this week")
        .column(
            DataTableColumn::new("change", "Change", |r: &Change, t: &Theme| {
                text(r.kind).font(medium(t.ty.sm)).color(if r.good { t.c.success } else { t.c.destructive })
            })
            .width(TableWidth::Px(160.0)),
        )
        .column(DataTableColumn::text("engine", "Engine", |r: &Change| r.engine.to_owned()).width(TableWidth::Px(128.0)))
        .column(DataTableColumn::text("prompt", "Prompt", |r: &Change| r.prompt.to_owned()).width(TableWidth::Fr(2.0)))
        .column(DataTableColumn::text("position", "Position", |r: &Change| r.position.to_owned()).end().width(TableWidth::Px(112.0)))
        .toolbar(toolbar)
        .build(t, layer);

    let strong = |s: &str| text(s.to_owned()).font(notra_ui::tabular(medium(t.ty.sm))).color(c.foreground);
    let primitives = Table::new("Invoices")
        .column(TableColumn::new("Invoice"))
        .column(TableColumn::new("Date"))
        .column(TableColumn::new("Plan"))
        .column(TableColumn::new("Amount").end())
        .row([strong("INV-1042"), table_text(t, "Oct 1, 2026"), table_text(t, "Growth"), table_text(t, "$250.00")])
        .row([strong("INV-1018"), table_text(t, "Sep 1, 2026"), table_text(t, "Growth"), table_text(t, "$250.00")])
        .row([strong("INV-0995"), table_text(t, "Aug 1, 2026"), table_text(t, "Starter"), table_text(t, "$100.00")])
        .build(t);

    page(t, "Table", "The table from the Notra dashboard, with sorting, selection, pagination and an infinite-scroll variant.")
        .child(section(t, "Data table").child(stage(t).child(data)))
        .child(section(t, "Infinite scroll").child(stage(t).child(col().w_full().gap(10.0).child(infinite).child(loaded))))
        .child(section(t, "Empty and loading").child(stage(t).child(col().w_full().gap(16.0).child(empty).child(skeleton))))
        .child(section(t, "Toolbar").child(stage(t).child(with_toolbar)))
        .child(section(t, "Table").child(stage(t).child(col().w(624.0).child(primitives))))
}
