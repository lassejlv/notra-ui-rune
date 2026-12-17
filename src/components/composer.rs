//! Composer: the chat composer from the Notra dashboard, a dualtone input card with a queue,
//! quotes, attachments, notices and a send button that follows the reply's state.

use std::rc::Rc;

use rune::{
    Color, El, Icon, LoopSpec, Pixels, SelectionChange, Shadow, TextEdit, Transition, Tx, TxHandler, col, el, icon,
    row, spacer, text,
};
use rune_headless::{self as headless, EditActs};

use super::button::{Button, ButtonSize, ButtonVariant};
use super::edge_light::EdgeLight;
use super::input::field_editor;
use super::shimmer::Shimmer;
use crate::icons;
use crate::theme::{Finish, Surface, Theme, black, css, ease, inset, medium, shadow, tabular, white};

/// Where the conversation is, which decides what the send button does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComposerState {
    /// Nothing is running. Send is on once there is something to send and every upload is done.
    #[default]
    Idle,
    /// A reply is streaming. With an empty draft send becomes stop; with text it sends (the app
    /// queues the message). The edge light runs round the card.
    Streaming,
    /// Stop was pressed and the reply is winding down: the button shows a spinner.
    Stopping,
    /// The draft waits for the reply to finish. The input is locked, and the button, a spinner,
    /// cancels the waiting message.
    Waiting,
    /// Sending is blocked, by a usage limit say. Send stays muted whatever the draft holds.
    Blocked,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComposerSize {
    /// A 48 point single line with a 32 point send button.
    #[default]
    Default,
    /// A 36 point single line with a 28 point send button, for dense inline composers. Only the
    /// flat composer uses it.
    Sm,
}

/// A message typed while a reply streamed, waiting on the sheet above the card.
#[derive(Clone, Debug)]
pub struct ComposerQueueItem {
    id: String,
    text: String,
}

impl ComposerQueueItem {
    /// `id` comes back in the queue handlers; `text` is the message.
    pub fn new(id: impl Into<String>, text: impl Into<String>) -> ComposerQueueItem {
        ComposerQueueItem { id: id.into(), text: text.into() }
    }
}

/// Text quoted from the conversation, shown as a chip at the start of the message.
#[derive(Clone, Debug)]
pub struct ComposerQuote {
    id: String,
    text: String,
}

impl ComposerQuote {
    /// `id` comes back in [`Composer::on_remove_quote`]; `text` is cut to one line.
    pub fn new(id: impl Into<String>, text: impl Into<String>) -> ComposerQuote {
        ComposerQuote { id: id.into(), text: text.into() }
    }
}

enum AttachmentKind {
    File { meta: Option<String>, glyph: Option<&'static Icon> },
    Image { pixels: Option<Pixels>, size: (f32, f32) },
}

/// A file or an image sent along with the message.
pub struct ComposerAttachment {
    id: String,
    name: String,
    kind: AttachmentKind,
    pending: bool,
}

impl ComposerAttachment {
    /// A file card: an icon tile, the file's name and a line of detail. `id` comes back in the
    /// attachment handlers.
    pub fn file(id: impl Into<String>, name: impl Into<String>) -> ComposerAttachment {
        ComposerAttachment {
            id: id.into(),
            name: name.into(),
            kind: AttachmentKind::File { meta: None, glyph: None },
            pending: false,
        }
    }

    /// An image shown whole, uncropped. `alt` describes it; `pixels` is the decoded image (from
    /// an `ImageCache`) and `width` by `height` its size in points. It is drawn at that size,
    /// scaled down to at most 240 points tall.
    pub fn image(
        id: impl Into<String>,
        alt: impl Into<String>,
        pixels: &Pixels,
        width: f32,
        height: f32,
    ) -> ComposerAttachment {
        ComposerAttachment {
            id: id.into(),
            name: alt.into(),
            kind: AttachmentKind::Image { pixels: Some(pixels.clone()), size: (width, height) },
            pending: false,
        }
    }

    /// An image that hasn't been decoded yet: a muted tile of the size the image will take.
    pub fn image_placeholder(
        id: impl Into<String>,
        alt: impl Into<String>,
        width: f32,
        height: f32,
    ) -> ComposerAttachment {
        ComposerAttachment {
            id: id.into(),
            name: alt.into(),
            kind: AttachmentKind::Image { pixels: None, size: (width, height) },
            pending: false,
        }
    }

    /// A file's line of detail, like "PDF, 1.2 MB" or "Uploading...". It shimmers while the
    /// file is pending.
    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        if let AttachmentKind::File { meta: m, .. } = &mut self.kind {
            *m = Some(meta.into());
        }
        self
    }

    /// Replaces a file's icon.
    pub fn icon(mut self, glyph: &'static Icon) -> Self {
        if let AttachmentKind::File { glyph: g, .. } = &mut self.kind {
            *g = Some(glyph);
        }
        self
    }

    /// Still uploading: an image dims under a spinner, a file swaps its icon for one. Send
    /// waits until nothing is pending.
    pub fn pending(mut self, pending: bool) -> Self {
        self.pending = pending;
        self
    }
}

