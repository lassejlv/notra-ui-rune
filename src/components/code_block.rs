//! Code Block: a filename or tabs on the grey shell, highlighted code on the lifted card and a
//! quiet copy button, plus a one-line command variant.

use rune::{Color, El, Icon, Span, StateAccess, TextStyle, Tx, TxHandler, col, el, icon, oklch, rich, row, text};
use rune_headless::{self as headless, Acts, ItemHandler};

use crate::icons;
use crate::theme::{Theme, css, ease};

use super::card::{card_panel, card_shell};

/// Seconds a copy button shows its check mark after a copy.
pub const CODE_BLOCK_COPIED_SECS: f64 = 1.5;

/// The "Copied" confirmation of a copy button, kept in the app's state. Call [`Self::start`]
/// from the component's `on_copy` handler and [`Self::poll`] from `AppSpec::poll`; pass
/// [`Self::copied`] to the component.
///
/// ```
/// use notra_ui::CodeBlockCopy;
///
/// #[derive(Default)]
/// struct App { copy: CodeBlockCopy }
///
/// fn poll(s: &mut App, clock: f64, _: &mut rune::Tx) -> bool {
///     s.copy.poll(clock)
/// }
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CodeBlockCopy {
    until: Option<f64>,
}

impl CodeBlockCopy {
    /// Whether the confirmation is showing.
    pub fn copied(&self) -> bool {
        self.until.is_some()
    }

    /// Show the confirmation for [`CODE_BLOCK_COPIED_SECS`] and ask for a wake when it ends.
    pub fn start(&mut self, tx: &mut Tx) {
        let due = tx.clock() + CODE_BLOCK_COPIED_SECS;
        self.until = Some(due);
        tx.wake_at(due);
    }

    /// Ends the confirmation once `clock` passes its deadline. True when it just ended, which
    /// is what `AppSpec::poll` returns to redraw.
    pub fn poll(&mut self, clock: f64) -> bool {
        match self.until {
            Some(due) if clock >= due => {
                self.until = None;
                true
            }
            _ => false,
        }
    }
}

/// The colours of highlighted code. Notra's own are [`CodeBlockSyntax::notra`]; an app with its
/// own palette fills the struct itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CodeBlockSyntax {
    /// Plain names.
    pub identifier: Color,
    pub keyword: Color,
    pub string: Color,
    pub comment: Color,
    /// Object keys and members after a dot.
    pub property: Color,
    /// The command at the start of a shell line.
    pub entity: Color,
    /// Capitalised names and numbers.
    pub class: Color,
    /// Punctuation and operators.
    pub sign: Color,
}

impl CodeBlockSyntax {
    /// Notra's highlight colours (the `--sh-*` variables) for one appearance.
    pub fn notra(dark: bool) -> CodeBlockSyntax {
        if dark {
            CodeBlockSyntax {
                identifier: oklch(0.86, 0.01, 265.0),
                keyword: oklch(0.76, 0.15, 330.0),
                string: oklch(0.79, 0.13, 150.0),
                comment: oklch(0.6, 0.02, 265.0),
                property: oklch(0.76, 0.12, 30.0),
                entity: oklch(0.78, 0.11, 255.0),
                class: oklch(0.78, 0.11, 255.0),
                sign: oklch(0.66, 0.01, 265.0),
            }
        } else {
            CodeBlockSyntax {
                identifier: oklch(0.42, 0.02, 265.0),
                keyword: oklch(0.55, 0.19, 320.0),
                string: oklch(0.52, 0.12, 155.0),
                comment: oklch(0.65, 0.02, 265.0),
                property: oklch(0.55, 0.15, 25.0),
                entity: oklch(0.55, 0.13, 265.0),
                class: oklch(0.55, 0.13, 265.0),
                sign: oklch(0.62, 0.01, 265.0),
            }
        }
    }

    /// Highlighting without hue, from the theme's own text colours: for a product whose chrome
    /// stays neutral.
    pub fn neutral(t: &Theme) -> CodeBlockSyntax {
        let c = &t.c;
        CodeBlockSyntax {
            identifier: c.foreground,
            keyword: c.foreground,
            string: c.subtle_foreground,
            comment: c.muted_foreground.alpha(0.8),
            property: c.foreground,
            entity: c.foreground,
            class: c.foreground,
            sign: c.muted_foreground,
        }
    }
}

