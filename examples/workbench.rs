//! Workbench: a small multi-page desktop app built with `notra_ui`.
//!
//! ```sh
//! cargo run --example workbench
//! cargo run --example workbench -- --list-scenes
//! cargo run --example workbench -- --snap out/workbench.png --scene overview --theme dark --scale 2
//! ```

#![forbid(unsafe_code)]

use std::collections::HashSet;

use notra_ui::{
    AgentSpinner, Alert, AlertVariant, Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Card, CardModule,
    Checkbox, CodeBlock, CodeBlockCopy, Command, CommandDialog, CommandGroup, CommandItem, CommandState, Composer,
    ComposerState, DataTable, DataTableColumn, Dialog, DropdownMenuItem, Field, Input, InputGroup, InputSize,
    MetricPanel, MetricPanelItem, MetricPanelTone, SIDEBAR_WIDTH, SegmentedControl, SegmentedControlSize, Shimmer,
    Sidebar, SidebarGroup, SidebarIdentity, SidebarItem, Switch, TableSortDir, TableWidth, Textarea, Theme, Toast,
    ToastKind, ToastRegion, ToastStack, card_empty, card_row, icons, medium, metric_panel_area_chart, sidebar_inset,
    tabular, toast_dismiss, toast_hover, toast_show, toast_tick,
};
use rune::{AppSpec, Cx, El, KeyEvent, ScrollSpec, TextEdit, Tx, col, row, text};

type Scene = (&'static str, fn(&mut State));

#[derive(Clone, Copy, PartialEq, Eq)]
enum Priority {
    High,
    Normal,
    Low,
}

impl Priority {
    fn from_id(id: &str) -> Priority {
        match id {
            "high" => Priority::High,
            "low" => Priority::Low,
            _ => Priority::Normal,
        }
    }

    fn id(self) -> &'static str {
        match self {
            Priority::High => "high",
            Priority::Normal => "normal",
            Priority::Low => "low",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Priority::High => "High",
            Priority::Normal => "Normal",
            Priority::Low => "Low",
        }
    }

    fn badge_variant(self) -> BadgeVariant {
        match self {
            Priority::High => BadgeVariant::Destructive,
            Priority::Normal => BadgeVariant::Info,
            Priority::Low => BadgeVariant::Default,
        }
    }
}

#[derive(Clone)]
struct Issue {
    id: u32,
    title: String,
    priority: Priority,
    done: bool,
}

#[derive(Clone)]
struct Release {
    id: &'static str,
    version: &'static str,
    environment: &'static str,
    status: &'static str,
    duration: &'static str,
}

#[derive(Clone)]
struct Message {
    role: &'static str,
    body: String,
}

#[derive(Clone)]
struct Note {
    kind: ToastKind,
    title: String,
    description: Option<String>,
}

struct State {
    page: String,
    workspace: String,
    workspace_input: TextEdit,
    domain_input: TextEdit,
    sidebar_collapsed: bool,
    sidebar_width: f32,
    switcher_open: bool,
    user_open: bool,
    dark_override: Option<bool>,
    neutral: bool,
    github_connected: bool,
    metric: usize,
    issues: Vec<Issue>,
    next_issue_id: u32,
    issue_filter: TextEdit,
    issue_tab: String,
    new_issue_open: bool,
    new_issue_title: TextEdit,
    new_issue_notes: TextEdit,
    new_issue_priority: Priority,
    autopilot: bool,
    require_review: bool,
    releases: Vec<Release>,
    release_sort: Option<(String, TableSortDir)>,
    release_selected: HashSet<String>,
    snippet_copy: CodeBlockCopy,
    chat_draft: TextEdit,
    chat_state: ComposerState,
    chat_reply_until: Option<f64>,
    messages: Vec<Message>,
    palette_open: bool,
    palette: CommandState,
    toasts: ToastStack<Note>,
}

