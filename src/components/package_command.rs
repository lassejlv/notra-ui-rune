//! Package Command: an install command with tabs for bun, pnpm, yarn and npm, and a quiet copy
//! button.

use rune::{El, Icon, Span, StateAccess, Tx, col, rich, row};
use rune_headless::{Acts, ItemHandler};

use crate::icons;
use crate::theme::Theme;

use super::card::{card_panel, card_shell};
use super::code_block::{CodeBlockCopy, CodeBlockTab, CopyButton, code_block_tabs};

/// The "Copied" confirmation of a Package Command's copy button: the same state a Code Block
/// uses. See [`CodeBlockCopy`].
pub type PackageCommandCopy = CodeBlockCopy;

/// The package managers a [`PackageCommand`] has a tab for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PackageCommandManager {
    #[default]
    Bun,
    Pnpm,
    Yarn,
    Npm,
}

impl PackageCommandManager {
    /// Every manager, in tab order.
    pub const ALL: [PackageCommandManager; 4] = [
        PackageCommandManager::Bun,
        PackageCommandManager::Pnpm,
        PackageCommandManager::Yarn,
        PackageCommandManager::Npm,
    ];

    /// The manager's name as its command spells it.
    pub fn name(self) -> &'static str {
        match self {
            PackageCommandManager::Bun => "bun",
            PackageCommandManager::Pnpm => "pnpm",
            PackageCommandManager::Yarn => "yarn",
            PackageCommandManager::Npm => "npm",
        }
    }

    /// The manager named `name`, if there is one.
    pub fn from_name(name: &str) -> Option<PackageCommandManager> {
        Self::ALL.into_iter().find(|m| m.name() == name)
    }

    fn icon(self) -> &'static Icon {
        match self {
            PackageCommandManager::Bun => &icons::PACKAGE_BUN,
            PackageCommandManager::Pnpm => &icons::PACKAGE_PNPM,
            PackageCommandManager::Yarn => &icons::PACKAGE_YARN,
            PackageCommandManager::Npm => &icons::PACKAGE_NPM,
        }
    }
}

/// An npm command as `manager` writes it: `npm install` becomes `bun add`, `npx` becomes
/// `pnpm dlx`, and so on. A command npm doesn't start is returned as it is.
pub fn package_command_convert(command: &str, manager: PackageCommandManager) -> String {
    use PackageCommandManager::{Bun, Npm, Pnpm, Yarn};
    // Longest prefixes first, so `npx create-` wins over `npx`.
    let rules: [(&str, [&str; 3]); 5] = [
        ("npm install", ["bun add", "pnpm add", "yarn add"]),
        ("npx create-", ["bun create ", "pnpm create ", "yarn create "]),
        ("npm create", ["bun create", "pnpm create", "yarn create"]),
        ("npx", ["bunx --bun", "pnpm dlx", "yarn dlx"]),
        ("npm run", ["bun run", "pnpm", "yarn"]),
    ];
    let slot = match manager {
        Npm => return command.to_owned(),
        Bun => 0,
        Pnpm => 1,
        Yarn => 2,
    };
    for (from, to) in rules {
        if let Some(rest) = command.strip_prefix(from) {
            return format!("{}{rest}", to[slot]);
        }
    }
    command.to_owned()
}

/// An install command shown for one package manager at a time.
/// A package-manager install bar with tabs and a copy button.
///
/// ```
/// use notra_ui::{PackageCommand, Theme};
///
/// let t = Theme::notra(false);
/// let _el = PackageCommand::new("install", "add notra-ui").build(&t);
/// ```
#[must_use]
pub struct PackageCommand {
    key: String,
    command: String,
    manager: PackageCommandManager,
    on_manager: Option<ItemHandler>,
    copied: bool,
    acts: Acts,
}

impl PackageCommand {
    /// A block keyed `key` for `command`, written for npm (`npm install notra`, `npx notra init`).
    pub fn new(key: impl Into<String>, command: impl Into<String>) -> PackageCommand {
        PackageCommand {
            key: key.into(),
            command: command.into(),
            manager: PackageCommandManager::default(),
            on_manager: None,
            copied: false,
            acts: Acts::default(),
        }
    }

    /// The manager whose tab is active. Keep it in state (and in the app's preferences) so every
    /// command on screen follows the last choice.
    pub fn manager(mut self, manager: PackageCommandManager) -> Self {
        self.manager = manager;
        self
    }