/// What kind of source a [`CodeBlock`] highlights.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeBlockLanguage {
    /// JavaScript, TypeScript, JSON and code shaped like them: `//` and `/* */` comments.
    #[default]
    Script,
    /// Shell commands and env files: `#` comments.
    Shell,
    /// No highlighting.
    Plain,
}

const KEYWORDS: &[&str] = &[
    "as",
    "async",
    "await",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "default",
    "delete",
    "do",
    "else",
    "enum",
    "export",
    "extends",
    "false",
    "finally",
    "fn",
    "for",
    "from",
    "function",
    "if",
    "impl",
    "implements",
    "import",
    "in",
    "instanceof",
    "interface",
    "let",
    "match",
    "mut",
    "new",
    "null",
    "of",
    "pub",
    "return",
    "static",
    "struct",
    "super",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "type",
    "typeof",
    "undefined",
    "use",
    "var",
    "void",
    "while",
    "yield",
];

/// Colour spans for `code`: comments, strings, numbers, keywords, members, capitalised names and
/// punctuation. Ranges are byte offsets into `code`, as [`rune::rich`] takes them.
pub fn code_block_highlight(code: &str, language: CodeBlockLanguage, syntax: &CodeBlockSyntax) -> Vec<Span> {
    if language == CodeBlockLanguage::Plain {
        return Vec::new();
    }
    let b = code.as_bytes();
    let mut spans = Vec::new();
    let mut push = |from: usize, to: usize, color: Color| spans.push(Span::new(from, to).color(color));
    let ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c >= 0x80;
    let mut i = 0;
    // The last byte that wasn't white space, to tell a member (`a.b`) from a name.
    let mut prev = 0u8;
    while i < b.len() {
        let c = b[i];
        let start = i;
        let line_comment = match language {
            CodeBlockLanguage::Shell => c == b'#',
            _ => c == b'/' && b.get(i + 1) == Some(&b'/'),
        };
        if line_comment {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            push(start, i, syntax.comment);
        } else if language == CodeBlockLanguage::Script && c == b'/' && b.get(i + 1) == Some(&b'*') {
            i += 2;
            while i < b.len() && !(b[i] == b'*' && b.get(i + 1) == Some(&b'/')) {
                i += 1;
            }
            i = (i + 2).min(b.len());
            push(start, i, syntax.comment);
        } else if c == b'"' || c == b'\'' || c == b'`' {
            i += 1;
            while i < b.len() && b[i] != c && (c == b'`' || b[i] != b'\n') {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i = (i + 1).min(b.len());
            // A quoted object key reads as a property, as in JSON.
            let key = language == CodeBlockLanguage::Script && next_solid(b, i) == Some(b':') && prev != b'?';
            push(start, i, if key { syntax.property } else { syntax.string });
            prev = c;
        } else if c.is_ascii_digit() {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'.' || b[i] == b'_') {
                i += 1;
            }
            push(start, i, syntax.class);
            prev = c;
        } else if ident(c) {
            while i < b.len() && ident(b[i]) {
                i += 1;
            }
            let word = &code[start..i];
            let next = next_solid(b, i);
            let color = if language == CodeBlockLanguage::Shell {
                // `NAME=value` and the command at the start of a line.
                if next == Some(b'=') && b.get(i) == Some(&b'=') {
                    syntax.property
                } else if start == 0 || matches!(prev, b'\n' | b'|' | b';' | b'&' | 0) {
                    syntax.entity
                } else {
                    syntax.identifier
                }
            } else if prev == b'.' {
                if c.is_ascii_uppercase() { syntax.class } else { syntax.property }
            } else if KEYWORDS.contains(&word) {
                syntax.keyword
            } else if c.is_ascii_uppercase() {
                syntax.class
            } else {
                syntax.identifier
            };
            push(start, i, color);
            prev = b[i - 1];
        } else if c.is_ascii_whitespace() {
            i += 1;
            if c == b'\n' && language == CodeBlockLanguage::Shell {
                prev = b'\n';
            }
        } else {
            // One punctuation character; multi-byte characters keep the plain text colour.
            i += 1;
            if c.is_ascii() {
                push(start, i, syntax.sign);
            }
            prev = c;
        }
    }
    spans
}

fn next_solid(b: &[u8], from: usize) -> Option<u8> {
    b[from.min(b.len())..].iter().copied().find(|c| !matches!(c, b' ' | b'\t'))
}

