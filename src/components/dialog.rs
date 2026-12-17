//! Dialog: a modal in Notra's dualtone frame, with a scrolling body and a stacked variant where a
//! second step pushes the first one back instead of covering it.

use rune::{El, ScrollSpec, Shadow, Transition, Tx, TxHandler, col, el, row, text};
use rune_headless as headless;

use super::button::{Button, ButtonSize, ButtonVariant};
use crate::icons;
use crate::theme::{Theme, black, css, ease, inset, semibold, shadow, white};

/// A dialog and its backdrop take 200 ms to arrive.
pub(crate) const DIALOG_ENTER_MS: f32 = 200.0;
/// A dialog and its backdrop take 150 ms to leave.
pub(crate) const DIALOG_EXIT_MS: f32 = 150.0;
/// The matched id a stepped-back dialog's panel shares with the card peeking out behind the
/// dialog in front of it. One stack per window.
const DIALOG_STACK: &str = "notra-dialog-stack";

/// A modal dialog rendered into the window overlay layer.
///
/// ```
/// use notra_ui::{Button, Dialog, Theme};
///
/// let t = Theme::notra(false);
/// let mut layer = Vec::new();
/// Dialog::new("confirm")
///     .open(true)
///     .title("Delete project?")
///     .action(Button::new("Delete").build(&t))
///     .build(&t, &mut layer);
/// ```
#[must_use]
pub struct Dialog {
    key: String,
    open: bool,
    alert: bool,
    title: Option<String>,
    description: Option<String>,
    body: Option<El>,
    footer: Vec<El>,
    close_button: bool,
    width: f32,
    scroll_body: bool,
    stacked: Option<bool>,
    in_front: bool,
    close: Option<TxHandler>,
}

impl Dialog {
    /// A modal dialog. `key` names it: its panel is keyed `{key}-dialog`. Escape and a press
    /// outside call [`Dialog::on_close`].
    pub fn new(key: impl Into<String>) -> Dialog {
        Dialog {
            key: key.into(),
            open: false,
            alert: false,
            title: None,
            description: None,
            body: None,
            footer: Vec::new(),
            close_button: true,
            width: 384.0,
            scroll_body: false,
            stacked: None,
            in_front: false,
            close: None,
        }
    }

    /// A confirmation that needs an answer: a press outside does not close it, and it has no
    /// close button.
    pub fn alert(key: impl Into<String>) -> Dialog {
        let mut d = Dialog::new(key);
        d.alert = true;
        d.close_button = false;
        d
    }

    /// Whether the dialog shows. The app owns this.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// A muted line under the title.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// What sits between the header and the footer: a form, a list, text.
    pub fn body(mut self, body: El) -> Self {
        self.body = Some(body);
        self
    }

    /// A button in the footer. They sit at the trailing edge in the order added, so add
    /// Cancel first and the main action last.
    pub fn action(mut self, button: El) -> Self {
        self.footer.push(button);
        self
    }

    /// The close button in the top corner. On by default, off for an alert.
    pub fn close_button(mut self, show: bool) -> Self {
        self.close_button = show;
        self
    }

    /// The panel's width in points: 384 by default. It never grows past the window less 16
    /// points a side.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// For long content: the dialog stops 48 points short of the window's top and bottom and
    /// the body scrolls between a fixed header and footer.
    pub fn scroll_body(mut self, scroll: bool) -> Self {
        self.scroll_body = scroll;
        self
    }

    /// Set on a dialog while a dialog it opened is in front: its card shrinks and lifts to peek
    /// out above the one in front, and comes back when that one closes. Call it on every build
    /// of a dialog that can step back, with `false` while it is the one in front, and pair it
    /// with [`Dialog::in_front`] on the other. One such pair per window.
    pub fn pushed_back(mut self, pushed_back: bool) -> Self {
        self.stacked = Some(pushed_back);
        self
    }