    /// Called with the manager whose tab was chosen.
    pub fn on_manager<S: 'static>(mut self, f: impl Fn(&mut S, PackageCommandManager) + 'static) -> Self {
        self.on_manager = Some(std::rc::Rc::new(move |s: StateAccess<'_>, i: usize, _: &str, _: &mut Tx| {
            if let (Some(s), Some(m)) = (s.cast::<S>(), PackageCommandManager::ALL.get(i)) {
                f(s, *m);
            }
        }));
        self
    }

    /// Show the copy button's check mark. See [`PackageCommandCopy`].
    pub fn copied(mut self, copied: bool) -> Self {
        self.copied = copied;
        self
    }

    /// Called after the copy button wrote the command to the clipboard.
    pub fn on_copy<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.press_tx(f);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.c;
        let command = package_command_convert(&self.command, self.manager);
        let copy_key = format!("{}-copy", self.key);
        let selected = PackageCommandManager::ALL.iter().position(|m| *m == self.manager).unwrap_or(0);
        let tabs = PackageCommandManager::ALL.map(|m| CodeBlockTab::new(m.name(), m.name()).icon(m.icon()));
        let tabs = code_block_tabs(t, &self.key, "Package manager", tabs.into(), selected, self.on_manager);

        // The prompt is decoration: muted, and left out of what a reader hears and of the copy.
        let line = format!("$ {command}");
        let code = rich(line, vec![Span::new(0, 1).color(c.muted_foreground)])
            .key("command")
            .font(t.ty.code)
            .color(c.foreground)
            .nowrap()
            .selectable(true)
            .label(command.clone());
        let panel = card_panel(t, row().key("panel").w_full().h(44.0).pl(15.0).pr(7.0).gap(8.0).center_y())
            .child(row().grow(1.0).min_w(0.0).clip_fade(0.0, 0.0, 16.0, 0.0).child(code))
            .child(
                CopyButton {
                    side: 32.0,
                    glyph: 15.0,
                    radius: 10.0,
                    content: command,
                    label: "command",
                    copied: self.copied,
                    acts: self.acts,
                }
                .build(t)
                .key(copy_key),
            );

        card_shell(t, col().key(self.key).w_full().min_w(0.0).px(3.0).pt(1.0).pb(3.0).gap(4.0))
            .child(row().key("tabs").w_full().px(12.0).child(tabs))
            .child(panel)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    #[derive(Default)]
    struct App {
        manager: PackageCommandManager,
        copy: PackageCommandCopy,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        col().w_full().padding(20.0).child(
            PackageCommand::new("install", "npm install notra")
                .manager(s.manager)
                .on_manager(|s: &mut App, m| s.manager = m)
                .copied(s.copy.copied())
                .on_copy(|s: &mut App, tx: &mut Tx| s.copy.start(tx))
                .build(&t),
        )
    }

    fn tap(rt: &mut Runtime<App>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element keyed {key:?}"));
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..20 {
            rt.frame(1.0 / 60.0);
        }
    }

    #[test]
    fn commands_convert_for_each_manager() {
        use PackageCommandManager::{Bun, Npm, Pnpm, Yarn};
        assert_eq!(package_command_convert("npm install notra", Bun), "bun add notra");
        assert_eq!(package_command_convert("npm install notra", Npm), "npm install notra");
        assert_eq!(package_command_convert("npx notra init", Pnpm), "pnpm dlx notra init");
        assert_eq!(package_command_convert("npx create-next-app", Yarn), "yarn create next-app");
        assert_eq!(package_command_convert("npm run dev", Pnpm), "pnpm dev");
        assert_eq!(package_command_convert("git status", Bun), "git status");
    }

    #[test]
    fn a_tab_picks_its_manager_and_the_command_follows() {
        let mut rt = Runtime::new(App::default(), view, (560.0, 160.0), Env::new(false, 2.0));
        rt.frame(0.0);
        assert!(rt.accessibility_json().to_string().contains("bun add notra"));
        tap(&mut rt, "install-tabs-tab-1");
        assert_eq!(rt.state.manager, PackageCommandManager::Pnpm);
        assert!(rt.accessibility_json().to_string().contains("pnpm add notra"));
    }

    #[test]
    fn copy_confirms() {
        let mut rt = Runtime::new(App::default(), view, (560.0, 160.0), Env::new(false, 2.0));
        rt.frame(0.0);
        tap(&mut rt, "install-copy");
        assert!(rt.state.copy.copied());
        assert!(rt.accessibility_json().to_string().contains("command copied"));
    }
}
