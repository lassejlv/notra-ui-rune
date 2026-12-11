//! Gallery page: Package Command.

use notra_ui::{PackageCommand, PackageCommandCopy, PackageCommandManager, Theme};
use rune::{El, Tx, col};

use crate::frame::{page, section, specimen};
use crate::{Scene, State};

#[derive(Default)]
pub struct Demo {
    /// One choice for every command on the page, as a docs site keeps it.
    pub manager: PackageCommandManager,
    pub install: PackageCommandCopy,
    pub init: PackageCommandCopy,
    pub run: PackageCommandCopy,
}

pub const SCENES: &[Scene] = &[
    ("package_command_pnpm", |s| {
        s.page = "package_command";
        s.package_command.manager = PackageCommandManager::Pnpm;
    }),
    ("package_command_copied", |s| {
        s.page = "package_command";
        s.package_command.install = copied();
    }),
];

/// A confirmation that is showing, for a still render.
fn copied() -> PackageCommandCopy {
    let mut copy = PackageCommandCopy::default();
    let mut tx = Tx::default();
    copy.start(&mut tx);
    copy
}

/// Ends the "Copied" confirmations when their time is up. True when one ended.
pub fn poll(s: &mut State, clock: f64) -> bool {
    let d = &mut s.package_command;
    d.install.poll(clock) | d.init.poll(clock) | d.run.poll(clock)
}

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let d = &s.package_command;
    let pick = |s: &mut State, m: PackageCommandManager| s.package_command.manager = m;

    let install = PackageCommand::new("install", "npm install @usenotra/sdk")
        .manager(d.manager)
        .on_manager(pick)
        .copied(d.install.copied())
        .on_copy(|s: &mut State, tx: &mut Tx| s.package_command.install.start(tx))
        .build(t);
    let init = PackageCommand::new("init", "npx shadcn@latest add @notra/google-ai-overview")
        .manager(d.manager)
        .on_manager(pick)
        .copied(d.init.copied())
        .on_copy(|s: &mut State, tx: &mut Tx| s.package_command.init.start(tx))
        .build(t);
    let run = PackageCommand::new("run", "npm run dev")
        .manager(d.manager)
        .on_manager(pick)
        .copied(d.run.copied())
        .on_copy(|s: &mut State, tx: &mut Tx| s.package_command.run.start(tx))
        .build(t);

    page(t, "Package Command", "A copyable install command with tabs for bun, pnpm, yarn and npm. One choice follows every command on the page.")
        .child(section(t, "Install").child(specimen(t, col().w(528.0).gap(16.0).child(install).child(init))))
        .child(section(t, "Scripts").child(specimen(t, col().w(528.0).child(run))))
}