impl Default for State {
    fn default() -> Self {
        State {
            page: "overview".into(),
            workspace: "Notra".into(),
            workspace_input: TextEdit::new("Notra"),
            domain_input: TextEdit::new("usenotra.com"),
            sidebar_collapsed: false,
            sidebar_width: SIDEBAR_WIDTH,
            switcher_open: false,
            user_open: false,
            dark_override: None,
            neutral: false,
            github_connected: false,
            metric: 0,
            issues: vec![
                Issue {
                    id: 101,
                    title: "Polish dark-mode contrast on metric panels".into(),
                    priority: Priority::High,
                    done: false,
                },
                Issue {
                    id: 102,
                    title: "Add keyboard navigation for command palette".into(),
                    priority: Priority::Normal,
                    done: true,
                },
                Issue {
                    id: 103,
                    title: "Publish v0.2 release notes draft".into(),
                    priority: Priority::High,
                    done: false,
                },
                Issue {
                    id: 104,
                    title: "Audit sidebar icon rail tooltips".into(),
                    priority: Priority::Low,
                    done: false,
                },
            ],
            next_issue_id: 105,
            issue_filter: TextEdit::new(""),
            issue_tab: "all".into(),
            new_issue_open: false,
            new_issue_title: TextEdit::new(""),
            new_issue_notes: TextEdit::new(""),
            new_issue_priority: Priority::Normal,
            autopilot: true,
            require_review: false,
            releases: vec![
                Release { id: "r1", version: "v0.4.2", environment: "Production", status: "Successful", duration: "11s" },
                Release { id: "r2", version: "v0.4.1", environment: "Production", status: "Superseded", duration: "14s" },
                Release { id: "r3", version: "v0.4.0-rc2", environment: "Staging", status: "Successful", duration: "9s" },
                Release { id: "r4", version: "v0.4.0-rc1", environment: "Staging", status: "Failed", duration: "4s" },
                Release { id: "r5", version: "v0.3.9", environment: "Production", status: "Successful", duration: "12s" },
            ],
            release_sort: None,
            release_selected: HashSet::new(),
            snippet_copy: CodeBlockCopy::default(),
            chat_draft: TextEdit::new(""),
            chat_state: ComposerState::Idle,
            chat_reply_until: None,
            messages: vec![
                Message {
                    role: "You",
                    body: "Summarize what is blocking v0.4.3.".into(),
                },
                Message {
                    role: "Assistant",
                    body: "Two high-priority issues remain open: #101 (dark-mode contrast on metric panels) and #103 (v0.2 release notes draft).".into(),
                },
            ],
            palette_open: false,
            palette: CommandState::default(),
            toasts: ToastStack::default(),
        }
    }
}

const SCENES: &[Scene] = &[
    ("overview", |s| s.page = "overview".into()),
    ("issues", |s| s.page = "issues".into()),
    ("releases", |s| s.page = "releases".into()),
    ("assistant", |s| s.page = "assistant".into()),
    ("settings", |s| s.page = "settings".into()),
    ("new_issue", |s| {
        s.page = "issues".into();
        s.new_issue_open = true;
    }),
    ("command", |s| {
        s.palette_open = true;
        s.palette.reset();
    }),
];

type Series = (&'static str, &'static str, &'static str, &'static str, MetricPanelTone, [f32; 7]);

const SERIES: [Series; 4] = [
    ("deploys", "Deployments", "42", "+14%", MetricPanelTone::Good, [4.0, 6.0, 5.0, 7.0, 6.0, 8.0, 6.0]),
    ("velocity", "Issues closed", "128", "+9%", MetricPanelTone::Good, [14.0, 18.0, 16.0, 21.0, 19.0, 22.0, 18.0]),
    ("cycle", "Median cycle", "1.8d", "\u{2212}12%", MetricPanelTone::Good, [2.4, 2.2, 2.1, 2.0, 1.9, 1.8, 1.8]),
    ("errors", "Error rate", "0.6%", "+0.1%", MetricPanelTone::Bad, [0.4, 0.5, 0.4, 0.5, 0.5, 0.6, 0.6]),
];

fn notify(s: &mut State, kind: ToastKind, title: impl Into<String>, description: Option<String>, tx: &mut Tx) {
    let title = title.into();
    let key = format!("{title}-{}", s.toasts.entries().len());
    toast_show(&mut s.toasts, key, Note { kind, title, description }, Some(4.0), tx);
}

fn init() -> State {
    State { neutral: rune::extra_args().iter().any(|a| a == "--neutral"), ..State::default() }
}

fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if !Command::is_shortcut(ev, tx) {
        return false;
    }
    s.palette_open = !s.palette_open;
    if s.palette_open {
        s.palette.reset();
    }
    true
}