/// One tab in a [`CodeBlock`] header.
#[derive(Clone, Debug)]
pub struct CodeBlockTab {
    id: String,
    label: String,
    icon: Option<&'static Icon>,
}

impl CodeBlockTab {
    /// A tab with a stable `id` and the `label` it shows.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> CodeBlockTab {
        CodeBlockTab { id: id.into(), label: label.into(), icon: None }
    }

    /// An icon before the label.
    pub fn icon(mut self, glyph: &'static Icon) -> Self {
        self.icon = Some(glyph);
        self
    }
}

/// The quiet square copy button the code surfaces share: the copy glyph, which swaps for a check
/// while `copied`. A press writes `content` to the clipboard, then runs `acts`.
pub(crate) struct CopyButton<'a> {
    pub(crate) side: f32,
    pub(crate) glyph: f32,
    pub(crate) radius: f32,
    pub(crate) content: String,
    pub(crate) label: &'a str,
    pub(crate) copied: bool,
    pub(crate) acts: Acts,
}

impl CopyButton<'_> {
    pub(crate) fn build(self, t: &Theme) -> El {
        let c = &t.c;
        let (side, glyph) = (self.side, self.glyph);
        // Notra: `transition-[opacity,scale] duration-150` on each glyph, and `transition-colors`
        // on the button, both on Tailwind's default curve.
        let fade = css(150.0, ease::IN_OUT);
        let swap = |glyph_el: El, shown: bool| {
            glyph_el
                .absolute((side - glyph) / 2.0, (side - glyph) / 2.0)
                .opacity(if shown { 1.0 } else { 0.0 })
                .scale(if shown { 1.0 } else { 0.5 })
                .opacity_motion(fade)
                .scale_motion(fade)
                .a11y_hidden()
        };
        let e = row()
            .size(side, side)
            .radius(self.radius)
            .hover_fill(c.muted)
            .hover_motion(fade, fade)
            .child(swap(
                icon(&icons::COPY, glyph).key("copy-glyph").color(c.muted_foreground).group_color(c.foreground),
                !self.copied,
            ))
            .child(swap(icon(&icons::CHECK, glyph).key("copied-glyph").color(c.foreground), self.copied))
            .hover_group_pointer();
        let name = if self.copied { format!("{} copied", self.label) } else { format!("Copy {}", self.label) };
        let content = self.content;
        let button = headless::Button::new(t.focus_ring(e))
            .label(name)
            .on_press(TxHandler::any(move |tx: &mut Tx| tx.copy(content.clone())))
            .build();
        // The app's handlers run after the clipboard write.
        self.acts.apply(button, true)
    }
}

/// A block of source code in Notra's dualtone frame.
#[must_use]
pub struct CodeBlock {
    key: String,
    code: String,
    filename: Option<String>,
    tabs: Vec<CodeBlockTab>,
    selected: usize,
    on_tab: Option<ItemHandler>,
    header_end: Option<El>,
    command: bool,
    label: Option<String>,
    wrap: bool,
    language: CodeBlockLanguage,
    syntax: Option<CodeBlockSyntax>,
    spans: Option<Vec<Span>>,
    copied: bool,
    acts: Acts,
}

impl CodeBlock {
    /// A block keyed `key` that shows and copies `code`.
    pub fn new(key: impl Into<String>, code: impl Into<String>) -> CodeBlock {
        CodeBlock {
            key: key.into(),
            code: code.into(),
            filename: None,
            tabs: Vec::new(),
            selected: 0,
            on_tab: None,
            header_end: None,
            command: false,
            label: None,
            wrap: false,
            language: CodeBlockLanguage::Script,
            syntax: None,
            spans: None,
            copied: false,
            acts: Acts::default(),
        }
    }

    /// A file name in the header: on the left, or on the right when there are tabs.
    pub fn filename(mut self, name: impl Into<String>) -> Self {
        self.filename = Some(name.into());
        self
    }

    /// A tab switcher in the header, with the tab at `selected` active.
    pub fn tabs(mut self, tabs: impl IntoIterator<Item = CodeBlockTab>, selected: usize) -> Self {
        self.tabs = tabs.into_iter().collect();
        self.selected = selected;
        self
    }

