//! Select: a Depth button that shows the current value, and a popup of options that opens below
//! it with a check on the selected one.

use std::rc::Rc;

use rune::{El, StateAccess, Transition, Tx, TxHandler, col, el, icon, row, spacer, text};
use rune_headless::{self as headless, Placement};

use super::dropdown_menu::{
    POPUP_GAP, popup_check, popup_highlight, popup_label, popup_list, popup_motion, popup_row, popup_row_text,
    popup_separator, popup_surface, popup_transition,
};
use crate::icons;
use crate::theme::{Finish, Surface, Theme};

/// The height of a select's trigger: the same as the Button sizes of the same name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectSize {
    /// 28 points tall, with 13-point text.
    Sm,
    /// 32 points tall.
    #[default]
    Default,
}

/// How a select's trigger is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectVariant {
    /// The raised surface of the outline button.
    #[default]
    Default,
    /// No surface until hovered, for editing a property inline.
    Ghost,
}

/// One option of a [`Select`].
pub struct SelectOption {
    id: String,
    label: String,
    group: Option<String>,
    disabled: bool,
}

impl SelectOption {
    /// An option with a stable `id` (the select's value) and the text it shows.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> SelectOption {
        SelectOption { id: id.into(), label: label.into(), group: None, disabled: false }
    }

    /// The group this option belongs to. Consecutive options of one group sit under its label,
    /// and a hairline separates one group from the next.
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// A disabled option is dimmed, skipped by the arrow keys and can't be chosen.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A select. The app owns the value and whether the list is open:
///
/// ```
/// # use notra_ui::{Select, SelectOption, Theme};
/// # struct App { frequency: String, open: bool }
/// # let (t, s, mut layer) = (Theme::notra(false), App { frequency: "weekly".into(), open: false }, Vec::new());
/// let field = Select::new("frequency")
///     .label("Frequency")
///     .options([SelectOption::new("daily", "Daily"), SelectOption::new("weekly", "Weekly")])
///     .value(Some(&s.frequency))
///     .open(s.open)
///     .width(192.0)
///     .on_toggle(|s: &mut App| s.open = !s.open)
///     .on_close(|s: &mut App| s.open = false)
///     .on_choose(|s: &mut App, id: &str| s.frequency = id.to_owned())
///     .build(&t, &mut layer);
/// ```
#[must_use]
pub struct Select {
    key: String,
    label: Option<String>,
    placeholder: String,
    options: Vec<SelectOption>,
    value: Option<String>,
    open: bool,
    disabled: bool,
    size: SelectSize,
    variant: SelectVariant,
    width: Option<f32>,
    toggle: Option<TxHandler>,
    close: Option<TxHandler>,
    choose: Option<headless::StrHandler>,
}

impl Select {
    /// A closed select. Its parts are keyed from `key`: `{key}-trigger`, `{key}-content` and
    /// `{key}-option-{id}`.
    pub fn new(key: impl Into<String>) -> Select {
        Select {
            key: key.into(),
            label: None,
            placeholder: String::new(),
            options: Vec::new(),
            value: None,
            open: false,
            disabled: false,
            size: SelectSize::Default,
            variant: SelectVariant::Default,
            width: None,
            toggle: None,
            close: None,
            choose: None,
        }
    }

