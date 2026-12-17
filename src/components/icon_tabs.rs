//! Icon Tabs: a segmented tab selector on a dualtone track, with an icon beside each label or
//! only on the active one, and an indicator card that slides to the active tab.

use rune::{Cursor, El, GridTrack, Icon, Tx, el, icon, row, text};
use rune_headless as headless;

use crate::theme::{Theme, css, ease, in_out_spring, medium};

/// Which tabs of an [`IconTabs`] show their icon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconTabsIcons {
    /// Every tab shows its icon.
    #[default]
    All,
    /// Only the active tab does: the icon widens in beside its label.
    Active,
}

/// One tab of an [`IconTabs`].
pub struct IconTabsTab {
    id: String,
    label: String,
    icon: &'static Icon,
    pinned: bool,
    disabled: bool,
}

impl IconTabsTab {
    /// A tab with a stable `id`, the `label` it shows and the icon beside it.
    pub fn new(id: impl Into<String>, label: impl Into<String>, icon: &'static Icon) -> IconTabsTab {
        IconTabsTab { id: id.into(), label: label.into(), icon, pinned: false, disabled: false }
    }

    /// With [`IconTabsIcons::Active`], keep this tab's icon visible while it is inactive.
    pub fn pinned(mut self, pinned: bool) -> Self {
        self.pinned = pinned;
        self
    }

    /// Dim this tab and skip it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

type Wire = Box<dyn FnOnce(headless::Segmented) -> headless::Segmented>;

/// The tab list. The app owns the active tab and draws its content: pass the active id and
/// store the new one in `on_select`.
/// A segmented tab bar with icons and a sliding active indicator.
///
/// ```
/// use notra_ui::{IconTabs, IconTabsTab, Theme, icons};
///
/// let t = Theme::notra(false);
/// let _el = IconTabs::new("view")
///     .tab(IconTabsTab::new("home", "Home", &icons::HOUSE))
///     .selected("home")
///     .build(&t);
/// ```
#[must_use]
pub struct IconTabs {
    key: String,
    label: Option<String>,
    tabs: Vec<IconTabsTab>,
    selected: Option<String>,
    icons: IconTabsIcons,
    disabled: bool,
    wire: Option<Wire>,
}

/// The lifted card of a dualtone surface: the panel colour in its border, with a soft drop on
/// light and a faint inner top light on dark.
pub(crate) fn panel_surface(t: &Theme, e: El) -> El {
    t.panel(e)
}

impl IconTabs {
    /// A tab list keyed `key`. Its tabs are keyed `item-<id>` and its indicator `indicator`.
    pub fn new(key: impl Into<String>) -> IconTabs {
        IconTabs {
            key: key.into(),
            label: None,
            tabs: Vec::new(),
            selected: None,
            icons: IconTabsIcons::All,
            disabled: false,
            wire: None,
        }
    }

    /// Names the tab list for assistive technology.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Adds a tab.
    pub fn tab(mut self, tab: IconTabsTab) -> Self {
        self.tabs.push(tab);
        self
    }

    /// The id of the active tab.
    pub fn selected(mut self, id: &str) -> Self {
        self.selected = Some(id.to_owned());
        self
    }

    /// Which tabs show their icon.
    pub fn icons(mut self, icons: IconTabsIcons) -> Self {
        self.icons = icons;
        self
    }

    /// Dim the tabs and ignore input.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Called with the id of the tab the user picked, by pointer or the arrow keys.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.wire = Some(Box::new(move |g| g.on_select(move |s: &mut S, _, id| f(s, id))));
        self
    }