    /// Called with a tab's index and id when it is chosen.
    pub fn on_tab<S: 'static>(mut self, f: impl Fn(&mut S, usize, &str) + 'static) -> Self {
        self.on_tab = Some(std::rc::Rc::new(move |s: StateAccess<'_>, i: usize, id: &str, _: &mut Tx| {
            if let Some(s) = s.cast::<S>() {
                f(s, i, id);
            }
        }));
        self
    }

    /// Extra content at the end of the header.
    pub fn header_end(mut self, e: El) -> Self {
        self.header_end = Some(e);
        self
    }

    /// The one-line variant: a quiet field holding a command or a value, with the copy button
    /// beside it.
    pub fn command(mut self) -> Self {
        self.command = true;
        self
    }

    /// Names the block for the copy button and assistive technology. "Snippet" unless set, and
    /// "Command" for the command variant.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Wrap long lines instead of scrolling sideways.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// What the code is, for highlighting.
    pub fn language(mut self, language: CodeBlockLanguage) -> Self {
        self.language = language;
        self
    }

    /// The highlight colours. Notra's for the theme's appearance unless set.
    pub fn syntax(mut self, syntax: CodeBlockSyntax) -> Self {
        self.syntax = Some(syntax);
        self
    }

    /// Colour spans the app made itself, in place of the built-in highlighting.
    pub fn spans(mut self, spans: Vec<Span>) -> Self {
        self.spans = Some(spans);
        self
    }

    /// Show the copy button's check mark. See [`CodeBlockCopy`].
    pub fn copied(mut self, copied: bool) -> Self {
        self.copied = copied;
        self
    }

    /// Called after the copy button wrote the code to the clipboard.
    pub fn on_copy<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.press_tx(f);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.c;
        let code_font = TextStyle { size: 12.0, line_height: 19.5, ..t.ty.code };
        if self.command {
            let label = self.label.unwrap_or_else(|| "Command".to_owned());
            let field = TextStyle { line_height: 16.0, ..code_font };
            let copy_key = format!("{}-copy", self.key);
            return row()
                .key(self.key)
                .w_full()
                .h(36.0)
                .pl(13.0)
                .pr(5.0)
                .center_y()
                .radius(8.0)
                .fill(c.muted.alpha(0.4))
                .border(1.0, c.border.alpha(0.6))
                .child(
                    row().key("code").grow(1.0).min_w(0.0).clip_x().child(
                        text(self.code.clone())
                            .font(field)
                            .color(c.foreground)
                            .nowrap()
                            .selectable(true)
                            .label(label.clone()),
                    ),
                )
                .child(
                    CopyButton {
                        side: 28.0,
                        glyph: 14.0,
                        radius: 8.0,
                        content: self.code,
                        label: &label,
                        copied: self.copied,
                        acts: self.acts,
                    }
                    .build(t)
                    .key(copy_key),
                );
        }

        let label = self.label.unwrap_or_else(|| "Snippet".to_owned());
        let has_tabs = !self.tabs.is_empty();
        let mut header = row().key("header").w_full().h(36.0).pl(10.0).pr(4.0).gap(12.0).center_y();
        if has_tabs {
            header = header.child(row().grow(1.0).min_w(0.0).child(code_block_tabs(
                t,
                &self.key,
                &label,
                self.tabs,
                self.selected,
                self.on_tab,
            )));
        }
        if let Some(name) = self.filename {
            let name = text(name).key("filename").font(t.ty.xs).color(c.muted_foreground).truncate();
            header = header.child(if has_tabs { name.pr(8.0) } else { name.grow(1.0).min_w(0.0) });
        } else if !has_tabs {
            header = header.child(el().grow(1.0));
        }
        if let Some(end) = self.header_end {
            header = header.child(end);
        }

        let syntax = self.syntax.unwrap_or_else(|| CodeBlockSyntax::notra(t.dark));
        let spans = self.spans.unwrap_or_else(|| code_block_highlight(&self.code, self.language, &syntax));
        let source = rich(self.code.clone(), spans)
            .key("code")
            .font(code_font)
            .color(syntax.identifier)
            .selectable(true)
            .label(label.clone());
        let source = if self.wrap { source.wrap_anywhere().w_full() } else { source.nowrap() };
        let pre = row().key("pre").w_full().pt(13.0).pb(13.0).pl(13.0).pr(41.0);
        let pre = if self.wrap { pre.child(source) } else { pre.scroll_x().child(source) };

        // The copy button sits in the card's corner and shows under the pointer or keyboard focus.
        let copy = row()
            .key("copy-slot")
            .pin(None, Some(5.0), Some(5.0), None)
            .radius(8.0)
            .fill(c.panel)
            .group_opacity(if self.copied { 1.0 } else { 0.0 }, 1.0)
            // `transition-opacity duration-150` on the slot itself.
            .group_motion(css(150.0, ease::IN_OUT), css(150.0, ease::IN_OUT))
            .child(
                CopyButton {
                    side: 28.0,
                    glyph: 14.0,
                    radius: 8.0,
                    content: self.code,
                    label: &label,
                    copied: self.copied,
                    acts: self.acts,
                }
                .build(t)
                .key(format!("{}-copy", self.key)),
            );
        let card = card_panel(t, col().key("card").w_full().min_w(0.0)).hover_group().child(pre).child(copy);

        let mut shell = card_shell(t, col().key(self.key).w_full().min_w(0.0)).px(3.0).pt(1.0).pb(3.0);
        shell = shell.child(header);
        if has_tabs {
            shell = shell.gap(4.0);
        }
        shell.child(card)
    }
}