fn poll(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    let mut changed = toast_tick(&mut s.toasts, now, tx) | s.snippet_copy.poll(now);
    if let Some(due) = s.chat_reply_until
        && now >= due
    {
        s.chat_reply_until = None;
        s.chat_state = ComposerState::Idle;
        let open = s.issues.iter().filter(|i| !i.done).count();
        s.messages.push(Message {
            role: "Assistant",
            body: format!("Checked the workspace: {open} open issue(s) remain in the current cycle."),
        });
        changed = true;
    }
    changed
}

fn commands(dark: bool, neutral: bool, collapsed: bool) -> Vec<CommandGroup> {
    vec![
        CommandGroup::new("Navigate")
            .item(CommandItem::new("go-overview", "Go to Overview").icon(&icons::HOUSE))
            .item(CommandItem::new("go-issues", "Go to Issues").icon(&icons::TARGET))
            .item(CommandItem::new("go-releases", "Go to Releases").icon(&icons::ROCKET))
            .item(CommandItem::new("go-assistant", "Go to Assistant").icon(&icons::SPARKLES))
            .item(CommandItem::new("go-settings", "Go to Settings").icon(&icons::SETTINGS)),
        CommandGroup::new("Actions")
            .separated()
            .item(CommandItem::new("new-issue", "Create new issue").icon(&icons::PLUS).shortcut("C"))
            .item(
                CommandItem::new("toggle-dark", if dark { "Switch to Light mode" } else { "Switch to Dark mode" })
                    .icon(&icons::MOON)
                    .keywords(["theme", "dark", "light"]),
            )
            .item(
                CommandItem::new(
                    "toggle-neutral",
                    if neutral { "Use Notra Depth theme" } else { "Use Neutral Flat theme" },
                )
                .icon(&icons::SPARKLES)
                .keywords(["palette", "flat", "depth"]),
            )
            .item(
                CommandItem::new("toggle-sidebar", if collapsed { "Expand sidebar" } else { "Collapse sidebar" })
                    .icon(&icons::PANEL_LEFT),
            ),
    ]
}

fn sidebar(s: &State, t: &Theme, dark: bool, layer: &mut Vec<El>) -> El {
    let open_count = s.issues.iter().filter(|i| !i.done).count().to_string();
    let domain = if s.workspace == "Notra" { "usenotra.com" } else { "acme.dev" };
    Sidebar::new("workbench")
        .width(s.sidebar_width)
        .collapsed(s.sidebar_collapsed)
        .active(Some(&s.page))
        .switcher_menu(SidebarIdentity::new(&s.workspace).detail(domain), |menu| {
            menu.label("Switch workspace")
                .open(s.switcher_open)
                .group_label("Workspaces")
                .item(DropdownMenuItem::new("Notra", "Notra").radio(s.workspace == "Notra"))
                .item(DropdownMenuItem::new("Acme", "Acme").radio(s.workspace == "Acme"))
                .on_toggle(|s: &mut State| s.switcher_open = !s.switcher_open)
                .on_close(|s: &mut State| s.switcher_open = false)
                .on_choose(|s: &mut State, id: &str| {
                    s.workspace = id.to_owned();
                    s.workspace_input = TextEdit::new(id);
                })
        })
        .search("Search…", Some(if cfg!(target_os = "macos") { "⌘K" } else { "Ctrl K" }))
        .group(
            SidebarGroup::new()
                .item(SidebarItem::new("overview", "Overview").icon(&icons::HOUSE))
                .item(SidebarItem::new("issues", "Issues").icon(&icons::TARGET).badge(open_count))
                .item(SidebarItem::new("releases", "Releases").icon(&icons::ROCKET))
                .item(SidebarItem::new("assistant", "Assistant").icon(&icons::SPARKLES))
                .item(SidebarItem::new("settings", "Settings").icon(&icons::SETTINGS)),
        )
        .action("New issue", &icons::PLUS)
        .user_menu(SidebarIdentity::new("Ada Lovelace"), |menu| {
            menu.label("Preferences")
                .open(s.user_open)
                .item(DropdownMenuItem::new("dark", if dark { "Light mode" } else { "Dark mode" }).icon(&icons::MOON))
                .item(
                    DropdownMenuItem::new("neutral", if s.neutral { "Notra theme" } else { "Neutral theme" })
                        .icon(&icons::SPARKLES),
                )
                .separator()
                .item(DropdownMenuItem::new("settings", "Workspace settings").icon(&icons::SETTINGS))
                .on_toggle(|s: &mut State| s.user_open = !s.user_open)
                .on_close(|s: &mut State| s.user_open = false)
                .on_choose(move |s: &mut State, id: &str| match id {
                    "dark" => s.dark_override = Some(!dark),
                    "neutral" => s.neutral = !s.neutral,
                    "settings" => s.page = "settings".into(),
                    _ => {}
                })
        })
        .on_select(|s: &mut State, id: &str| s.page = id.to_owned())
        .on_collapse(|s: &mut State, collapsed| s.sidebar_collapsed = collapsed)
        .on_resize(|s: &mut State, width| s.sidebar_width = width)
        .on_search(|s: &mut State, _: &mut Tx| {
            s.palette_open = true;
            s.palette.reset();
        })
        .on_action(|s: &mut State, _: &mut Tx| s.new_issue_open = true)
        .build(t, layer)
}

