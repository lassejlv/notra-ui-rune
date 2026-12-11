//! Gallery page: Command.

use notra_ui::{Button, ButtonVariant, Command, CommandDialog, CommandGroup, CommandItem, CommandState, Theme, icons};
use rune::{El, KeyEvent, Tx, col, text};

use crate::frame::{caption, page, section, specimen};
use crate::{Scene, State};

pub struct Demo {
    pub inline: CommandState,
    pub projects: CommandState,
    pub project: String,
    pub repos: CommandState,
    pub loading: bool,
    pub palette: CommandState,
    pub open: bool,
    pub last: Option<String>,
}

impl Default for Demo {
    fn default() -> Self {
        Demo {
            inline: CommandState::default(),
            projects: CommandState::default(),
            project: "notra".into(),
            repos: CommandState::default(),
            loading: false,
            palette: CommandState::default(),
            open: false,
            last: None,
        }
    }
}

pub const SCENES: &[Scene] = &[
    ("command_dialog", |s| {
        s.page = "command";
        s.command.open = true;
        s.command.palette.reset();
    }),
    ("command_loading", |s| {
        s.page = "command";
        s.command.loading = true;
    }),
];

/// ⌘K (Ctrl K off a Mac) opens and closes the palette while the Command page shows. The gallery's
/// `on_key` calls this.
pub fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if s.page != "command" || !Command::is_shortcut(ev, tx) {
        return false;
    }
    s.command.open = !s.command.open;
    if s.command.open {
        s.command.palette.reset();
    }
    true
}

fn commands() -> Vec<CommandGroup> {
    vec![
        CommandGroup::new("Create").item(
            CommandItem::new("new-post", "New changelog post")
                .icon(&icons::PLUS)
                .description("Draft from this week's merged pull requests")
                .shortcut("C"),
        ),
        CommandGroup::new("Navigate")
            .item(CommandItem::new("sites", "Go to Sites").icon(&icons::GLOBE))
            .item(
                CommandItem::new("github", "Connect GitHub")
                    .icon(&icons::GIT_BRANCH)
                    .description("Generate posts from new releases"),
            ),
        CommandGroup::new("Account")
            .separated()
            .item(CommandItem::new("organization", "Switch organization").icon(&icons::BUILDING).shortcut("⌘O"))
            .item(CommandItem::new("theme", "Toggle theme").icon(&icons::MOON).shortcut("D").keywords(["dark mode", "light mode"])),
    ]
}

const PROJECTS: &[(&str, &str)] = &[("notra", "Notra"), ("docs", "Notra Docs"), ("sites", "Notra Sites")];

const REPOS: &[(&str, &str)] = &[
    ("usenotra/notra", "Updated 2 hours ago"),
    ("usenotra/docs", "Updated yesterday"),
    ("usenotra/sites-themes", "Updated 3 days ago"),
    ("usenotra/geo", "Updated last week"),
];

pub fn view(s: &State, t: &Theme, layer: &mut Vec<El>) -> El {
    let d = &s.command;

    let inline = Command::new("inline", &d.inline, commands(), |s: &mut State| &mut s.command.inline)
        .on_run(|s: &mut State, id| s.command.last = Some(id.to_owned()))
        .width(448.0)
        .build(t);
    let ran = match &d.last {
        Some(id) => format!("Ran “{id}”."),
        None => "Type to filter; Up, Down and Return work from the field.".to_owned(),
    };

    let projects = Command::new(
        "projects",
        &d.projects,
        [CommandGroup::new("Projects").items(PROJECTS.iter().map(|(id, label)| {
            CommandItem::new(*id, *label).icon(&icons::FOLDER).checked(d.project == *id)
        }))],
        |s: &mut State| &mut s.command.projects,
    )
    .placeholder("Switch project…")
    .on_run(|s: &mut State, id| s.command.project = id.to_owned())
    .width(384.0)
    .build(t);

    let repos = Command::new(
        "repos",
        &d.repos,
        if d.loading {
            Vec::new()
        } else {
            vec![CommandGroup::new("Repositories").items(
                REPOS.iter().map(|(name, at)| CommandItem::new(*name, *name).icon(&icons::GIT_BRANCH).description(*at)),
            )]
        },
        |s: &mut State| &mut s.command.repos,
    )
    .placeholder("Search repositories…")
    .empty("No repositories found.")
    .loading(d.loading.then_some("Loading repositories…"))
    .width(448.0)
    .build(t);
    let reload = Button::new(if d.loading { "Show results" } else { "Show loading" })
        .variant(ButtonVariant::Outline)
        .on_press(|s: &mut State| s.command.loading = !s.command.loading)
        .build(t);

    CommandDialog::new(
        Command::new("cmdk", &d.palette, commands(), |s: &mut State| &mut s.command.palette).on_run(|s: &mut State, id| {
            s.command.last = Some(id.to_owned());
            s.command.open = false;
        }),
    )
    .open(d.open)
    .on_close(|s: &mut State| s.command.open = false)
    .build(t, layer);
    // A search-shaped button that opens the palette, with the shortcut on it.
    let opener = Button::new("Search…")
        .variant(ButtonVariant::Outline)
        .icon(&icons::SEARCH)
        .kbd("⌘K")
        .on_press(|s: &mut State| {
            s.command.open = true;
            s.command.palette.reset();
        })
        .build(t)
        .key("open-palette");
    let dialog = col().gap(12.0).center().child(opener).child(caption(t, "Press ⌘K or Ctrl K to open it."));

    page(t, "Command", "A command palette with the item highlight of the dropdown menus, inline or in a dialog that opens with ⌘K.")
        .child(section(t, "Overview").child(specimen(t, col().gap(12.0).center().child(inline).child(text(ran).font(t.ty.xs).color(t.c.muted_foreground)))))
        .child(section(t, "Checked items").child(specimen(t, projects)))
        .child(section(t, "Loading and empty").child(specimen(t, col().gap(12.0).center().child(repos).child(reload))))
        .child(section(t, "Dialog").child(specimen(t, dialog)))
}
