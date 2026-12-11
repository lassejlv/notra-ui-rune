//! Gallery page: Code Block.

use notra_ui::{CodeBlock, CodeBlockCopy, CodeBlockLanguage, CodeBlockSyntax, CodeBlockTab, Theme};
use rune::{El, Tx, col};

use crate::frame::{page, section, specimen};
use crate::{Scene, State};

#[derive(Default)]
pub struct Demo {
    pub framework: usize,
    pub proxy: CodeBlockCopy,
    pub tabs: CodeBlockCopy,
    pub token: CodeBlockCopy,
    pub json: CodeBlockCopy,
}

pub const SCENES: &[Scene] = &[("code_block_astro", |s| {
    s.page = "code_block";
    s.code_block.framework = 1;
})];

/// Ends the "Copied" confirmations when their time is up. True when one ended.
pub fn poll(s: &mut State, clock: f64) -> bool {
    let d = &mut s.code_block;
    d.proxy.poll(clock) | d.tabs.poll(clock) | d.token.poll(clock) | d.json.poll(clock)
}

const PROXY: &str = r#"import { notraGeo } from "@usenotra/geo/next";

// Reports AI crawler visits to Notra.
export const proxy = notraGeo({
  token: process.env.NOTRA_GEO_TOKEN,
  sampleRate: 0.5,
});

export const config = { matcher: ["/((?!_next|api).*)"] };"#;

const NEXT: &str = r#"import { NotraAnalytics } from "@usenotra/geo/next";

export default function RootLayout({ children }) {
  return (
    <html lang="en">
      <body>
        {children}
        <NotraAnalytics />
      </body>
    </html>
  );
}"#;

const ASTRO: &str = r#"import { defineConfig } from "astro/config";
import notra from "@usenotra/geo/astro";

export default defineConfig({
  integrations: [notra({ token: import.meta.env.NOTRA_GEO_TOKEN })],
});"#;

const JSON: &str = r#"{
  "name": "changelog",
  "schedule": "0 9 * * 1",
  "sources": ["github", "linear"],
  "publish": false
}"#;

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let d = &s.code_block;
    let file = CodeBlock::new("proxy", PROXY)
        .filename("proxy.ts")
        .copied(d.proxy.copied())
        .on_copy(|s: &mut State, tx: &mut Tx| s.code_block.proxy.start(tx))
        .build(t);

    let (code, name) = if d.framework == 0 { (NEXT, "app/layout.tsx") } else { (ASTRO, "astro.config.mjs") };
    let tabbed = CodeBlock::new("framework", code)
        .tabs([CodeBlockTab::new("next", "Next.js"), CodeBlockTab::new("astro", "Astro")], d.framework)
        .on_tab(|s: &mut State, i, _| s.code_block.framework = i)
        .filename(name)
        .copied(d.tabs.copied())
        .on_copy(|s: &mut State, tx: &mut Tx| s.code_block.tabs.start(tx))
        .build(t);

    let command = CodeBlock::new("token", "NOTRA_GEO_TOKEN=geo_live_8f2c41d09a7e")
        .command()
        .copied(d.token.copied())
        .on_copy(|s: &mut State, tx: &mut Tx| s.code_block.token.start(tx))
        .build(t);

    let quiet = CodeBlock::new("workflow", JSON)
        .filename("workflow.json")
        .label("Workflow")
        .language(CodeBlockLanguage::Script)
        .syntax(CodeBlockSyntax::neutral(t))
        .copied(d.json.copied())
        .on_copy(|s: &mut State, tx: &mut Tx| s.code_block.json.start(tx))
        .build(t);

    page(t, "Code Block", "A filename or tabs on the grey shell, highlighted code on the lifted card and a copy button in its corner.")
        .child(section(t, "Filename").child(specimen(t, col().w(560.0).child(file))))
        .child(section(t, "Tabs").child(specimen(t, col().w(560.0).child(tabbed))))
        .child(section(t, "Command").child(specimen(t, col().w(560.0).child(command))))
        .child(section(t, "Neutral highlighting").child(specimen(t, col().w(560.0).child(quiet))))
}