fn overview_page(s: &State, t: &Theme) -> El {
    let metric = s.metric.min(SERIES.len() - 1);
    let totals =
        SERIES.map(|(id, label, value, delta, tone, _)| MetricPanelItem::new(id, label, value).delta(delta, tone));

    let banner = if s.github_connected {
        Alert::titled("GitHub is connected", "Merged pull requests sync automatically into your release notes.")
            .variant(AlertVariant::Success)
    } else {
        Alert::titled("GitHub token expires in 3 days", "Reconnect to keep release metrics and issues in sync.")
            .variant(AlertVariant::Warning)
    }
    .action(
        Button::new(if s.github_connected { "Disconnect" } else { "Reconnect" })
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Xs)
            .on_press_tx(|s: &mut State, tx: &mut Tx| {
                s.github_connected = !s.github_connected;
                let (kind, msg) = if s.github_connected {
                    (ToastKind::Success, "GitHub reconnected")
                } else {
                    (ToastKind::Info, "GitHub disconnected")
                };
                notify(s, kind, msg, None, tx);
            })
            .build(t)
            .key("github-toggle"),
    )
    .build(t);

    let panel = MetricPanel::new("overview-metrics", "Workspace metrics")
        .items(totals)
        .selected(metric)
        .on_select(|s: &mut State, i, _| s.metric = i)
        .chart(SERIES[metric].1, metric_panel_area_chart(t, &SERIES[metric].5, 176.0))
        .build(t);

    let open = s.issues.iter().filter(|i| !i.done).count();
    let done = s.issues.iter().filter(|i| i.done).count();
    let summary_rows = col()
        .w_full()
        .child(card_row(t, "Open issues", open.to_string(), false))
        .child(card_row(t, "Completed", done.to_string(), false))
        .child(card_row(t, "Release channel", if s.autopilot { "Autopilot" } else { "Manual" }, true));

    let status_card = CardModule::new("Release readiness")
        .hint("Live counts from the Issues board.")
        .readout("Current cycle")
        .child(summary_rows)
        .build(t);

    let actions_card = Card::new("Quick actions")
        .icon(&icons::SPARKLES)
        .child(
            text("Jump straight into creating an issue or open the command palette from anywhere with ⌘K.")
                .font(t.ty.sm)
                .color(t.c.muted_foreground)
                .wrap(),
        )
        .footer(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    Button::new("New issue")
                        .icon(&icons::PLUS)
                        .size(ButtonSize::Sm)
                        .on_press(|s: &mut State| s.new_issue_open = true)
                        .build(t)
                        .key("quick-new-issue"),
                )
                .child(
                    Button::new("Command palette")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .kbd("⌘K")
                        .on_press(|s: &mut State| {
                            s.palette_open = true;
                            s.palette.reset();
                        })
                        .build(t)
                        .key("quick-cmdk"),
                ),
        )
        .build(t);

    col().w_full().gap(20.0).child(banner).child(panel).child(
        row()
            .w_full()
            .gap(16.0)
            .child(col().grow(1.0).min_w(0.0).child(status_card))
            .child(col().grow(1.0).min_w(0.0).child(actions_card)),
    )
}

