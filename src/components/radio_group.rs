//! Radio Group: one choice out of a few, as a list of radios or as selectable cards. The
//! selected radio takes the Depth surface of the primary button and its dot scales in.

use rune::{Color, Cursor, El, Tx, col, el, row, text};
use rune_headless as headless;

use super::checkbox::{choice_box, choice_box_plain, choice_text};
use crate::theme::{Finish, Theme, black, css, ease, inset, medium, mix, out_spring, shadow, white};

/// How a [`RadioGroup`] lays its options out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RadioGroupLayout {
    /// A column of radios, each with its label beside it.
    #[default]
    List,
    /// A row of cards. The whole card selects its option.
    Cards,
}

/// One option of a [`RadioGroup`].
pub struct RadioGroupItem {
    id: String,
    label: String,
    description: Option<String>,
    disabled: bool,
}

impl RadioGroupItem {
    /// An option with a stable `id` and the `label` shown beside its radio.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> RadioGroupItem {
        RadioGroupItem { id: id.into(), label: label.into(), description: None, disabled: false }
    }

    /// A muted line under the label. Assistive technology reads it after the name.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Dim this option and skip it with the pointer and the arrow keys.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

type Wire = Box<dyn FnOnce(headless::RadioGroup) -> headless::RadioGroup>;

/// A group of radios. The app owns the choice: pass the selected id and store the new one in
/// `on_select`.
/// A mutually exclusive group of radio options or selectable cards.
///
/// ```
/// use notra_ui::{RadioGroup, RadioGroupItem, Theme};
///
/// let t = Theme::notra(false);
/// let _el = RadioGroup::new("plan")
///     .item(RadioGroupItem::new("pro", "Pro"))
///     .selected(Some("pro"))
///     .build(&t);
/// ```
#[must_use]
pub struct RadioGroup {
    key: String,
    label: Option<String>,
    items: Vec<RadioGroupItem>,
    selected: Option<String>,
    layout: RadioGroupLayout,
    columns: Option<usize>,
    disabled: bool,
    invalid: bool,
    wire: Option<Wire>,
}

impl RadioGroup {
    /// A group keyed `key`. Its options are keyed `item-<id>`.
    pub fn new(key: impl Into<String>) -> RadioGroup {
        RadioGroup {
            key: key.into(),
            label: None,
            items: Vec::new(),
            selected: None,
            layout: RadioGroupLayout::List,
            columns: None,
            disabled: false,
            invalid: false,
            wire: None,
        }
    }

    /// Names the group for assistive technology.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Adds an option.
    pub fn item(mut self, item: RadioGroupItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds several options.
    pub fn items(mut self, items: impl IntoIterator<Item = RadioGroupItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// The id of the selected option, if any.
    pub fn selected(mut self, id: Option<&str>) -> Self {
        self.selected = id.map(str::to_owned);
        self
    }

    /// List or cards.
    pub fn layout(mut self, layout: RadioGroupLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Lay the options out as selectable cards.
    pub fn cards(self) -> Self {
        self.layout(RadioGroupLayout::Cards)
    }

    /// How many cards share a row. Without it every card sits in one row.
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = Some(columns.max(1));
        self
    }

    /// Dim every option and ignore input.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Mark the choice as wrong: destructive borders with a soft ring.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Called with the id of the option the user picked, by pointer, Space or the arrow keys.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.wire = Some(Box::new(move |g| g.on_select(move |s: &mut S, _, id| f(s, id))));
        self
    }

    /// [`Self::on_select`] with the change's [`Tx`].
    pub fn on_select_tx<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.wire = Some(Box::new(move |g| g.on_select_tx(move |s: &mut S, _, id, tx| f(s, id, tx))));
        self
    }

    /// Builds the group. Each option is keyed `item-<id>`, with `control`, `label` and
    /// `description` inside it.
    pub fn build(self, t: &Theme) -> El {
        let container = match self.layout {
            RadioGroupLayout::List => col().gap(12.0),
            RadioGroupLayout::Cards => {
                let n = self.columns.unwrap_or(self.items.len()).max(1);
                row().w_full().equal_columns(n).gaps(12.0, 12.0)
            }
        };
        let mut group = headless::RadioGroup::new(self.key)
            .container(container)
            .selected_id(self.selected.as_deref())
            .disabled(self.disabled);
        if let Some(l) = self.label {
            group = group.label(l);
        }
        for item in self.items {
            let on = self.selected.as_deref() == Some(item.id.as_str());
            let disabled = self.disabled || item.disabled;
            let visual = match self.layout {
                RadioGroupLayout::List => list_item(t, &item, on, disabled, self.invalid),
                RadioGroupLayout::Cards => card(t, &item, on, disabled, self.invalid),
            };
            let mut radio = headless::RadioItem::new(item.id, item.label).disabled(item.disabled).visual(visual);
            if let Some(d) = item.description {
                radio = radio.description(d);
            }
            group = group.item(radio);
        }
        if let Some(wire) = self.wire {
            group = wire(group);
        }
        group.build()
    }
}