    /// The select's name for assistive technology. Without one the placeholder names it.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Muted text the trigger shows while no option is selected.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn option(mut self, option: SelectOption) -> Self {
        self.options.push(option);
        self
    }

    pub fn options(mut self, options: impl IntoIterator<Item = SelectOption>) -> Self {
        self.options.extend(options);
        self
    }

    /// The id of the selected option.
    pub fn value(mut self, id: Option<&str>) -> Self {
        self.value = id.map(str::to_owned);
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn size(mut self, size: SelectSize) -> Self {
        self.size = size;
        self
    }

    pub fn variant(mut self, variant: SelectVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The width of the trigger, and of the list under it. Without one the trigger fits its
    /// value and the list is at least 144 points wide.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Called when the trigger is pressed: flip your open state.
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.toggle = Some(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Called when the list should close: Escape, a press outside, or a chosen option.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.close = Some(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    /// Called with the id of the option the user chose. With the list closed, Up and Down on
    /// the focused trigger step through the options and call this too.
    pub fn on_choose<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.choose = Some(Rc::new(move |s: StateAccess<'_>, id: &str, _: &mut Tx| f(s.downcast::<S>(), id)));
        self
    }

    /// Returns the trigger and, while open, pushes the list into `layer`.
    pub fn build(self, t: &Theme, layer: &mut Vec<El>) -> El {
        let c = &t.c;
        let (h, font) = match self.size {
            SelectSize::Sm => (28.0, t.ty.compact),
            SelectSize::Default => (32.0, t.ty.sm),
        };
        let current = self.value.as_deref().and_then(|v| self.options.iter().find(|o| o.id == v));
        let shown = match current {
            Some(o) => text(o.label.clone()).color(c.foreground),
            None => text(self.placeholder.clone()).color(c.muted_foreground),
        };

        let mut trigger = row()
            .h(h)
            .px(11.0)
            .gap(6.0)
            .center_y()
            .child(shown.key("value").font(font).truncate().a11y_hidden())
            .child(spacer().a11y_hidden())
            .child(icon(&icons::CHEVRONS_UP_DOWN, 16.0).key("chevron").color(c.muted_foreground).a11y_hidden())
            .motion(t.motion.fast);
        trigger = match self.width {
            Some(w) => trigger.w(w),
            None => trigger.w_fit(),
        };
        trigger = match self.variant {
            SelectVariant::Default => {
                let mut e = t.corner(t.raised(trigger, Surface::Neutral), 12.0);
                if self.open && t.finish == Finish::Depth {
                    // An open trigger settles into one flat shade, as Notra's outline button does.
                    e = e.fill(c.secondary).gradient(c.secondary, c.secondary);
                }
                if self.disabled { e } else { t.raised_hover(e, Surface::Neutral).press_offset(0.0, 1.0) }
            }
            SelectVariant::Ghost => {
                let e = t.corner(trigger, 12.0);
                let e = if self.open { e.fill(c.muted) } else { e };
                if self.disabled { e } else { e.hover_fill(c.muted) }
            }
        };
        if self.disabled {
            trigger = trigger.opacity(0.5);
        }
        let trigger = t.focus_ring(trigger);

        // Where a group ends: a hairline before the next group's label, or before the first
        // option that has no group.
        let boundaries: Vec<bool> =
            self.options.iter().enumerate().map(|(i, o)| i > 0 && o.group != self.options[i - 1].group).collect();

        let current_id = current.filter(|o| !o.disabled).map(|o| o.id.clone());
        let first_enabled = self.options.iter().find(|o| !o.disabled).map(|o| o.id.clone());

        let mut surface = col().items_stretch();
        surface = match self.width {
            Some(w) => surface.w(w),
            None => surface.min_w(144.0),
        };
        let theme = *t;
        let group_boundaries = boundaries.clone();
        let mut select = headless::Select::new(&self.key)
            .placeholder(self.placeholder)
            .current(self.value.as_deref())
            .open(self.open)
            .disabled(self.disabled)
            .step_closed(true)
            .placement(Placement::BottomStart)
            .gap(POPUP_GAP)
            .trigger(trigger)
            .surface(popup_surface(t, surface))
            .rows_container(popup_list().key("rows"))
            .render_group(move |i, group| {
                let label = popup_label(&theme, group, false).key(format!("group{i}"));
                if group_boundaries[i] {
                    col().items_stretch().gap(2.0).child(popup_separator(&theme, 2.0)).child(label)
                } else {
                    label
                }
            })
            .render_option(move |o| {
                let t = &theme;
                let mut e = popup_row(t, false)
                    .child(popup_row_text(t, o.label, false))
                    .child(spacer().a11y_hidden())
                    .child(popup_check(t, o.selected));
                if o.disabled {
                    e = e.opacity(0.5);
                } else {
                    e = popup_highlight(t, e, false);
                }
                if o.group.is_none() && boundaries[o.index] {
                    // The hairline sits in the gap above this row, 2 points in from its sides.
                    e = e.mt(9.0).child(
                        el().key("separator").pin(Some(2.0), Some(-6.0), Some(2.0), None).h(1.0).fill(t.c.row_border),
                    );
                }
                e
            })
            .wrap_anchored(|e| {
                let (side, align) = Placement::BottomStart.split();
                // Notra's list also drops 8 points into place from under its trigger, and lifts
                // back on the way out.
                popup_motion(e.transition(popup_transition(side, align).combined(Transition::offset(0.0, -8.0))))
                    .instant_changes()
            });
        if let Some(label) = self.label {
            select = select.label(label);
        }
        for o in self.options {
            let mut option = headless::SelectOption::new(o.id, o.label).disabled(o.disabled);
            if let Some(g) = o.group {
                option = option.group(g);
            }
            select = select.option(option);
        }
        if let Some(toggle) = self.toggle {
            // The list opens with its selected option highlighted, or its first one.
            let first = current_id
                .or(first_enabled)
                .filter(|_| !self.open)
                .map(|id| headless::select_option_key(&self.key, &id));
            select = select.on_toggle_handler(TxHandler::from_erased(move |s, tx| {
                toggle.call(s, tx);
                if let Some(first) = &first {
                    tx.focus_when_shown(first.clone(), true);
                }
            }));
        }
        if let Some(close) = self.close.clone() {
            select = select.on_close_handler(close);
        }
        if let Some(choose) = self.choose {
            // Choosing an option closes the list.
            let close = self.close;
            let open = self.open;
            select = select.on_choose_handler(Rc::new(move |mut s: StateAccess<'_>, id: &str, tx: &mut Tx| {
                choose(s.reborrow(), id, tx);
                if open && let Some(close) = &close {
                    close.call(s, tx);
                }
            }));
        }
        select.build(layer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Key, KeyEvent, Mods, Runtime};

    struct App {
        open: bool,
        value: Option<String>,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        let mut layer = Vec::new();
        let field = Select::new("freq")
            .label("Frequency")
            .placeholder("Pick one")
            .option(SelectOption::new("daily", "Daily").group("Frequency"))
            .option(SelectOption::new("weekly", "Weekly").group("Frequency"))
            .option(SelectOption::new("custom", "Custom").disabled(true))
            .value(s.value.as_deref())
            .open(s.open)
            .width(192.0)
            .on_toggle(|s: &mut App| s.open = !s.open)
            .on_close(|s: &mut App| s.open = false)
            .on_choose(|s: &mut App, id: &str| s.value = Some(id.to_owned()))
            .build(&t, &mut layer);
        crate::root(col().padding(24.0).items_start().child(field), layer)
    }

    fn runtime() -> Runtime<App> {
        let mut rt = Runtime::new(App { open: false, value: None }, view, (480.0, 360.0), Env::new(false, 2.0));
        rt.frame(0.0);
        rt
    }

    fn settle(rt: &mut Runtime<App>) {
        for _ in 0..40 {
            rt.frame(1.0 / 60.0);
        }
    }

    fn tap(rt: &mut Runtime<App>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("no element keyed {key:?}"));
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(rt);
    }

    #[test]
    fn choosing_an_option_sets_the_value_and_closes_the_list() {
        let mut rt = runtime();
        tap(&mut rt, "freq-trigger");
        assert!(rt.state.open);
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Frequency") && tree.contains("Weekly"), "the list is named: {tree}");

        tap(&mut rt, "freq-option-weekly");
        assert_eq!(rt.state.value.as_deref(), Some("weekly"));
        assert!(!rt.state.open);
        assert!(rt.find("freq-content").is_none());
    }

    #[test]
    fn a_disabled_option_cannot_be_chosen() {
        let mut rt = runtime();
        tap(&mut rt, "freq-trigger");
        tap(&mut rt, "freq-option-custom");
        assert_eq!(rt.state.value, None);
        assert!(rt.state.open);
    }

    #[test]
    fn arrows_on_the_closed_trigger_step_through_enabled_options() {
        let mut rt = runtime();
        rt.update(|_, tx| tx.focus("freq-trigger", true));
        rt.frame(0.0);
        let down = KeyEvent { key: Key::Down, mods: Mods::default() };
        rt.key(down.clone());
        settle(&mut rt);
        assert_eq!(rt.state.value.as_deref(), Some("daily"));
        rt.key(down.clone());
        settle(&mut rt);
        assert_eq!(rt.state.value.as_deref(), Some("weekly"));
        rt.key(down);
        settle(&mut rt);
        assert_eq!(rt.state.value.as_deref(), Some("weekly"), "the disabled option is skipped");
        assert!(!rt.state.open);
    }

    #[test]
    fn the_list_drops_8_points_into_place_while_it_fades_in_over_150_ms() {
        // Notra: the dropdown popup's `duration-150` ease-out with
        // `data-[side=bottom]:data-starting-style:-translate-y-2`.
        let mut rt = runtime();
        let (x, y) = rt.find("freq-trigger").expect("the trigger");
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        let mut seen = Vec::new();
        for _ in 0..12 {
            rt.frame(1.0 / 60.0);
            if let Some((rect, opacity)) = rt.presented("freq-content") {
                seen.push((rect[1] + rect[3] / 2.0, rect[3], opacity));
            }
        }
        let (rest, height, _) = seen[seen.len() - 1];
        assert_eq!(seen[seen.len() - 1].2, 1.0, "{seen:?}");
        for (i, frame) in [(0usize, 1usize), (2, 3), (5, 6)] {
            let p = crate::ease::OUT.eval(frame as f32 / 60.0 / 0.15);
            let (centre, h, opacity) = seen[i];
            assert!((opacity - p).abs() < 0.01, "fade at frame {frame}: {seen:?}");
            // It scales from 0.97 about its top edge and drops the 8 points.
            let top = centre - h / 2.0;
            let want = rest - height / 2.0 - 8.0 * (1.0 - p);
            assert!((top - want).abs() < 0.1, "drop at frame {frame}: top {top}, expected {want}");
        }
    }
}