enum NudgeKind {
    Queue(Vec<ComposerQueueItem>),
    Notice { title: String, chip: Option<(&'static Icon, Color)>, action: Option<El> },
    Custom(El),
}

/// What sits above the card, tucked under its top edge: queued messages, a notice, or anything.
pub struct ComposerNudge(NudgeKind);

impl ComposerNudge {
    /// Queued messages as rows. Each row shows the actions the composer has handlers for:
    /// [`Composer::on_queue_send`], [`Composer::on_queue_edit`], [`Composer::on_queue_remove`].
    pub fn queue(items: impl IntoIterator<Item = ComposerQueueItem>) -> ComposerNudge {
        ComposerNudge(NudgeKind::Queue(items.into_iter().collect()))
    }

    /// One line of text, like "2 chat messages left this month".
    pub fn notice(title: impl Into<String>) -> ComposerNudge {
        ComposerNudge(NudgeKind::Notice { title: title.into(), chip: None, action: None })
    }

    /// Any element in place of the built-in rows.
    pub fn custom(content: El) -> ComposerNudge {
        ComposerNudge(NudgeKind::Custom(content))
    }

    /// A small tinted tile with an icon before a notice's text. `tone` is a status colour from
    /// the theme, like `t.c.info` or `t.c.warning`.
    pub fn icon(mut self, glyph: &'static Icon, tone: Color) -> Self {
        if let NudgeKind::Notice { chip, .. } = &mut self.0 {
            *chip = Some((glyph, tone));
        }
        self
    }

    /// A control at the end of a notice: an "Upgrade" button, a close button.
    pub fn action(mut self, e: El) -> Self {
        if let NudgeKind::Notice { action, .. } = &mut self.0 {
            *action = Some(e);
        }
        self
    }
}

/// Builds one press handler per id from a single app closure.
type IdHandler = Rc<dyn Fn(&str) -> TxHandler>;

fn id_handler<S: 'static>(f: impl Fn(&mut S, &str) + 'static) -> IdHandler {
    let f = Rc::new(f);
    Rc::new(move |id: &str| {
        let f = f.clone();
        let id = id.to_owned();
        TxHandler::new(move |s: &mut S, _: &mut Tx| f(s, &id))
    })
}

/// A small ghost icon button: muted, with a wash of the text colour under the pointer.
fn icon_action(t: &Theme, glyph: &'static Icon, label: String, side: f32, handler: TxHandler) -> El {
    let c = &t.c;
    let e = el()
        .size(side, side)
        .center()
        .radius(6.0)
        .hover_fill(c.foreground.alpha(0.08))
        .hover_group_pointer()
        // Notra's Button: colours over 150 ms on its ease-out.
        .hover_motion(button_motion(), button_motion())
        .motion(t.motion.fast)
        .child(icon(glyph, 14.0).color(c.muted_foreground).group_color(c.foreground).a11y_hidden());
    let e = t.focus_ring(e).help(label.clone());
    // A press leaves the caret in the field, so typing carries on.
    headless::Button::new(e).label(label).on_press(handler).build().keyboard_focus_only().preserve_focus_on_press(true)
}

fn spinner(size: f32, color: Color) -> El {
    icon(&icons::LOADER, size).color(color).looping(LoopSpec::rotation(1.0)).a11y_hidden()
}

/// A chat composer with send/stop states, tools, attachments and queued prompts.
///
/// ```
/// use notra_ui::{Composer, Theme};
/// use rune::TextEdit;
///
/// let t = Theme::notra(false);
/// let draft = TextEdit::new("");
/// let _el = Composer::new(&draft).placeholder("Ask anything…").build(&t);
/// ```
#[must_use]
pub struct Composer {
    edit: TextEdit,
    state: ComposerState,
    working: Option<bool>,
    placeholder: Option<String>,
    label: String,
    flat: bool,
    size: ComposerSize,
    connected_top: bool,
    nudge: Option<ComposerNudge>,
    quotes: Vec<ComposerQuote>,
    attachments: Vec<ComposerAttachment>,
    tools: Vec<El>,
    trailing_tools: Vec<El>,
    send_label: String,
    stop_label: String,
    cancel_label: String,
    edits: EditActs,
    send: Option<TxHandler>,
    stop: Option<TxHandler>,
    cancel: Option<TxHandler>,
    queue_send: Option<IdHandler>,
    queue_edit: Option<IdHandler>,
    queue_remove: Option<IdHandler>,
    remove_quote: Option<IdHandler>,
    remove_attachment: Option<IdHandler>,
    preview_attachment: Option<IdHandler>,
}

impl Composer {
    /// A composer over the app's draft. The app owns the draft, the state, the queue, the
    /// quotes and the attachments, and changes them in the handlers.
    pub fn new(edit: &TextEdit) -> Composer {
        Composer {
            edit: edit.clone(),
            state: ComposerState::Idle,
            working: None,
            placeholder: None,
            label: "Message".into(),
            flat: false,
            size: ComposerSize::Default,
            connected_top: false,
            nudge: None,
            quotes: Vec::new(),
            attachments: Vec::new(),
            tools: Vec::new(),
            trailing_tools: Vec::new(),
            send_label: "Send message".into(),
            stop_label: "Stop".into(),
            cancel_label: "Cancel queued message".into(),
            edits: EditActs::default(),
            send: None,
            stop: None,
            cancel: None,
            queue_send: None,
            queue_edit: None,
            queue_remove: None,
            remove_quote: None,
            remove_attachment: None,
            preview_attachment: None,
        }
    }

    /// A ghost toolbar button with a label, like a model picker's "Auto". Finish it as any
    /// Button (`.trailing_icon(..)`, `.on_press(..)`, `.build(&t)`) and pass it to
    /// [`Composer::tool`].
    pub fn tool_button(label: impl Into<String>) -> Button {
        Button::new(label).variant(ButtonVariant::GhostMuted).size(ButtonSize::Sm).corner_radius(8.0)
    }

    /// A ghost toolbar button showing only an icon, like "Attach files". `label` names it.
    pub fn icon_tool_button(glyph: &'static Icon, label: impl Into<String>) -> Button {
        Button::icon_only(glyph, label).variant(ButtonVariant::GhostMuted).size(ButtonSize::Sm).corner_radius(8.0)
    }

    pub fn state(mut self, state: ComposerState) -> Self {
        self.state = state;
        self
    }

    /// Whether the edge light runs round the card. Without it the light follows the state: on
    /// while streaming.
    pub fn working(mut self, working: bool) -> Self {
        self.working = Some(working);
        self
    }

    /// Shown while the draft is empty. Without it: "Send a message...", or "Queue a
    /// message..." while a reply streams.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// The field's accessible name: "Message" unless set.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// A round pill instead of the card, with the send button beside the text, for inline
    /// composers like comments. It grows a tray only while there is a nudge.
    pub fn flat(mut self, flat: bool) -> Self {
        self.flat = flat;
        self
    }

    pub fn size(mut self, size: ComposerSize) -> Self {
        self.size = size;
        self
    }