    /// Set on a dialog opened from another dialog: the card of the one behind settles 12 points
    /// above it, and the page isn't dimmed twice. Closing this dialog is Back.
    pub fn in_front(mut self, in_front: bool) -> Self {
        self.in_front = in_front;
        self
    }

    /// Called on Escape, a press outside and the close button. Set your open flag false there.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.close = Some(TxHandler::new(move |s: &mut S, _: &mut Tx| f(s)));
        self
    }

    /// [`Dialog::on_close`] with the change's `Tx`, to move focus or copy in the same step.
    pub fn on_close_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.close = Some(TxHandler::new(f));
        self
    }

    /// The dualtone frame: a 2 point shell-coloured border with a hairline outside it and
    /// another inside it, around the panel colour.
    pub(crate) fn surface(t: &Theme, e: El) -> El {
        let c = &t.c;
        let ring = |color| Shadow { x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color, inset: true };
        let mut e = e.fill(c.panel).radius(16.0).border(2.0, c.shell).outline(1.0, 0.0, c.shell_border);
        e = e.box_shadow(ring(c.panel_border));
        if t.dark {
            e.box_shadow(inset(1.0, 0.0, white(0.05))).box_shadow(shadow(24.0, 48.0, -12.0, black(0.5)))
        } else {
            e.box_shadow(shadow(24.0, 48.0, -12.0, black(0.18)))
        }
    }

    /// Pushes the dialog into `layer` while it is open. It has no trigger of its own: open it
    /// from any control's handler.
    pub fn build(self, t: &Theme, layer: &mut Vec<El>) {
        let c = &t.c;
        let key = self.key;
        let title_key = format!("{key}-title");
        let description_key = format!("{key}-description");

        let mut panel = col().w(self.width);
        panel = Dialog::surface(t, panel);
        // 24 points of padding inside the 2 point border.
        let pad = 26.0;
        let mut content = col().w_full().padding(pad).gap(20.0);
        if self.scroll_body {
            content = content.min_h(0.0).shrink();
        }

        let mut header = col().key("header").w_full().gap(8.0).pr(if self.close_button { 32.0 } else { 0.0 });
        if let Some(title) = &self.title {
            header = header.child(
                text(title.clone())
                    .key(title_key.clone())
                    .role("heading")
                    .level(2)
                    .font(semibold(t.ty.lg).lh(24.0))
                    .color(c.foreground)
                    .wrap(),
            );
        }
        if let Some(description) = &self.description {
            header = header.child(
                text(description.clone()).key(description_key.clone()).font(t.ty.sm).color(c.muted_foreground).wrap(),
            );
        }
        if self.title.is_some() || self.description.is_some() {
            content = content.child(header);
        }
        if let Some(body) = self.body {
            content = content.child(if self.scroll_body {
                // The body bleeds to the panel's edges so its scroll bar sits at the edge.
                col()
                    .key("body")
                    .mx(-24.0)
                    .px(24.0)
                    .min_h(0.0)
                    .shrink()
                    .scroll(ScrollSpec { stick_bottom: false })
                    .child(body)
            } else {
                col().key("body").w_full().child(body)
            });
        }
        if !self.footer.is_empty() {
            let mut footer = row()
                .key("footer")
                .mx(-24.0)
                .mb(-24.0)
                .px(24.0)
                .py(16.0)
                .gap(8.0)
                .justify_end()
                .border_sides([1.0, 0.0, 0.0, 0.0], c.panel_border);
            for button in self.footer {
                footer = footer.child(button);
            }
            content = content.child(footer);
        }
        panel = panel.child(headless::Dialog::focus_shield()).child(content);
        if self.close_button {
            panel = panel.child(
                el().absolute(0.0, 0.0).pin(None, Some(16.0), Some(16.0), None).child(
                    Button::icon_only(&icons::X, "Close")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .build_with(t, self.close.clone())
                        .key("close"),
                ),
            );
        }
        if self.scroll_body {
            // The layer box leaves 48 points above and below; the panel gives up the rest.
            panel = panel.shrink().min_h(0.0);
        }
        // Notra: `transition-[opacity,scale] duration-200 ease-out`, 150 ms out, scaling from
        // 0.96. A dialog in front of another turns opaque in 120 ms and leaves in 100, so the
        // card settling back behind it stops showing through sooner.
        let (fade_in, exit) = if self.in_front { (120.0, 100.0) } else { (DIALOG_ENTER_MS, DIALOG_EXIT_MS) };
        let flight = css(DIALOG_ENTER_MS, ease::OUT);
        let content = if self.in_front {
            // The card of the dialog behind, resting 12 points above this one at 0.95 of its
            // width. It is the same card as the stepped-back dialog's panel (they share a matched
            // id), so it starts where that panel stood and shrinks and lifts into place over
            // 200 ms, behind this dialog. This dialog arrives on its own fade and scale meanwhile.
            let peek = Dialog::surface(t, el().key("peek").pin(Some(10.0), Some(-12.0), Some(10.0), Some(0.0)))
                .matched(DIALOG_STACK)
                .matched_in_place()
                .matched_motion(flight)
                .a11y_hidden();
            let panel = panel
                .key("panel")
                .transition(Transition::scale(0.96))
                .transition_motion(css(DIALOG_ENTER_MS, ease::OUT), css(exit, ease::OUT))
                .transition_opacity_motion(css(fade_in, ease::OUT), css(exit, ease::OUT));
            // The wrapper has no entrance of its own: a default fade here would dim the card too.
            col().transition(Transition::identity()).child(peek).child(panel)
        } else if let Some(pushed_back) = self.stacked {
            // A dialog that another can step in front of. Stepped back, its panel leaves the
            // tree and the dialog in front draws it as the peeking card; the dialog itself stays
            // open, so its backdrop stays and closing the one in front brings the panel back
            // from where the card was.
            let panel = panel.key("panel").matched(DIALOG_STACK).matched_in_place().matched_motion(flight);
            let holder = col().transition(Transition::identity());
            if pushed_back { holder } else { holder.child(panel) }
        } else {
            panel
        };

        // The motion sits on the layer: what is removed plays its exit, and what is inside rides
        // along. The layer is centred on the panel, so its scale is the panel's. A dialog in
        // front arrives on its own panel's motion instead, so the card behind it doesn't fade.
        let arrive = if self.in_front { Transition::identity() } else { Transition::scale(0.96) };
        let layer_box = col()
            .center()
            .px(16.0)
            .py(if self.scroll_body { 48.0 } else { 16.0 })
            .transition(Transition::asymmetric(arrive, Transition::scale(0.96)))
            .transition_motion(css(DIALOG_ENTER_MS, ease::OUT), css(exit, ease::OUT))
            .transition_opacity_motion(css(fade_in, ease::OUT), css(exit, ease::OUT));

        // Notra: the backdrop fades on the same 200 ms in, 150 ms out.
        let scrim = el()
            .fill(if self.in_front { rune::Color::TRANSPARENT } else { c.scrim })
            .transition(Transition::opacity())
            .transition_motion(css(DIALOG_ENTER_MS, ease::OUT), css(DIALOG_EXIT_MS, ease::OUT));
        let scrim = if self.in_front { scrim } else { scrim.backdrop_blur(2.0) };
        let mut dialog = if self.alert { headless::Dialog::alert(key) } else { headless::Dialog::new(key) }
            .open(self.open)
            .scrim(scrim)
            .layer_box(layer_box)
            .content(content);
        if self.title.is_some() {
            dialog = dialog.labelled_by(title_key);
        }
        if self.description.is_some() {
            dialog = dialog.described_by(description_key);
        }
        if let Some(close) = self.close {
            dialog = dialog.on_close_handler(close);
        }
        dialog.build(layer);
    }
}