fn issues_page(s: &State, t: &Theme) -> El {
    let query = s.issue_filter.text.trim().to_lowercase();
    let filtered: Vec<&Issue> = s
        .issues
        .iter()
        .filter(|issue| match s.issue_tab.as_str() {
            "open" => !issue.done,
            "done" => issue.done,
            _ => true,
        })
        .filter(|issue| query.is_empty() || issue.title.to_lowercase().contains(&query))
        .collect();

    let toolbar = row()
        .w_full()
        .gap(12.0)
        .center_y()
        .child(
            InputGroup::new(&s.issue_filter)
                .size(InputSize::Sm)
                .placeholder("Filter issues…")
                .label("Filter issues")
                .leading_icon(&icons::SEARCH)
                .on_edit(|s: &mut State| &mut s.issue_filter)
                .build(t)
                .key("issue-filter")
                .grow(1.0),
        )
        .child(
            SegmentedControl::new("issue-tab")
                .label("Status filter")
                .size(SegmentedControlSize::Sm)
                .option("all", "All")
                .option("open", "Open")
                .option("done", "Done")
                .selected(&s.issue_tab)
                .on_select(|s: &mut State, id| s.issue_tab = id.to_owned())
                .build(t),
        )
        .child(
            Button::new("New issue")
                .icon(&icons::PLUS)
                .size(ButtonSize::Sm)
                .on_press(|s: &mut State| s.new_issue_open = true)
                .build(t)
                .key("issues-new"),
        );

    let list_body = if filtered.is_empty() {
        card_empty(t, "No matching issues. Try a different filter or create a new issue.", false)
    } else {
        let mut list = col().w_full();
        for (idx, issue) in filtered.iter().enumerate() {
            let id = issue.id;
            let mut item = row()
                .key(format!("issue-{id}"))
                .w_full()
                .py(10.0)
                .gap(12.0)
                .center_y()
                .justify_between()
                .child(
                    row().gap(10.0).center_y().min_w(0.0).grow(1.0).child(
                        Checkbox::new(issue.done)
                            .label(&issue.title)
                            .on_toggle_tx(move |s: &mut State, tx: &mut Tx| {
                                if let Some(target) = s.issues.iter_mut().find(|i| i.id == id) {
                                    target.done = !target.done;
                                    let msg = if target.done {
                                        format!("Completed #{id}")
                                    } else {
                                        format!("Reopened #{id}")
                                    };
                                    notify(s, ToastKind::Default, msg, None, tx);
                                }
                            })
                            .build(t),
                    ),
                )
                .child(
                    row()
                        .gap(8.0)
                        .center_y()
                        .child(text(format!("#{id}")).font(tabular(t.ty.xs)).color(t.c.muted_foreground))
                        .child(Badge::status(issue.priority.label()).variant(issue.priority.badge_variant()).build(t)),
                );
            if idx > 0 {
                item = item.border_sides([1.0, 0.0, 0.0, 0.0], t.c.row_border);
            }
            list = list.child(item);
        }
        list
    };

    col().w_full().gap(16.0).child(toolbar).child(Card::new("Issues").child(list_body).build(t))
}

const RELEASE_SNIPPET: &str = r#"[dependencies]
rune = { git = "https://github.com/anomalyco/rune", rev = "005541800a84cd0500f839e85770a32425f3f0e0" }
notra-ui-rune = { git = "https://github.com/lassejlv/notra-ui-rune" }"#;