    /// Drops the top corners so the composer sits flush under another surface.
    pub fn connected_top(mut self, connected: bool) -> Self {
        self.connected_top = connected;
        self
    }

    /// What sits above the card. `None` removes it.
    pub fn nudge(mut self, nudge: Option<ComposerNudge>) -> Self {
        self.nudge = nudge;
        self
    }

    /// Quote chips at the start of the message.
    pub fn quotes(mut self, quotes: impl IntoIterator<Item = ComposerQuote>) -> Self {
        self.quotes = quotes.into_iter().collect();
        self
    }

    /// Images and files under the text. Images come first; files wrap on a row under them.
    pub fn attachments(mut self, attachments: impl IntoIterator<Item = ComposerAttachment>) -> Self {
        self.attachments = attachments.into_iter().collect();
        self
    }

    /// A control at the start of the toolbar. See [`Composer::tool_button`].
    pub fn tool(mut self, e: El) -> Self {
        self.tools.push(e);
        self
    }

    /// A control at the end of the toolbar, before send. See [`Composer::icon_tool_button`].
    pub fn trailing_tool(mut self, e: El) -> Self {
        self.trailing_tools.push(e);
        self
    }

    /// The send button's accessible name and tooltip: "Send message" unless set.
    pub fn send_label(mut self, label: impl Into<String>) -> Self {
        self.send_label = label.into();
        self
    }

    /// The stop button's accessible name and tooltip: "Stop" unless set.
    pub fn stop_label(mut self, label: impl Into<String>) -> Self {
        self.stop_label = label.into();
        self
    }

    /// The button's name while a message waits: "Cancel queued message" unless set.
    pub fn cancel_label(mut self, label: impl Into<String>) -> Self {
        self.cancel_label = label.into();
        self
    }

    /// Where the draft lives in the app's state.
    pub fn on_edit<S: 'static>(mut self, f: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static) -> Self {
        self.edits.edit(f);
        self
    }