/// The dot of a radio. It is always there: selected, it grows from nothing and fades in over
/// Notra's 150 ms, and it shrinks back the same way.
fn dot(ink: Color, on: bool) -> El {
    let pop = css(150.0, ease::OUT);
    el().key("dot")
        .size(6.0, 6.0)
        .radius(3.0)
        .fill(ink)
        .scale(if on { 1.0 } else { 0.0 })
        .opacity(if on { 1.0 } else { 0.0 })
        .scale_motion(pop)
        .opacity_motion(pop)
        .a11y_hidden()
}

fn radio(t: &Theme, on: bool, invalid: bool, ring: bool) -> El {
    let control = if ring { choice_box(t, on, invalid) } else { choice_box_plain(t, on, invalid) }.radius(8.0);
    control.child(dot(t.c.primary_foreground, on))
}

fn list_item(t: &Theme, item: &RadioGroupItem, on: bool, disabled: bool, invalid: bool) -> El {
    let mut control = radio(t, on, invalid, true);
    if disabled {
        control = control.opacity(0.5);
    }
    let mut e = row().key(format!("item-{}", item.id)).gap(8.0);
    e = if item.description.is_some() { e.items_start().child(control.mt(2.0)) } else { e.center_y().child(control) };
    if let Some(content) = choice_text(t, Some(&item.label), item.description.as_deref(), disabled) {
        e = e.child(content);
    }
    if disabled { e } else { e.cursor(Cursor::Pointer) }
}