/// The tab row a [`CodeBlock`] header and Package Command share: quiet labels with a 2-point
/// bar under the active one that slides between tabs.
pub(crate) fn code_block_tabs(
    t: &Theme,
    key: &str,
    label: &str,
    tabs: Vec<CodeBlockTab>,
    selected: usize,
    on_select: Option<ItemHandler>,
) -> El {
    let c = &t.c;
    let font = t.ty.xs;
    let ink = c.foreground;
    let quiet = c.muted_foreground;
    let bar_id = format!("{key}-tab-bar");
    // The indicator: `transition-[left,width] duration-200 ease-[cubic-bezier(0.22,1,0.36,1)]`.
    let motion = css(200.0, ease::OUT_EXPO);
    let colors = css(150.0, ease::IN_OUT);
    let icons: Vec<Option<&'static Icon>> = tabs.iter().map(|tab| tab.icon).collect();
    let mut b = headless::Tabs::new(format!("{key}-tabs"))
        .label(label.to_owned())
        .tablist(row().h(36.0).gap(14.0))
        .selected(selected)
        .render_tab(move |st| {
            let color = if st.selected { ink } else { quiet };
            let mut tab = row().h(36.0).gap(6.0).center_y().radius(4.0);
            if let Some(glyph) = icons.get(st.index).copied().flatten() {
                tab = tab.child(icon(glyph, 14.0).color(color).a11y_hidden());
            }
            tab = tab.child(text(st.label.to_owned()).font(font).color(color).group_color(ink).a11y_hidden());
            if st.selected {
                tab = tab.child(
                    el().pin(Some(0.0), None, Some(0.0), Some(4.0))
                        .h(2.0)
                        .radius(1.0)
                        .fill(ink)
                        .key("bar")
                        .matched(bar_id.clone())
                        .matched_motion(motion)
                        .a11y_hidden(),
                );
            }
            tab.hover_group_pointer().hover_motion(colors, colors).focus_ring(2.0, -2.0, ink.alpha(0.5))
        });
    for tab in tabs {
        b = b.tab(headless::TabItem::new(tab.id, tab.label));
    }
    if let Some(h) = on_select {
        b = b.on_select_handler(h);
    }
    b.build_tablist()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    #[derive(Default)]
    struct App {
        tab: usize,
        copy: CodeBlockCopy,
        copies: u32,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        col()
            .w_full()
            .padding(20.0)
            .gap(12.0)
            .child(
                CodeBlock::new("block", "const a = 1;")
                    .tabs([CodeBlockTab::new("next", "Next.js"), CodeBlockTab::new("astro", "Astro")], s.tab)
                    .on_tab(|s: &mut App, i, _| s.tab = i)
                    .copied(s.copy.copied())
                    .on_copy(|s: &mut App, tx: &mut Tx| {
                        s.copies += 1;
                        s.copy.start(tx);
                    })
                    .build(&t),
            )
            .child(CodeBlock::new("token", "TOKEN=abc").command().build(&t))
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

    fn runtime() -> Runtime<App> {
        let mut rt = Runtime::new(App::default(), view, (560.0, 320.0), Env::new(false, 2.0));
        rt.frame(0.0);
        rt
    }

    #[test]
    fn a_tab_press_reports_its_index() {
        let mut rt = runtime();
        tap(&mut rt, "block-tabs-tab-1");
        assert_eq!(rt.state.tab, 1);
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Astro") && tree.contains("Next.js"), "tabs are named");
    }

    #[test]
    fn the_copy_button_runs_the_handler_and_names_its_state() {
        let mut rt = runtime();
        assert!(rt.accessibility_json().to_string().contains("Copy Snippet"));
        tap(&mut rt, "block-copy");
        assert_eq!(rt.state.copies, 1);
        assert!(rt.state.copy.copied());
        assert!(rt.accessibility_json().to_string().contains("Snippet copied"));
        assert!(rt.find("token-copy").is_some(), "the command variant has its own copy button");
    }

    #[test]
    fn the_confirmation_ends_when_its_time_is_up() {
        let mut copy = CodeBlockCopy::default();
        let mut tx = Tx::default();
        copy.start(&mut tx);
        assert!(copy.copied());
        assert!(!copy.poll(CODE_BLOCK_COPIED_SECS - 0.1));
        assert!(copy.poll(CODE_BLOCK_COPIED_SECS + 0.1));
        assert!(!copy.copied());
    }

    #[test]
    fn highlighting_colours_keywords_strings_comments_and_members() {
        let syntax = CodeBlockSyntax::notra(false);
        let code = "const a = \"hi\"; // note\nprocess.env.TOKEN";
        let spans = code_block_highlight(code, CodeBlockLanguage::Script, &syntax);
        let colour_of = |needle: &str| {
            let at = code.find(needle).unwrap();
            let debug = format!("{:?}", spans.iter().find(|s| format!("{s:?}").contains(&format!("start: {at},"))));
            debug
        };
        assert!(colour_of("const").contains(&format!("{:?}", syntax.keyword)));
        assert!(colour_of("\"hi\"").contains(&format!("{:?}", syntax.string)));
        assert!(colour_of("// note").contains(&format!("{:?}", syntax.comment)));
        assert!(colour_of("env").contains(&format!("{:?}", syntax.property)));
        assert!(colour_of("TOKEN").contains(&format!("{:?}", syntax.class)));
        assert!(code_block_highlight(code, CodeBlockLanguage::Plain, &syntax).is_empty());
    }

    #[test]
    fn the_tab_bar_slides_to_the_pressed_tab_in_200_ms_on_notras_curve() {
        let mut rt = runtime();
        let left = |rt: &Runtime<App>, tab: usize| rt.presented(&format!("block-tabs-tab-{tab}/bar")).map(|p| p.0[0]);
        let from = left(&rt, 0).expect("the bar sits under the first tab");
        let (x, y) = rt.find("block-tabs-tab-1").expect("the second tab is drawn");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        let mut xs = Vec::new();
        for _ in 0..18 {
            rt.frame(1.0 / 60.0);
            xs.push(left(&rt, 1).expect("the bar flies to the second tab"));
        }
        let to = xs[17];
        assert!(to > from + 20.0, "the bar moved: {from} -> {to}");
        for (frame, ms) in [(3, 50.0_f32), (6, 100.0)] {
            let got = (xs[frame - 1] - from) / (to - from);
            let want = ease::OUT_EXPO.eval(ms / 200.0);
            assert!((got - want).abs() < 0.04, "{ms} ms in: {got} of the way, Notra is {want}; {xs:?}");
        }
        assert!((xs[12] - to).abs() < 0.01, "landed by 200 ms");
    }

    #[test]
    fn the_copy_glyph_swaps_for_the_check_over_150_ms() {
        let mut rt = runtime();
        let (x, y) = rt.find("block-copy").expect("the copy button is drawn");
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        let mut check = Vec::new();
        for _ in 0..12 {
            rt.frame(1.0 / 60.0);
            check.push(rt.presented("block-copy/copied-glyph").expect("the check is mounted").1);
        }
        // Sampled where the curve is flat enough that a frame's phase doesn't decide the result.
        let want = ease::IN_OUT.eval(100.0 / 150.0);
        assert!(
            (check[5] - want).abs() < 0.05,
            "100 ms in the check is {} visible, Notra is {want}; {check:?}",
            check[5]
        );
        assert!(check[0] < 0.05, "it eases in rather than jumping: {check:?}");
        assert!(check[8] > 0.99, "and is whole at 150 ms: {check:?}");
    }
}