    /// Called by the send button and by Return in the field, when there is something to send
    /// and sending isn't blocked. While a reply streams this is where the app queues the
    /// message. Shift-Return starts a new line.
    pub fn on_send<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.send = Some(TxHandler::new(f));
        self
    }

    /// Called by the stop button, which replaces send while a reply streams and the draft is empty.
    pub fn on_stop<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.stop = Some(TxHandler::new(f));
        self
    }

    /// Called by the button while a message waits ([`ComposerState::Waiting`]): take the
    /// message back.
    pub fn on_cancel<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.cancel = Some(TxHandler::new(f));
        self
    }

    /// Adds "send now" to each queued row, called with the row's id.
    pub fn on_queue_send<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.queue_send = Some(id_handler(f));
        self
    }

    /// Adds "edit" to each queued row, called with the row's id.
    pub fn on_queue_edit<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.queue_edit = Some(id_handler(f));
        self
    }

    /// Adds "remove" to each queued row, called with the row's id.
    pub fn on_queue_remove<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.queue_remove = Some(id_handler(f));
        self
    }

    /// Adds a remove button to each quote, called with the quote's id.
    pub fn on_remove_quote<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.remove_quote = Some(id_handler(f));
        self
    }

    /// Adds a remove button to each attachment, called with the attachment's id.
    pub fn on_remove_attachment<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.remove_attachment = Some(id_handler(f));
        self
    }

    /// Makes each file card a button, to preview the file, called with the attachment's id.
    pub fn on_preview_attachment<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.preview_attachment = Some(id_handler(f));
        self
    }

    fn nudge_el(&self, t: &Theme, nudge: ComposerNudge) -> El {
        let c = &t.c;
        match nudge.0 {
            NudgeKind::Custom(e) => e,
            NudgeKind::Notice { title, chip, action } => {
                let mut e = row().key("notice").w_full().gap(8.0).px(9.0).pt(2.0).pb(4.0).center_y();
                if let Some((glyph, tone)) = chip {
                    e = e.child(
                        el().size(24.0, 24.0)
                            .center()
                            .radius(5.0)
                            .fill(tone.alpha(0.12))
                            .child(icon(glyph, 14.0).color(tone))
                            .a11y_hidden(),
                    );
                }
                e = e.child(
                    text(title).key("notice-title").font(medium(t.ty.xs)).color(c.foreground).wrap().grow(1.0).shrink(),
                );
                if let Some(action) = action {
                    e = e.child(action);
                }
                e
            }
            NudgeKind::Queue(items) => {
                let mut list =
                    col().key("queue").role("list").label("Queued messages").w_full().px(4.0).pt(2.0).pb(2.0);
                for item in items {
                    let mut actions = row().gap(2.0).center_y();
                    let named = [
                        (&self.queue_send, &icons::ARROW_UP, "send", format!("Send {} now", item.text)),
                        (&self.queue_edit, &icons::PENCIL, "edit", format!("Edit {}", item.text)),
                        (&self.queue_remove, &icons::X, "remove", format!("Remove {}", item.text)),
                    ];
                    for (handler, glyph, key, label) in named {
                        if let Some(h) = handler {
                            actions = actions.child(icon_action(t, glyph, label, 24.0, h(&item.id)).key(key));
                        }
                    }
                    list = list.child(
                        row()
                            .key(format!("queued-{}", item.id))
                            .role("listitem")
                            .w_full()
                            .gap(8.0)
                            .py(4.0)
                            .pl(8.0)
                            .pr(4.0)
                            .center_y()
                            .radius(6.0)
                            .hover_fill(c.foreground.alpha(0.04))
                            // `transition-colors duration-150` under the pointer. Rows come and
                            // go at once; the sheet's height is what moves (see `build`).
                            .hover_motion(css(150.0, ease::IN_OUT), css(150.0, ease::IN_OUT))
                            .transition(Transition::none())
                            .frame_motion(rune::Anim::INSTANT)
                            .child(
                                icon(&icons::CORNER_DOWN_RIGHT, 14.0)
                                    .color(c.muted_foreground.alpha(0.7))
                                    .a11y_hidden(),
                            )
                            .child(
                                text(item.text)
                                    .key("text")
                                    .font(t.ty.sm.lh(24.0))
                                    .color(c.foreground.alpha(0.85))
                                    .truncate()
                                    .grow(1.0),
                            )
                            .child(actions),
                    );
                }
                list
            }
        }
    }

    fn quote_el(&self, t: &Theme, quote: ComposerQuote) -> El {
        let c = &t.c;
        let mut chip = row()
            .key(format!("quote-{}", quote.id))
            .gap(6.0)
            .py(3.0)
            .pl(7.0)
            .pr(3.0)
            .center_y()
            .radius(6.0)
            .fill(c.muted.alpha(0.6))
            .border(1.0, c.border)
            .transition(Transition::none())
            .child(icon(&icons::QUOTE, 14.0).color(c.muted_foreground).a11y_hidden())
            .child(text(quote.text).key("text").font(t.ty.sm).color(c.foreground).truncate().max_w(224.0));
        chip = match &self.remove_quote {
            Some(h) => chip.child(icon_action(t, &icons::X, "Remove quote".into(), 20.0, h(&quote.id)).key("remove")),
            None => chip.pr(7.0),
        };
        chip
    }

    fn file_el(
        &self,
        t: &Theme,
        id: &str,
        name: String,
        meta: Option<String>,
        glyph: Option<&'static Icon>,
        pending: bool,
    ) -> El {
        let c = &t.c;
        let tile = el()
            .size(36.0, 36.0)
            .center()
            .radius(6.0)
            .fill(c.foreground.alpha(0.08))
            .border(1.0, c.foreground.alpha(0.1));
        let tile = match t.finish {
            Finish::Depth => tile.box_shadow(inset(1.0, 0.0, white(if t.dark { 0.1 } else { 0.6 }))),
            Finish::Flat => tile,
        };
        let ink = c.foreground.alpha(0.8);
        let tile = tile.child(if pending {
            spinner(16.0, ink).key("spinner")
        } else {
            icon(glyph.unwrap_or(&icons::FILE_TEXT), 16.0).color(ink).a11y_hidden()
        });
        let mut lines = col()
            .min_w(0.0)
            .shrink()
            .grow(1.0)
            .child(text(name.clone()).key("name").font(medium(t.ty.sm)).color(c.foreground).truncate());
        if let Some(meta) = meta {
            let font = tabular(t.ty.xs);
            lines = lines.child(if pending {
                Shimmer::new(meta).font(font).build(t).key("meta")
            } else {
                text(meta).key("meta").font(font).color(c.muted_foreground).truncate()
            });
        }
        let mut body =
            row().key("body").grow(1.0).min_w(0.0).shrink().gap(10.0).center_y().radius(6.0).child(tile).child(lines);
        if let Some(h) = &self.preview_attachment {
            body = headless::Button::new(t.focus_ring(body)).label(format!("Preview {name}")).on_press(h(id)).build();
        }
        let mut card = row()
            .key(format!("attachment-{id}"))
            .w(256.0)
            .gap(8.0)
            .py(7.0)
            .pl(7.0)
            .pr(5.0)
            .center_y()
            .radius(8.0)
            .fill(c.muted.alpha(0.3))
            .border(1.0, c.border)
            .busy(pending)
            .transition(Transition::none());
        card = match (t.finish, t.dark) {
            (Finish::Flat, _) => card,
            (Finish::Depth, false) => {
                card.box_shadow(inset(1.0, 0.0, white(0.7))).box_shadow(shadow(1.0, 2.0, 0.0, black(0.06)))
            }
            (Finish::Depth, true) => card
                .box_shadow(inset(1.0, 0.0, white(0.14)))
                .box_shadow(Shadow { x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: white(0.03), inset: true })
                .box_shadow(Shadow { x: 0.0, y: 14.0, blur: 20.0, spread: -14.0, color: white(0.1), inset: true }),
        };
        card = card.child(body);
        if let Some(h) = &self.remove_attachment {
            card = card.child(icon_action(t, &icons::X, format!("Remove {name}"), 24.0, h(id)).key("remove"));
        }
        card
    }

    fn image_el(
        &self,
        t: &Theme,
        id: &str,
        alt: String,
        pixels: Option<Pixels>,
        size: (f32, f32),
        pending: bool,
    ) -> El {
        let c = &t.c;
        let (w, h) = (size.0.max(1.0), size.1.max(1.0));
        let k = (240.0 / h).min(1.0);
        let mut picture =
            el().size(w * k, h * k).radius(8.0).border(1.0, c.foreground.alpha(0.1)).motion(t.motion.fast);
        picture = match &pixels {
            Some(p) => picture.pixels(p),
            None => picture.fill(c.muted),
        };
        if pending {
            picture = picture.opacity(0.5);
        }
        let mut figure = el()
            .key(format!("attachment-{id}"))
            .role("img")
            .label(alt.clone())
            .busy(pending)
            .hover_group()
            .transition(Transition::none())
            .child(picture);
        if pending {
            figure = figure.child(
                row()
                    .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .center()
                    .child(spinner(16.0, c.foreground).key("spinner")),
            );
        }
        if let Some(h) = &self.remove_attachment {
            // Over the image's corner, shown under the pointer and on keyboard focus.
            let remove = el()
                .pin(None, Some(6.0), Some(6.0), None)
                .radius(12.0)
                .fill(c.background.alpha(0.85))
                .box_shadow(shadow(1.0, 3.0, 0.0, black(0.1)))
                .group_opacity(0.0, 1.0)
                // `transition-opacity duration-150`.
                .group_motion(css(150.0, ease::IN_OUT), css(150.0, ease::IN_OUT))
                .child(icon_action(t, &icons::X, format!("Remove {alt}"), 24.0, h(id)).radius(12.0).key("remove"));
            figure = figure.child(remove);
        }
        figure
    }

    /// The primary button at the end of the toolbar: send, stop or a spinner.
    fn send_el(&self, t: &Theme, can_send: bool) -> El {
        enum Mode {
            Send,
            Stop,
            Busy,
        }
        let has_text = !self.edit.text.trim().is_empty();
        let (mode, label, handler, enabled) = match self.state {
            ComposerState::Idle => (Mode::Send, &self.send_label, self.send.clone(), can_send),
            ComposerState::Blocked => (Mode::Send, &self.send_label, None, false),
            ComposerState::Streaming if has_text => (Mode::Send, &self.send_label, self.send.clone(), can_send),
            ComposerState::Streaming => (Mode::Stop, &self.stop_label, self.stop.clone(), true),
            ComposerState::Stopping => (Mode::Busy, &self.stop_label, None, false),
            ComposerState::Waiting => (Mode::Busy, &self.cancel_label, self.cancel.clone(), true),
        };
        let small = self.flat && self.size == ComposerSize::Sm;
        let side = if small { 28.0 } else { 32.0 };
        let ink = t.on(Surface::Primary);
        let busy = matches!(mode, Mode::Busy);
        let glyph = match mode {
            Mode::Send => icon(&icons::ARROW_UP, if small { 14.0 } else { 16.0 }).color(ink).key("send-icon"),
            // The stop square fills 14 of the icon's 24 units: 12 points on screen, as Notra's.
            Mode::Stop => icon(&icons::STOP, if small { 18.0 } else { 20.0 }).color(ink).key("stop-icon"),
            Mode::Busy => spinner(if small { 12.0 } else { 14.0 }, ink).key("spinner"),
        };
        // Notra swaps the arrow, the stop square and the spinner without a transition.
        let glyph = glyph.transition(Transition::none()).a11y_hidden();
        let mut e = t.raised(row().size(side, side).center().motion(t.motion.fast), Surface::Primary);
        // The pill's button is a circle, so wrapped lines keep it concentric with the corner.
        e = if self.flat { e.radius(side / 2.0) } else { t.corner(e, 12.0) };
        if enabled {
            e = t
                .raised_hover(e, Surface::Primary)
                .press_offset(0.0, 1.0)
                .hover_motion(button_motion(), button_motion())
                .press_motion(button_motion(), button_motion());
        } else if !busy {
            e = e.opacity(0.5);
        }
        let e = t.focus_ring(e).busy(busy).help(label.clone()).child(glyph);
        // A muted send stays focusable, so its tooltip can still say why.
        let mut b = headless::Button::new(e).label(label.clone()).aria_disabled(!enabled);
        if let (true, Some(h)) = (enabled, handler) {
            b = b.on_press(h);
        }
        // A press leaves the caret in the field: send, then keep typing.
        b.build().keyboard_focus_only().preserve_focus_on_press(true).key("send")
    }

    pub fn build(mut self, t: &Theme) -> El {
        let c = &t.c;
        let locked = self.state == ComposerState::Waiting;
        let streaming = matches!(self.state, ComposerState::Streaming | ComposerState::Stopping);
        let working = self.working.unwrap_or(self.state == ComposerState::Streaming);
        let uploading = self.attachments.iter().any(|a| a.pending);
        let has_payload = !self.edit.text.trim().is_empty() || !self.attachments.is_empty() || !self.quotes.is_empty();
        let can_send = has_payload && !uploading && self.send.is_some();

        // The field: a Textarea without its chrome, because the card is the field.
        let font = if self.flat { t.ty.sm } else { t.ty.sm.lh(24.0) };
        let placeholder = self
            .placeholder
            .take()
            .unwrap_or_else(|| if streaming { "Queue a message...".into() } else { "Send a message...".into() });
        let mut edits = std::mem::take(&mut self.edits);
        if let (true, Some(send)) = (can_send && self.state != ComposerState::Blocked, self.send.clone()) {
            edits.submit_handler(send);
        }
        let field = headless::TextField::area(&self.edit, font)
            .label(self.label.clone())
            .return_inserts_newline(false)
            .disabled(locked)
            .with_edits(edits);
        let editor = field_editor(t, field, placeholder).w_full();
        // The field grows with its text up to a few lines, then scrolls. It grows at once, as
        // Notra's does (`field-sizing: content` has no transition), so this is `rune::auto_grow`
        // without its animated reflow.
        let (line, most) = (font.line_px(), if self.flat { 6.0 } else { 7.0 });
        let viewport = col()
            .key("scroll")
            .w_full()
            .shrink()
            .min_h(line)
            .max_h(most * line)
            .scroll(rune::ScrollSpec { stick_bottom: false })
            .child(editor);
        let send = self.send_el(t, can_send);

        let quotes = std::mem::take(&mut self.quotes);
        let attachments = std::mem::take(&mut self.attachments);
        let tools = std::mem::take(&mut self.tools);
        let trailing_tools = std::mem::take(&mut self.trailing_tools);
        let nudge = self.nudge.take().map(|n| self.nudge_el(t, n));
        let has_nudge = nudge.is_some();

        let mut quote_row = None;
        if !quotes.is_empty() {
            let mut r = row().key("quotes").w_full().flex_wrap().gap(6.0).px(12.0).pt(10.0);
            for q in quotes {
                r = r.child(self.quote_el(t, q));
            }
            quote_row = Some(r);
        }
        let mut attachment_block = None;
        if !attachments.is_empty() {
            let (mut images, mut files) = (row().flex_wrap().gap(8.0), row().flex_wrap().gap(8.0));
            let (mut any_image, mut any_file) = (false, false);
            for a in attachments {
                match a.kind {
                    AttachmentKind::Image { pixels, size } => {
                        any_image = true;
                        images = images.child(self.image_el(t, &a.id, a.name, pixels, size, a.pending));
                    }
                    AttachmentKind::File { meta, glyph } => {
                        any_file = true;
                        files = files.child(self.file_el(t, &a.id, a.name, meta, glyph, a.pending));
                    }
                }
            }
            let mut block = col().key("attachments").w_full().gap(8.0).px(12.0).pt(4.0).pb(4.0);
            if any_image {
                block = block.child(images);
            }
            if any_file {
                block = block.child(files);
            }
            attachment_block = Some(block);
        }

        if self.flat {
            let small = self.size == ComposerSize::Sm;
            let (inner, outer) = if small { (18.0, 22.0) } else { (25.0, 29.0) };
            let pad_y = if small { 7.0 } else { 13.0 };
            let top = if self.connected_top && !has_nudge { 0.0 } else { inner };
            let mut card = col()
                .key("card")
                .w_full()
                .padding(1.0)
                .corners([top, top, inner, inner])
                .fill(c.background)
                .border(1.0, c.border.alpha(0.7))
                .child(EdgeLight::new(working).radius(inner).fill(c.background).build(t));
            if let Some(q) = quote_row {
                card = card.child(q);
            }
            let mut end = row().gap(4.0).center_y().pr(7.0).pb(7.0);
            for tool in trailing_tools {
                end = end.child(tool);
            }
            let mut line = row().w_full().items_end();
            for tool in tools {
                line = line.child(el().pl(7.0).pb(7.0).child(tool));
            }
            line = line
                .child(
                    col()
                        .key("field")
                        .grow(1.0)
                        .min_w(0.0)
                        .shrink()
                        .px(15.0)
                        .py(pad_y)
                        .opacity(if locked { 0.5 } else { 1.0 })
                        .child(viewport),
                )
                .child(end.child(send));
            card = card.child(headless::TextField::textbox_container(line));
            if let Some(a) = attachment_block {
                card = card.child(a);
            }
            let top = if self.connected_top {
                0.0
            } else if has_nudge {
                18.0
            } else {
                outer
            };
            let mut frame = col()
                .key("composer")
                .w_full()
                .corners([top, top, outer, outer])
                .fill(if has_nudge { c.muted } else { Color::TRANSPARENT })
                .padding(if has_nudge { 4.0 } else { 0.0 })
                // Notra: `transition-[background-color,padding,border-radius] duration-300` on
                // the tray. Colour and corners take a spring of that length; the layout takes
                // the exact curve.
                .motion(rune::Spring::new(0.3, 0.0))
                .frame_motion(nudge_motion());
            if let Some(n) = nudge {
                frame = frame.child(
                    col()
                        .key("nudge")
                        .w_full()
                        .transition(Transition::opacity())
                        .transition_motion(nudge_motion(), nudge_motion())
                        .child(n),
                );
            }
            return frame.child(card.frame_motion(nudge_motion()));
        }

        // The card: quotes, the field, attachments, then the toolbar.
        let top = if self.connected_top && !has_nudge { 0.0 } else { 10.0 };
        let mut card = t
            .panel(col().key("card").w_full().padding(1.0).corners([top, top, 10.0, 10.0]))
            .child(EdgeLight::new(working).radius(10.0).fill(c.panel).build(t));
        if let Some(q) = quote_row {
            card = card.child(q);
        }
        card = card.child(headless::TextField::textbox_container(
            col().key("field").w_full().px(12.0).py(8.0).opacity(if locked { 0.5 } else { 1.0 }).child(viewport),
        ));
        if let Some(a) = attachment_block {
            card = card.child(a);
        }
        let mut toolbar = row().key("toolbar").w_full().gap(4.0).px(8.0).pt(4.0).pb(8.0).center_y();
        for tool in tools {
            toolbar = toolbar.child(tool);
        }
        toolbar = toolbar.child(spacer());
        for tool in trailing_tools {
            toolbar = toolbar.child(tool);
        }
        card = card.child(toolbar.child(send));

        let mut frame = col().key("composer").w_full();
        if let Some(n) = nudge {
            // A tinted sheet of the same material, barely narrower, whose bottom hides under
            // the card so the two read as one stack.
            let mut sheet = col()
                .key("nudge")
                .pt(5.0)
                .pb(8.0)
                .fill(c.muted.alpha(0.5))
                .transition(Transition::opacity())
                .transition_motion(nudge_motion(), nudge_motion())
                .child(n);
            sheet = if self.connected_top {
                sheet.w_full().border_sides([0.0, 1.0, 0.0, 1.0], c.panel_border)
            } else {
                sheet.mx(6.0).corners([9.0, 9.0, 0.0, 0.0]).border_sides([1.0, 1.0, 0.0, 1.0], c.panel_border)
            };
            frame = frame.child(sheet);
            card = card.mt(-8.0);
        }
        // The sheet fades in place while the card slides off it, and the card slides back over
        // it as it leaves: Notra's shell animating its height and opacity over 300 ms. Typing
        // still grows the card at once, as edits land without layout motion.
        frame.frame_motion(nudge_motion()).child(card.frame_motion(nudge_motion()))
    }
}