fn card(t: &Theme, item: &RadioGroupItem, on: bool, disabled: bool, invalid: bool) -> El {
    let c = &t.c;
    let mut content = col().gap(2.0).grow(1.0).shrink().min_w(0.0).a11y_hidden();
    content = content.child(text(item.label.clone()).key("label").font(medium(t.ty.sm)).color(c.foreground));
    if let Some(d) = item.description.as_deref() {
        content =
            content.child(text(d.to_owned()).key("description").font(t.ty.compact).color(c.muted_foreground).wrap());
    }

    // 14 points of padding inside a 1 point border, which takes no layout space here.
    let mut e = row()
        .key(format!("item-{}", item.id))
        .gap(12.0)
        .items_start()
        .padding(15.0)
        .motion(out_spring(150.0))
        .child(radio(t, on, invalid, false).mt(2.0))
        .child(content);

    let rim = inset(1.0, 0.0, white(if t.dark { 0.06 } else { 0.7 }));
    let drop = shadow(1.0, 2.0, 0.0, black(if t.dark { 0.4 } else { 0.06 }));
    let flat_base = if t.dark { c.secondary } else { c.background };
    e = match (t.finish, on) {
        (Finish::Depth, false) => {
            let (top, bottom) = if t.dark {
                (c.input.alpha(0.6), c.muted.alpha(0.6))
            } else {
                (c.background, mix(c.muted, c.background, 0.4))
            };
            e.fill(bottom).gradient(top, bottom).border(1.0, c.border).box_shadow(rim).box_shadow(drop)
        }
        (Finish::Depth, true) => {
            let (a, b) = if t.dark { (0.10, 0.16) } else { (0.04, 0.10) };
            // No fill under the wash, so keep the shadows outside the box.
            e.fill(Color::TRANSPARENT)
                .shadow_outside()
                .gradient(c.primary.alpha(a), c.primary.alpha(b))
                .border(1.0, c.primary.alpha(0.6))
                .box_shadow(rim)
                .box_shadow(shadow(0.0, 0.0, 1.0, c.primary))
                .box_shadow(drop)
        }
        (Finish::Flat, false) => e.fill(flat_base).border(1.0, c.border).box_shadow(drop),
        (Finish::Flat, true) => e
            .fill(mix(flat_base, c.primary, 0.08))
            .border(1.0, c.primary)
            .box_shadow(shadow(0.0, 0.0, 1.0, c.primary))
            .box_shadow(drop),
    };
    if invalid {
        e = e.border(1.0, c.destructive).box_shadow(shadow(
            0.0,
            0.0,
            3.0,
            c.destructive.alpha(if t.dark { 0.4 } else { 0.2 }),
        ));
    }
    e = t.corner(e, 20.0).focus_ring(3.0, 0.0, c.ring).focus_border(c.ring);
    if disabled { e.opacity(0.5) } else { e.cursor(Cursor::Pointer) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Key, KeyEvent, Mods, Runtime};

    struct App {
        cadence: String,
        plan: String,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        col()
            .padding(20.0)
            .gap(20.0)
            .child(
                RadioGroup::new("cadence")
                    .label("Publish changelog")
                    .item(RadioGroupItem::new("release", "Every release"))
                    .item(RadioGroupItem::new("weekly", "Weekly").description("One entry on Monday."))
                    .item(RadioGroupItem::new("never", "Never").disabled(true))
                    .item(RadioGroupItem::new("manual", "Manually"))
                    .selected(Some(&s.cadence))
                    .on_select(|s: &mut App, id| s.cadence = id.to_owned())
                    .build(&t),
            )
            .child(
                RadioGroup::new("plan")
                    .label("Plan")
                    .cards()
                    .item(RadioGroupItem::new("basic", "Basic").description("3 seats"))
                    .item(RadioGroupItem::new("pro", "Pro").description("10 seats"))
                    .selected(Some(&s.plan))
                    .on_select(|s: &mut App, id| s.plan = id.to_owned())
                    .build(&t),
            )
    }

    fn runtime() -> Runtime<App> {
        let state = App { cadence: "weekly".into(), plan: "basic".into() };
        let mut rt = Runtime::new(state, view, (480.0, 360.0), Env::new(false, 2.0));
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
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        settle(rt);
    }

    #[test]
    fn a_press_on_the_radio_or_its_label_selects_it() {
        let mut rt = runtime();
        let shown = |rt: &Runtime<App>, id: &str| rt.presented(&format!("item-{id}/control/dot")).unwrap().1;
        assert_eq!(shown(&rt, "weekly"), 1.0, "the selected radio shows its dot");
        assert_eq!(shown(&rt, "release"), 0.0);
        tap(&mut rt, "item-release/control");
        assert_eq!(rt.state.cadence, "release");
        assert_eq!(shown(&rt, "release"), 1.0);
        assert_eq!(shown(&rt, "weekly"), 0.0);
        tap(&mut rt, "item-manual/label");
        assert_eq!(rt.state.cadence, "manual");
    }

    #[test]
    fn the_dot_grows_from_nothing_on_notras_150_ms_ease_out() {
        let mut rt = runtime();
        let dot = "item-release/control/dot";
        assert_eq!(rt.presented_pose(dot).unwrap().scale(), 0.0, "an unselected radio's dot is scaled away");
        let (x, y) = rt.find("item-release/control").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        let curve = crate::ease::OUT;
        for ms in [50.0_f32, 100.0] {
            for _ in 0..3 {
                rt.frame(1.0 / 60.0);
            }
            let (scale, opacity) = (rt.presented_pose(dot).unwrap().scale(), rt.presented(dot).unwrap().1);
            let want = curve.eval(ms / 150.0);
            assert!((scale - want).abs() < 0.02, "at {ms} ms the dot is at scale {scale}, Notra's curve says {want}");
            assert!((opacity - want).abs() < 0.02, "at {ms} ms the dot's opacity is {opacity}, expected {want}");
        }
        settle(&mut rt);
        assert_eq!(rt.presented_pose(dot).unwrap().scale(), 1.0);
        assert_eq!(rt.presented_pose("item-weekly/control/dot").unwrap().scale(), 0.0, "the old dot shrank away");
    }

    #[test]
    fn a_disabled_option_ignores_presses() {
        let mut rt = runtime();
        tap(&mut rt, "item-never/control");
        assert_eq!(rt.state.cadence, "weekly");
    }

    #[test]
    fn arrow_keys_move_the_selection_past_disabled_options() {
        let mut rt = runtime();
        rt.update(|_, tx| tx.focus("item-weekly", true));
        rt.frame(0.0);
        rt.key(KeyEvent { key: Key::Down, mods: Mods::default() });
        settle(&mut rt);
        assert_eq!(rt.state.cadence, "manual", "Down skips the disabled option");
        rt.key(KeyEvent { key: Key::Up, mods: Mods::default() });
        settle(&mut rt);
        assert_eq!(rt.state.cadence, "weekly");
    }

    #[test]
    fn a_press_anywhere_on_a_card_selects_it() {
        let mut rt = runtime();
        tap(&mut rt, "item-pro/description");
        assert_eq!(rt.state.plan, "pro");
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Publish changelog") && tree.contains("10 seats"), "group and options are named");
    }
}