#[cfg(test)]
mod tests {
    use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};

    use crate::{Button, Dialog, Theme};

    #[derive(Default)]
    struct App {
        open: bool,
        confirmed: bool,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        let mut layer = Vec::new();
        Dialog::new("publish")
            .open(s.open)
            .title("Publish this post?")
            .description("It goes live for everyone.")
            .action(
                Button::new("Publish")
                    .on_press(|s: &mut App| {
                        s.confirmed = true;
                        s.open = false;
                    })
                    .build(&t)
                    .key("publish-confirm"),
            )
            .on_close(|s: &mut App| s.open = false)
            .build(&t, &mut layer);
        let body =
            col().padding(20.0).child(Button::new("Open").on_press(|s: &mut App| s.open = true).build(&t).key("open"));
        crate::root(body, layer)
    }

    fn settle(rt: &mut Runtime<App>) {
        for _ in 0..40 {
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
    fn the_dialog_opens_names_itself_and_closes_on_escape_and_on_its_close_button() {
        let mut rt = Runtime::new(App::default(), view, (640.0, 480.0), Env::new(false, 2.0));
        rt.frame(0.0);
        assert!(rt.find("publish-dialog").is_none(), "closed dialogs aren't mounted");

        tap(&mut rt, "open");
        assert!(rt.find("publish-dialog").is_some());
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Publish this post?"), "the title names the dialog: {tree}");

        rt.key(KeyEvent { key: Key::Escape, mods: Mods::default() });
        settle(&mut rt);
        assert!(!rt.state.open, "Escape closes it");

        tap(&mut rt, "open");
        tap(&mut rt, "publish-dialog/close");
        assert!(!rt.state.open, "the close button closes it");

        tap(&mut rt, "open");
        tap(&mut rt, "publish-confirm");
        assert!(rt.state.confirmed && !rt.state.open);
    }

    #[derive(Default)]
    struct Stack {
        first: bool,
        second: bool,
    }

    fn stack_view(s: &Stack, _: &mut Cx<Stack>) -> El {
        let t = Theme::notra(false);
        let mut layer = Vec::new();
        Dialog::new("first")
            .open(s.first)
            .pushed_back(s.second)
            .title("Delete workspace")
            .description("Acme and its 42 posts will be removed for everyone.")
            .on_close(|s: &mut Stack| s.first = false)
            .build(&t, &mut layer);
        Dialog::alert("second")
            .open(s.second)
            .in_front(true)
            .title("Are you sure?")
            .description("This can't be undone.")
            .on_close(|s: &mut Stack| s.second = false)
            .build(&t, &mut layer);
        crate::root(col().padding(20.0), layer)
    }

    /// The eased progress of a `ms` tween on Notra's ease-out, `frame` 60 Hz frames in.
    fn eased(ms: f32, frame: usize) -> f32 {
        crate::ease::OUT.eval(((frame as f32 / 60.0) / (ms / 1000.0)).min(1.0))
    }

    #[test]
    fn the_dialog_and_its_backdrop_arrive_in_200_ms_from_096_and_leave_in_150() {
        let mut rt = Runtime::new(Stack::default(), stack_view, (640.0, 480.0), Env::new(false, 2.0));
        rt.frame(0.0);
        rt.update(|s, _| s.first = true);
        let mut widths = Vec::new();
        for frame in 1..=13 {
            rt.frame(1.0 / 60.0);
            let (rect, opacity) = rt.presented("first-dialog").expect("the dialog is mounted");
            let scrim = rt.presented("first-scrim").expect("the backdrop is mounted").1;
            assert!((opacity - eased(200.0, frame)).abs() < 0.01, "dialog fade at frame {frame}: {opacity}");
            assert!((scrim - eased(200.0, frame)).abs() < 0.01, "backdrop fade at frame {frame}: {scrim}");
            widths.push(rect[2]);
        }
        // Scale 0.96 to 1 of a 384 point panel: 0.88 of the way after 4 frames, landed by 12.
        assert!((widths[0] - 384.0 * (0.96 + 0.04 * eased(200.0, 1))).abs() < 0.1, "{widths:?}");
        assert!((widths[3] - 384.0 * (0.96 + 0.04 * eased(200.0, 4))).abs() < 0.1, "{widths:?}");
        assert_eq!(widths[12], 384.0, "{widths:?}");

        rt.update(|s, _| s.first = false);
        // An exit retires once it is no longer visible, a little before its last frame.
        for frame in 1..=5 {
            rt.frame(1.0 / 60.0);
            let opacity = rt.presented("first-dialog").expect("still leaving").1;
            assert!((opacity - (1.0 - eased(150.0, frame))).abs() < 0.01, "exit at frame {frame}: {opacity}");
        }
        for _ in 0..5 {
            rt.frame(1.0 / 60.0);
        }
        assert!(rt.presented("first-dialog").is_none(), "gone after 150 ms");
    }

    #[test]
    fn a_second_step_pushes_the_first_back_and_closing_it_brings_the_first_forward() {
        let stack = Stack { first: true, second: false };
        let mut rt = Runtime::new(stack, stack_view, (640.0, 480.0), Env::new(false, 2.0));
        rt.frame(0.0);
        let home = rt.presented("first-dialog/panel").expect("the first dialog's panel").0;

        // Notra: the dialog behind shrinks to 0.95 and lifts to peek 12 points above the one in
        // front, over 200 ms on ease-out; the one in front turns opaque in 120 ms.
        rt.update(|s, _| s.second = true);
        let mut cards = Vec::new();
        for frame in 1..=13 {
            rt.frame(1.0 / 60.0);
            assert!(rt.presented("first-dialog/panel").is_none(), "the panel is now the card behind");
            let (card, opacity) = rt.presented("second-dialog/peek").expect("the card behind");
            assert_eq!(opacity, 1.0, "the card never fades on its way back");
            let front = rt.presented("second-dialog/panel").expect("the dialog in front").1;
            assert!((front - eased(120.0, frame)).abs() < 0.01, "front at frame {frame}: {front}");
            cards.push(card);
        }
        let (rest, front) = (cards[12], rt.presented("second-dialog/panel").unwrap().0);
        assert!((front[1] - rest[1] - 12.0).abs() < 0.01, "it peeks 12 points above: {rest:?} {front:?}");
        assert!((rest[2] - (front[2] - 20.0)).abs() < 0.01, "at 0.95 of the width: {rest:?} {front:?}");
        // It starts where the first dialog stood and is on the curve on the way.
        for frame in [1, 4] {
            let p = eased(200.0, frame);
            let x = home[0] + (rest[0] - home[0]) * p;
            assert!((cards[frame - 1][0] - x).abs() < 0.05, "frame {frame}: {:?}, expected x {x}", cards[frame - 1]);
        }

        // Closing the one in front (100 ms) brings the first back from where the card was.
        rt.update(|s, _| s.second = false);
        for frame in 1..=3 {
            rt.frame(1.0 / 60.0);
            let front = rt.presented("second-dialog/panel").expect("still leaving").1;
            assert!((front - (1.0 - eased(100.0, frame))).abs() < 0.01, "front exit at frame {frame}: {front}");
            let (panel, opacity) = rt.presented("first-dialog/panel").expect("the first is back");
            let x = rest[0] + (home[0] - rest[0]) * eased(200.0, frame);
            assert!((panel[0] - x).abs() < 0.05 && opacity == 1.0, "frame {frame}: {panel:?}, expected x {x}");
        }
        for _ in 0..12 {
            rt.frame(1.0 / 60.0);
        }
        assert_eq!(rt.presented("first-dialog/panel").unwrap().0, home);
    }
}