/// The sheet above the card arriving, leaving and changing height: Notra's
/// `COMPOSER_NUDGE_TRANSITION`, 300 ms on `cubic-bezier(0.65, 0, 0.35, 1)`.
fn nudge_motion() -> rune::Anim {
    css(300.0, ease::EMPHASIZED_IN_OUT)
}

/// Hover and press on Notra's Button: 150 ms on its ease-out.
fn button_motion() -> rune::Anim {
    css(150.0, ease::OUT)
}

/// Wraps part of a conversation so selected text can be added to the composer as a quote.
///
/// The content must hold `selectable(true)` text. The wrapper tells the app what is selected
/// ([`ComposerAddToChat::on_select`]); while the app passes that text back
/// ([`ComposerAddToChat::selected`]) an "Add to chat" button floats above the content, and
/// pressing it hands the text to [`ComposerAddToChat::on_add`].
#[must_use]
pub struct ComposerAddToChat {
    content: El,
    selected: Option<String>,
    label: String,
    select: Option<Box<dyn FnOnce(El) -> El>>,
    add: Option<TxHandler>,
}

impl ComposerAddToChat {
    pub fn new(content: El) -> ComposerAddToChat {
        ComposerAddToChat { content, selected: None, label: "Add to chat".into(), select: None, add: None }
    }