fn releases_page(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let mut rows = s.releases.clone();
    if let Some((col_id, dir)) = &s.release_sort {
        rows.sort_by(|a, b| {
            let ord = match col_id.as_str() {
                "version" => a.version.cmp(b.version),
                "environment" => a.environment.cmp(b.environment),
                "status" => a.status.cmp(b.status),
                _ => a.id.cmp(b.id),
            };
            if *dir == TableSortDir::Descending { ord.reverse() } else { ord }
        });
    }

    let table = DataTable::new("releases-table", &rows)
        .row_id(|r: &Release| r.id.to_owned())
        .column(DataTableColumn::text("version", "Version", |r: &Release| r.version.to_owned()).sortable(true))
        .column(
            DataTableColumn::text("environment", "Environment", |r: &Release| r.environment.to_owned())
                .width(TableWidth::Px(140.0))
                .sortable(true),
        )
        .column(
            DataTableColumn::new("status", "Status", |r: &Release, t: &Theme| {
                let variant = match r.status {
                    "Successful" => BadgeVariant::Success,
                    "Failed" => BadgeVariant::Destructive,
                    _ => BadgeVariant::Default,
                };
                Badge::status(r.status).variant(variant).build(t)
            })
            .width(TableWidth::Px(140.0))
            .sortable(true),
        )
        .column(
            DataTableColumn::text("duration", "Duration", |r: &Release| r.duration.to_owned())
                .end()
                .width(TableWidth::Px(96.0)),
        )
        .sort(s.release_sort.as_ref().map(|(id, dir)| (id.as_str(), *dir)))
        .on_sort(|s: &mut State, col_id: &str, next| {
            s.release_sort = next.map(|dir| (col_id.to_owned(), dir));
        })
        .selection(&s.release_selected)
        .on_select(|s: &mut State, id: &str, on: bool| {
            if on {
                s.release_selected.insert(id.to_owned());
            } else {
                s.release_selected.remove(id);
            }
        })
        .on_select_all(|s: &mut State, on: bool| {
            if on {
                s.release_selected = s.releases.iter().map(|r| r.id.to_owned()).collect();
            } else {
                s.release_selected.clear();
            }
        })
        .build(t, layer);

    let snippet = CodeBlock::new("release-deps", RELEASE_SNIPPET)
        .filename("Cargo.toml")
        .copied(s.snippet_copy.copied())
        .on_copy(|s: &mut State, tx: &mut Tx| {
            s.snippet_copy.start(tx);
            notify(s, ToastKind::Success, "Copied Cargo.toml snippet", None, tx);
        })
        .build(t);

    col().w_full().gap(20.0).child(table).child(snippet)
}

fn assistant_page(s: &State, t: &Theme) -> El {
    let mut feed = col().w_full().gap(12.0);
    for (i, msg) in s.messages.iter().enumerate() {
        let is_user = msg.role == "You";
        let card = col()
            .key(format!("msg-{i}"))
            .w_full()
            .padding(14.0)
            .gap(6.0)
            .radius(12.0)
            .fill(if is_user { t.c.muted } else { t.c.panel })
            .border(1.0, t.c.border)
            .child(text(msg.role).font(medium(t.ty.xs)).color(t.c.muted_foreground))
            .child(text(&msg.body).font(t.ty.sm).color(t.c.foreground).wrap());
        feed = feed.child(card);
    }

    if s.chat_state == ComposerState::Streaming {
        feed = feed.child(
            row()
                .key("thinking")
                .gap(10.0)
                .center_y()
                .px(4.0)
                .child(AgentSpinner::new().active(true).build(t))
                .child(Shimmer::new("Checking workspace status…").build(t)),
        );
    }

    let composer = Composer::new(&s.chat_draft)
        .state(s.chat_state)
        .placeholder("Ask about issues, releases, or themes…")
        .tool(Composer::tool_button("Auto").trailing_icon(&icons::CHEVRON_DOWN).build(t))
        .on_edit(|s: &mut State| &mut s.chat_draft)
        .on_send(|s: &mut State, tx: &mut Tx| {
            let prompt = s.chat_draft.text.trim().to_owned();
            if prompt.is_empty() {
                return;
            }
            s.chat_draft.clear();
            s.messages.push(Message { role: "You", body: prompt });
            s.chat_state = ComposerState::Streaming;
            let due = tx.clock() + 1.8;
            s.chat_reply_until = Some(due);
            tx.wake_at(due);
        })
        .on_stop(|s: &mut State, _tx: &mut Tx| {
            s.chat_reply_until = None;
            s.chat_state = ComposerState::Idle;
        })
        .build(t)
        .key("assistant-composer");

    col().w_full().max_w(680.0).gap(16.0).child(feed).child(composer)
}