    /// [`Self::on_select`] with the change's [`Tx`].
    pub fn on_select_tx<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.wire = Some(Box::new(move |g| g.on_select_tx(move |s: &mut S, _, id, tx| f(s, id, tx))));
        self
    }

    /// Builds the tab list (`tablist` with a `tab` per item).
    pub fn build(self, t: &Theme) -> El {
        let c = &t.c;
        let selected = self.selected.as_deref().and_then(|id| self.tabs.iter().position(|tab| tab.id == id));
        let tracks = vec![GridTrack::auto(); self.tabs.len().max(1)];
        // Notra slides the indicator over 300 ms on an ease-out quint, and widens a tab for its
        // icon over 200 ms on the same curve; its colours take 200 ms on the default curve.
        let slide = css(300.0, ease::OUT_EXPO);
        let shift = css(200.0, ease::OUT_EXPO);
        let tint = css(200.0, ease::IN_OUT);

        // The shell: 32 points tall, a 2 point rim inside its border around 26 point tabs.
        let mut list = row().grid_columns(&tracks).gap(2.0).padding(3.0).fill(c.shell).border(1.0, c.shell_border);
        list = t.corner(list, 12.0);
        if let Some(i) = selected {
            let indicator = el().key("indicator").grid_place(i, 1, 0, 1).h(26.0).frame_motion(slide).a11y_hidden();
            list = list.child(t.corner(panel_surface(t, indicator), 6.5));
        }
        if self.disabled {
            list = list.opacity(0.5);
        }

        let mut group = headless::Segmented::new(self.key).as_tabs().container(list).disabled(self.disabled);
        if let Some(i) = selected {
            group = group.selected(i);
        }
        if let Some(l) = self.label {
            group = group.label(l);
        }
        for (i, tab) in self.tabs.into_iter().enumerate() {
            let on = selected == Some(i);
            let live = !self.disabled && !tab.disabled;
            let ink = if on { c.foreground } else { c.muted_foreground.alpha(0.75) };
            let mut trigger = row()
                .key(format!("item-{}", tab.id))
                .grid_place(i, 1, 0, 1)
                .h(26.0)
                .px(10.0)
                .gap(6.0)
                .center()
                .hover_group_pointer()
                .hover_motion(tint, tint)
                .motion(in_out_spring(200.0))
                .frame_motion(shift)
                .focus_ring(2.0, 0.0, c.ring);
            trigger = t.corner(trigger, 6.5);
            // The icon's slot is always there. Shown, it is 16 points wide; hidden, it is empty
            // and takes back the gap beside it, so the tab is only as wide as its label. Between
            // the two the slot widens, fades in and lets its icon grow from half size, and the
            // label moves aside on the same curve, so the two never overlap.
            let shown = self.icons == IconTabsIcons::All || tab.pinned || on;
            let mut glyph = icon(tab.icon, 15.0)
                .key("icon")
                .color(ink)
                .scale(if shown { 1.0 } else { 0.5 })
                .scale_motion(shift)
                .a11y_hidden();
            if !on && live {
                glyph = glyph.group_color(c.muted_foreground);
            }
            trigger = trigger.child(
                el().key("icon-slot")
                    .w(if shown { 16.0 } else { 0.0 })
                    .h(16.0)
                    .mr(if shown { 0.0 } else { -6.0 })
                    .center()
                    .clip_x()
                    .opacity(if shown { 1.0 } else { 0.0 })
                    .frame_motion(shift)
                    .opacity_motion(shift)
                    .child(glyph)
                    .a11y_hidden(),
            );
            let mut label =
                text(tab.label.clone()).key("label").font(medium(t.ty.sm)).color(ink).frame_motion(shift).a11y_hidden();
            if !on && live {
                label = label.group_color(c.muted_foreground);
            }
            trigger = trigger.child(label);
            if tab.disabled && !self.disabled {
                trigger = trigger.opacity(0.5);
            }
            if live {
                trigger = trigger.cursor(Cursor::Pointer);
            }
            group = group.item(headless::SegmentedItem::new(tab.id, tab.label).disabled(tab.disabled).visual(trigger));
        }
        if let Some(wire) = self.wire {
            group = wire(group);
        }
        group.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icons;
    use rune::{Cx, Env, Key, KeyEvent, Mods, Runtime, col};

    struct App {
        tab: String,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        col().padding(20.0).child(
            IconTabs::new("views")
                .label("Webhook views")
                .icons(IconTabsIcons::Active)
                .tab(IconTabsTab::new("deliveries", "Deliveries", &icons::SEND))
                .tab(IconTabsTab::new("endpoints", "Endpoints", &icons::LINK))
                .tab(IconTabsTab::new("logs", "Logs", &icons::ACTIVITY).disabled(true))
                .selected(&s.tab)
                .on_select(|s: &mut App, id| s.tab = id.to_owned())
                .build(&t),
        )
    }

    fn runtime() -> Runtime<App> {
        let mut rt = Runtime::new(App { tab: "deliveries".into() }, view, (420.0, 120.0), Env::new(false, 2.0));
        rt.frame(0.0);
        rt
    }

    fn settle(rt: &mut Runtime<App>) {
        for _ in 0..90 {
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
    fn a_press_activates_the_tab_and_the_indicator_follows() {
        let mut rt = runtime();
        let slot = |rt: &Runtime<App>, id: &str| rt.presented(&format!("item-{id}/icon-slot")).unwrap();
        assert_eq!(
            (slot(&rt, "deliveries").0[2], slot(&rt, "deliveries").1),
            (16.0, 1.0),
            "the active tab shows its icon"
        );
        assert_eq!(
            (slot(&rt, "endpoints").0[2], slot(&rt, "endpoints").1),
            (0.0, 0.0),
            "an inactive tab stays text-only"
        );
        tap(&mut rt, "item-endpoints");
        assert_eq!(rt.state.tab, "endpoints");
        assert_eq!((slot(&rt, "endpoints").0[2], slot(&rt, "endpoints").1), (16.0, 1.0));
        assert_eq!(slot(&rt, "deliveries").0[2], 0.0, "the old tab gives its icon up");
        let (indicator, tab) = (rt.presented("indicator").unwrap().0, rt.presented("item-endpoints").unwrap().0);
        for i in 0..4 {
            assert!((indicator[i] - tab[i]).abs() < 0.01, "the indicator lands on the tab: {indicator:?} vs {tab:?}");
        }
    }

    #[test]
    fn the_indicator_and_the_icon_move_on_notras_curves_and_never_overlap_the_label() {
        let mut rt = runtime();
        let rect = |rt: &Runtime<App>, key: &str| rt.presented(key).unwrap().0;
        let from = rect(&rt, "indicator");
        let (x, y) = rt.find("item-endpoints").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        let mut samples = Vec::new();
        for frame in 1..=24 {
            rt.frame(1.0 / 60.0);
            let (slot, label) = (rect(&rt, "item-endpoints/icon-slot"), rect(&rt, "item-endpoints/label"));
            assert!(
                slot[0] + slot[2] <= label[0] + 0.01,
                "frame {frame}: the icon's slot {slot:?} runs into the label {label:?}"
            );
            samples.push((rect(&rt, "indicator"), slot[2], rt.presented("item-endpoints/icon-slot").unwrap().1));
        }
        let to = rect(&rt, "item-endpoints");
        let curve = crate::ease::OUT_EXPO;
        // The indicator: 300 ms from the old tab's box to the new one's.
        for (frame, ms) in [(6, 100.0_f32), (12, 200.0)] {
            let got = (samples[frame - 1].0[0] - from[0]) / (to[0] - from[0]);
            let want = curve.eval(ms / 300.0);
            assert!(
                (got - want).abs() < 0.02,
                "at {ms} ms the indicator is {got} of the way, Notra's curve says {want}"
            );
        }
        // The icon's slot: 200 ms from nothing to 16 points wide, fading in with it.
        for (frame, ms) in [(3, 50.0_f32), (6, 100.0)] {
            let want = curve.eval(ms / 200.0);
            let (_, width, opacity) = samples[frame - 1];
            assert!(
                (width / 16.0 - want).abs() < 0.02,
                "at {ms} ms the slot is {width} wide, expected {}",
                want * 16.0
            );
            assert!((opacity - want).abs() < 0.02, "at {ms} ms the icon's opacity is {opacity}, expected {want}");
        }
        assert_eq!(samples[23].0, to, "the indicator has landed on the tab by 400 ms");
    }

    #[test]
    fn a_disabled_tab_ignores_presses() {
        let mut rt = runtime();
        tap(&mut rt, "item-logs");
        assert_eq!(rt.state.tab, "deliveries");
    }

    #[test]
    fn arrow_keys_move_between_tabs() {
        let mut rt = runtime();
        rt.update(|_, tx| tx.focus("item-deliveries", true));
        rt.frame(0.0);
        rt.key(KeyEvent { key: Key::Right, mods: Mods::default() });
        settle(&mut rt);
        assert_eq!(rt.state.tab, "endpoints");
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Webhook views") && tree.contains("Endpoints"), "{tree}");
    }
}