    /// The text selected inside the content, as the app last heard it from
    /// [`ComposerAddToChat::on_select`]. `None` hides the button.
    pub fn selected(mut self, selected: Option<&str>) -> Self {
        self.selected = selected.map(str::to_owned).filter(|s| !s.trim().is_empty());
        self
    }

    /// The button's text: "Add to chat" unless set.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// Called when a selection inside the content settles (with its text, trimmed) or goes
    /// away (with `None`). Store it and pass it back through [`ComposerAddToChat::selected`].
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, Option<String>) + 'static) -> Self {
        self.select = Some(Box::new(move |e: El| {
            e.on_selection_change(move |s: &mut S, change: &SelectionChange, _: &mut Tx| {
                // A drag still making the selection reports again when it lets go.
                if change.dragging() {
                    return;
                }
                let picked = change.selection().map(|sel| sel.text().trim().to_owned()).filter(|t| !t.is_empty());
                f(s, picked);
            })
        }));
        self
    }

    /// Called with the selected text when the button is pressed. Add it to the composer as a
    /// [`ComposerQuote`] and forget the selection; the text's highlight is cleared for you.
    pub fn on_add<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let text = self.selected.clone().unwrap_or_default();
        self.add = Some(TxHandler::new(move |s: &mut S, tx: &mut Tx| {
            f(s, &text, tx);
            tx.clear_text_selection();
        }));
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let mut e = col().key("add-to-chat").w_full().selection_group(true).child(self.content);
        if let Some(select) = self.select {
            e = select(e);
        }
        if self.selected.is_some() {
            // Above the content's first line. A press on it leaves the selection alone.
            let button = Button::new(self.label)
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .build_with(t, self.add)
                .box_shadow(shadow(4.0, 6.0, -1.0, black(if t.dark { 0.4 } else { 0.1 })))
                .keeps_text_selection()
                .key("add");
            e = e.child(
                row()
                    .key("add-to-chat-button")
                    .pin(Some(0.0), Some(-34.0), Some(0.0), None)
                    .center()
                    // `COMPOSER_ADD_TO_CHAT_TRANSITION`: opacity and a 96% scale over 150 ms.
                    .transition(Transition::scale(0.96))
                    .transition_motion(css(150.0, ease::OUT_QUINT), css(150.0, ease::OUT_QUINT))
                    .child(button),
            );
        }
        e
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, TextEdit, Tx, col};

    use crate::{
        Composer, ComposerAttachment, ComposerNudge, ComposerQueueItem, ComposerQuote, ComposerState, Theme, icons,
    };

    struct App {
        draft: TextEdit,
        state: ComposerState,
        queue: Vec<(u32, String)>,
        quotes: Vec<(u32, String)>,
        files: Vec<(u32, bool)>,
        sent: Vec<String>,
        stopped: bool,
        cancelled: bool,
        steered: Option<String>,
        attached: u32,
    }

    impl App {
        fn new(draft: &str, state: ComposerState) -> App {
            App {
                draft: TextEdit::new(draft),
                state,
                queue: Vec::new(),
                quotes: Vec::new(),
                files: Vec::new(),
                sent: Vec::new(),
                stopped: false,
                cancelled: false,
                steered: None,
                attached: 0,
            }
        }
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        let composer = Composer::new(&s.draft)
            .state(s.state)
            .nudge((!s.queue.is_empty()).then(|| {
                ComposerNudge::queue(s.queue.iter().map(|(id, m)| ComposerQueueItem::new(id.to_string(), m.clone())))
            }))
            .quotes(s.quotes.iter().map(|(id, q)| ComposerQuote::new(id.to_string(), q.clone())))
            .attachments(s.files.iter().map(|(id, pending)| {
                ComposerAttachment::file(id.to_string(), "notes.pdf").meta("PDF, 1.2 MB").pending(*pending)
            }))
            .trailing_tool(
                Composer::icon_tool_button(&icons::PLUS, "Attach files")
                    .on_press(|s: &mut App| s.attached += 1)
                    .build(&t)
                    .key("attach"),
            )
            .on_edit(|s: &mut App| &mut s.draft)
            .on_send(|s: &mut App, _: &mut Tx| {
                s.sent.push(s.draft.text.trim().to_owned());
                s.draft.clear();
            })
            .on_stop(|s: &mut App, _: &mut Tx| s.stopped = true)
            .on_cancel(|s: &mut App, _: &mut Tx| s.cancelled = true)
            .on_queue_send(|s: &mut App, id: &str| s.steered = Some(id.to_owned()))
            .on_queue_remove(|s: &mut App, id: &str| s.queue.retain(|(q, _)| q.to_string() != id))
            .on_remove_quote(|s: &mut App, id: &str| s.quotes.retain(|(q, _)| q.to_string() != id))
            .on_remove_attachment(|s: &mut App, id: &str| s.files.retain(|(f, _)| f.to_string() != id))
            .build(&t);
        col().w_full().padding(20.0).child(composer)
    }

    fn runtime(app: App) -> Runtime<App> {
        let mut rt = Runtime::new(app, view, (600.0, 420.0), Env::new(false, 2.0));
        rt.frame(0.0);
        rt
    }

    fn settle(rt: &mut Runtime<App>) {
        for _ in 0..30 {
            rt.frame(1.0 / 60.0);
        }
    }

    fn tap(rt: &mut Runtime<App>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element keyed {key:?}"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(rt);
    }

    #[test]
    fn send_is_muted_until_there_is_text_then_sends_by_button_and_by_return() {
        let mut rt = runtime(App::new("", ComposerState::Idle));
        tap(&mut rt, "send");
        assert!(rt.state.sent.is_empty(), "an empty draft sends nothing");

        tap(&mut rt, "card/field");
        rt.paste("Draft the release notes");
        settle(&mut rt);
        tap(&mut rt, "send");
        assert_eq!(rt.state.sent, ["Draft the release notes"]);
        assert!(rt.state.draft.text.is_empty());

        rt.paste("And a tweet");
        settle(&mut rt);
        rt.key(KeyEvent { key: Key::Enter, mods: Mods::default() });
        settle(&mut rt);
        assert_eq!(rt.state.sent.len(), 2, "Return sends too");
    }

    #[test]
    fn while_a_reply_streams_an_empty_draft_stops_and_a_typed_one_sends() {
        let mut rt = runtime(App::new("", ComposerState::Streaming));
        assert!(rt.find("send/stop-icon").is_some(), "send became stop");
        tap(&mut rt, "send");
        assert!(rt.state.stopped && rt.state.sent.is_empty());

        let mut rt = runtime(App::new("Add a table too", ComposerState::Streaming));
        assert!(rt.find("send/send-icon").is_some());
        tap(&mut rt, "send");
        assert_eq!(rt.state.sent, ["Add a table too"], "the app queues it in on_send");
        assert!(!rt.state.stopped);
    }

    #[test]
    fn stopping_ignores_presses_waiting_cancels_and_blocked_never_sends() {
        let mut rt = runtime(App::new("", ComposerState::Stopping));
        assert!(rt.find("send/spinner").is_some());
        tap(&mut rt, "send");
        assert!(!rt.state.stopped && !rt.state.cancelled);

        let mut rt = runtime(App::new("Now shorten it", ComposerState::Waiting));
        tap(&mut rt, "send");
        assert!(rt.state.cancelled && rt.state.sent.is_empty());

        let mut rt = runtime(App::new("Write a changelog entry", ComposerState::Blocked));
        tap(&mut rt, "send");
        rt.key(KeyEvent { key: Key::Enter, mods: Mods::default() });
        settle(&mut rt);
        assert!(rt.state.sent.is_empty(), "a blocked composer sends by neither button nor Return");
    }

    #[test]
    fn queue_quote_and_attachment_actions_reach_the_app_with_their_ids() {
        let mut app = App::new("Summarize these", ComposerState::Idle);
        app.queue = vec![(7, "Keep the intro short".into()), (8, "Add a table".into())];
        app.quotes = vec![(3, "Linear sync ships on Thursday".into())];
        app.files = vec![(5, false)];
        let mut rt = runtime(app);

        tap(&mut rt, "queued-8/send");
        assert_eq!(rt.state.steered.as_deref(), Some("8"));
        tap(&mut rt, "queued-7/remove");
        assert_eq!(rt.state.queue, [(8, "Add a table".to_owned())]);
        tap(&mut rt, "quote-3/remove");
        assert!(rt.state.quotes.is_empty());
        tap(&mut rt, "attachment-5/remove");
        assert!(rt.state.files.is_empty());
        tap(&mut rt, "attach");
        assert_eq!(rt.state.attached, 1);
    }

    #[test]
    fn send_waits_for_uploads_and_the_tree_names_every_control() {
        let mut app = App::new("Summarize these", ComposerState::Idle);
        app.files = vec![(5, true)];
        app.queue = vec![(7, "Keep the intro short".into())];
        let mut rt = runtime(app);
        tap(&mut rt, "send");
        assert!(rt.state.sent.is_empty(), "a pending upload holds the message back");

        let tree = rt.accessibility_json().to_string();
        for name in [
            "Message",
            "Send message",
            "Attach files",
            "Queued messages",
            "Remove Keep the intro short",
            "Remove notes.pdf",
        ] {
            assert!(tree.contains(name), "{name:?} is in the accessibility tree: {tree}");
        }
    }

    struct Thread {
        selected: Option<String>,
        quotes: Vec<String>,
    }

    fn thread_view(s: &Thread, _: &mut Cx<Thread>) -> El {
        let t = Theme::notra(false);
        let reply = rune::text("Linear sync ships on Thursday").key("reply").font(t.ty.sm).selectable(true);
        col().w_full().padding(60.0).child(
            crate::ComposerAddToChat::new(reply)
                .selected(s.selected.as_deref())
                .on_select(|s: &mut Thread, picked| s.selected = picked)
                .on_add(|s: &mut Thread, picked: &str, _: &mut Tx| {
                    s.quotes.push(picked.to_owned());
                    s.selected = None;
                })
                .build(&t),
        )
    }

    #[test]
    fn selecting_text_offers_add_to_chat_and_pressing_it_hands_the_text_over() {
        let mut rt = Runtime::new(
            Thread { selected: None, quotes: Vec::new() },
            thread_view,
            (480.0, 240.0),
            Env::new(false, 2.0),
        );
        rt.frame(0.0);
        assert!(rt.find("add").is_none(), "no selection, no button");

        // Drag across the whole line.
        let ([x, y, w, h], _) = rt.presented("reply").expect("the reply is drawn");
        rt.pointer_down(x + 1.0, y + h / 2.0);
        rt.pointer_move(x + w / 2.0, y + h / 2.0);
        rt.pointer_move(x + w + 20.0, y + h / 2.0);
        rt.pointer_up(x + w + 20.0, y + h / 2.0);
        for _ in 0..30 {
            rt.frame(1.0 / 60.0);
        }
        assert_eq!(rt.state.selected.as_deref(), Some("Linear sync ships on Thursday"));

        let (bx, by) = rt.find("add").expect("the button shows over a selection");
        rt.pointer_down(bx, by);
        rt.pointer_up(bx, by);
        for _ in 0..30 {
            rt.frame(1.0 / 60.0);
        }
        assert_eq!(rt.state.quotes, ["Linear sync ships on Thursday"]);
        assert!(rt.state.selected.is_none() && rt.find("add").is_none());
    }

    #[test]
    fn the_card_slides_over_the_leaving_sheet_on_notras_300_ms_curve() {
        let mut app = App::new("", ComposerState::Streaming);
        app.queue.push((1, "Keep the intro under 80 words".into()));
        let mut rt = runtime(app);
        let top = |rt: &Runtime<App>| rt.presented("card").expect("the card is drawn").0[1];
        let from = top(&rt);
        let (x, y) = rt.find("queued-1/remove").expect("the queued row has a remove button");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(rt.state.queue.is_empty());
        let mut tops = Vec::new();
        for _ in 0..24 {
            rt.frame(1.0 / 60.0);
            tops.push(top(&rt));
        }
        let to = tops[23];
        assert!(from - to > 20.0, "the card moves up into the sheet's room: {from} -> {to}");
        for (frame, ms) in [(6, 100.0_f32), (9, 150.0), (12, 200.0)] {
            let got = (from - tops[frame - 1]) / (from - to);
            let want = crate::ease::EMPHASIZED_IN_OUT.eval(ms / 300.0);
            assert!((got - want).abs() < 0.04, "{ms} ms in: {got} of the way, Notra's curve is {want}");
        }
        assert!((tops[18] - to).abs() < 0.01, "it has landed by 300 ms");
    }
}