fn settings_page(s: &State, t: &Theme, dark: bool) -> El {
    let general = Card::new("Workspace")
        .child(
            col()
                .w_full()
                .gap(16.0)
                .child(
                    Field::new(
                        "Workspace name",
                        Input::new(&s.workspace_input)
                            .label("Workspace name")
                            .on_edit(|s: &mut State| &mut s.workspace_input)
                            .build(t),
                    )
                    .description("Shown in the sidebar switcher and release headers.")
                    .build(t),
                )
                .child(
                    Field::new(
                        "Primary domain",
                        Input::new(&s.domain_input)
                            .label("Primary domain")
                            .on_edit(|s: &mut State| &mut s.domain_input)
                            .build(t),
                    )
                    .build(t),
                ),
        )
        .footer(
            row().w_full().justify_end().child(
                Button::new("Save changes")
                    .size(ButtonSize::Sm)
                    .on_press_tx(|s: &mut State, tx: &mut Tx| {
                        let next = s.workspace_input.text.trim();
                        if !next.is_empty() {
                            s.workspace = next.to_owned();
                        }
                        notify(s, ToastKind::Success, "Workspace settings saved", None, tx);
                    })
                    .build(t)
                    .key("save-settings"),
            ),
        )
        .build(t);

    let preferences = Card::new("Appearance & Automation")
        .child(
            col()
                .w_full()
                .gap(18.0)
                .child(
                    Switch::new(dark)
                        .label("Dark appearance")
                        .description("Override the system appearance for this window.")
                        .trailing()
                        .on_toggle(move |s: &mut State| s.dark_override = Some(!dark))
                        .build(t)
                        .key("pref-dark"),
                )
                .child(
                    Switch::new(s.neutral)
                        .label("Neutral flat palette")
                        .description("Swap Notra's violet Depth surfaces for untinted flat neutrals.")
                        .trailing()
                        .on_toggle(|s: &mut State| s.neutral = !s.neutral)
                        .build(t)
                        .key("pref-neutral"),
                )
                .child(
                    Switch::new(s.autopilot)
                        .label("Autopilot release drafts")
                        .description("Draft release notes automatically when issues are closed.")
                        .trailing()
                        .on_toggle(|s: &mut State| s.autopilot = !s.autopilot)
                        .build(t)
                        .key("pref-autopilot"),
                )
                .child(
                    Switch::new(s.require_review)
                        .label("Require review before publishing")
                        .description("Hold release drafts until a teammate approves them.")
                        .trailing()
                        .on_toggle(|s: &mut State| s.require_review = !s.require_review)
                        .build(t)
                        .key("pref-review"),
                ),
        )
        .build(t);

    col().w_full().max_w(640.0).gap(20.0).child(general).child(preferences)
}

fn overlays(s: &State, t: &Theme, dark: bool, layer: &mut Vec<El>) {
    Dialog::new("new-issue")
        .open(s.new_issue_open)
        .title("New issue")
        .description("Add a tracked item to the current release cycle.")
        .body(
            col()
                .w_full()
                .gap(14.0)
                .child(
                    Field::new(
                        "Title",
                        Input::new(&s.new_issue_title)
                            .label("Title")
                            .placeholder("Fix focus ring alignment on compact inputs")
                            .on_edit(|s: &mut State| &mut s.new_issue_title)
                            .build(t),
                    )
                    .build(t),
                )
                .child(
                    Field::new(
                        "Notes",
                        Textarea::new(&s.new_issue_notes)
                            .label("Notes")
                            .placeholder("Optional context or reproduction steps…")
                            .rows(2, 5)
                            .on_edit(|s: &mut State| &mut s.new_issue_notes)
                            .build(t),
                    )
                    .build(t),
                )
                .child(
                    Field::new(
                        "Priority",
                        SegmentedControl::new("new-issue-priority")
                            .label("Priority")
                            .size(SegmentedControlSize::Sm)
                            .option("high", "High")
                            .option("normal", "Normal")
                            .option("low", "Low")
                            .selected(s.new_issue_priority.id())
                            .on_select(|s: &mut State, id| s.new_issue_priority = Priority::from_id(id))
                            .build(t),
                    )
                    .build(t),
                ),
        )
        .action(
            Button::new("Cancel")
                .variant(ButtonVariant::Outline)
                .on_press(|s: &mut State| s.new_issue_open = false)
                .build(t),
        )
        .action(
            Button::new("Create issue")
                .on_press_tx(|s: &mut State, tx: &mut Tx| {
                    let title = s.new_issue_title.text.trim().to_owned();
                    if title.is_empty() {
                        notify(s, ToastKind::Warning, "Enter a title first", None, tx);
                        return;
                    }
                    let id = s.next_issue_id;
                    s.next_issue_id += 1;
                    s.issues.insert(0, Issue { id, title: title.clone(), priority: s.new_issue_priority, done: false });
                    s.new_issue_title = TextEdit::new("");
                    s.new_issue_notes = TextEdit::new("");
                    s.new_issue_open = false;
                    s.page = "issues".into();
                    notify(s, ToastKind::Success, format!("Created issue #{id}"), Some(title), tx);
                })
                .build(t)
                .key("create-issue"),
        )
        .on_close(|s: &mut State| s.new_issue_open = false)
        .build(t, layer);

    CommandDialog::new(
        Command::new("workbench-cmdk", &s.palette, commands(dark, s.neutral, s.sidebar_collapsed), |s: &mut State| {
            &mut s.palette
        })
        .placeholder("Type a command or jump to a page…")
        .on_run(move |s: &mut State, id| {
            s.palette_open = false;
            match id {
                "go-overview" => s.page = "overview".into(),
                "go-issues" => s.page = "issues".into(),
                "go-releases" => s.page = "releases".into(),
                "go-assistant" => s.page = "assistant".into(),
                "go-settings" => s.page = "settings".into(),
                "new-issue" => s.new_issue_open = true,
                "toggle-dark" => s.dark_override = Some(!dark),
                "toggle-neutral" => s.neutral = !s.neutral,
                "toggle-sidebar" => s.sidebar_collapsed = !s.sidebar_collapsed,
                _ => {}
            }
        }),
    )
    .open(s.palette_open)
    .on_close(|s: &mut State| s.palette_open = false)
    .build(t, layer);

    let mut region = ToastRegion::new().on_hover_change(|s: &mut State, over, tx| toast_hover(&mut s.toasts, over, tx));
    for entry in s.toasts.entries() {
        let id = entry.id;
        let note = &entry.options;
        let mut toast = Toast::new(format!("toast-{id}"), &note.title)
            .kind(note.kind)
            .stacked_in(&s.toasts, id)
            .on_close(move |s: &mut State, tx: &mut Tx| toast_dismiss(&mut s.toasts, Some(id), tx));
        if let Some(desc) = &note.description {
            toast = toast.description(desc);
        }
        region = region.toast(toast.build(t));
    }
    layer.push(region.build(t));
}

fn page_title(page: &str) -> &'static str {
    match page {
        "issues" => "Issues",
        "releases" => "Releases",
        "assistant" => "Assistant",
        "settings" => "Settings",
        _ => "Overview",
    }
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = s.dark_override.unwrap_or_else(|| cx.system_dark());
    let t = if s.neutral { Theme::neutral(dark) } else { Theme::notra(dark) };
    let mut layer = Vec::new();

    overlays(s, &t, dark, &mut layer);

    let lights = cx.titlebar_inset() > 0.0;
    let body = match s.page.as_str() {
        "issues" => issues_page(s, &t),
        "releases" => releases_page(s, &t, &mut layer),
        "assistant" => assistant_page(s, &t),
        "settings" => settings_page(s, &t, dark),
        _ => overview_page(s, &t),
    };

    let header = row()
        .w_full()
        .h(52.0)
        .px(24.0)
        .center_y()
        .justify_between()
        .border_sides([0.0, 0.0, 1.0, 0.0], t.c.border)
        .child(text(page_title(&s.page)).font(medium(t.ty.sm)).color(t.c.foreground))
        .child(
            Button::new("New issue")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Xs)
                .icon(&icons::PLUS)
                .on_press(|s: &mut State| s.new_issue_open = true)
                .build(&t)
                .key("header-new-issue"),
        );

    let content = sidebar_inset(&t).child(header).child(
        col().w_full().padding(24.0).child(body).scroll(ScrollSpec { stick_bottom: false }).grow(1.0).min_h(0.0),
    );

    let shell = row()
        .key("workbench")
        .w_full()
        .h_full()
        .fill(t.c.sidebar)
        .pt(if lights { 28.0 } else { 0.0 })
        .child(sidebar(s, &t, dark, &mut layer))
        .child(content);

    notra_ui::root(shell, layer)
}

fn main() {
    rune::prewarm_gpu();
    rune::App::new(AppSpec::<State> {
        min_size: Some((780.0, 520.0)),
        scenes: SCENES,
        poll: Some(poll),
        on_key: Some(on_key),
        ..AppSpec::new("Notra Workbench", (1080.0, 760.0), init, view)
    })
    .run();
}
