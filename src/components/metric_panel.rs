//! Metric Panel: headline totals over a chart, in one grey shell. Pressing a total switches
//! the chart to its trend; without a handler the totals are read-only cells.

use rune::{Color, El, LineCap, Path, Shape, StateAccess, TextStyle, Tx, canvas_with, col, el, icon, row, text};
use rune_headless::{self as headless, ItemHandler};

use crate::icons;
use crate::theme::{Theme, css, ease, medium, mix, semibold, tabular};

use super::card::{card_panel, card_shell};

/// Whether a change is good news or bad news. It picks the delta chip's colour and arrow, not
/// the sign of the number: an error rate that fell is [`MetricPanelTone::Good`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MetricPanelTone {
    #[default]
    Good,
    Bad,
    /// No judgement: muted, without an arrow.
    Neutral,
}

/// One headline total.
#[derive(Clone, Debug)]
pub struct MetricPanelItem {
    id: String,
    label: String,
    value: String,
    delta: Option<(String, MetricPanelTone)>,
    muted: bool,
}

impl MetricPanelItem {
    /// A total with a stable `id`, the `label` above it and its formatted `value`.
    pub fn new(id: impl Into<String>, label: impl Into<String>, value: impl Into<String>) -> MetricPanelItem {
        MetricPanelItem { id: id.into(), label: label.into(), value: value.into(), delta: None, muted: false }
    }

    /// The change since the last period, as text ("+18%"), and whether it is good news.
    pub fn delta(mut self, text: impl Into<String>, tone: MetricPanelTone) -> Self {
        self.delta = Some((text.into(), tone));
        self
    }

    /// Draw the value muted: a dash for a number that is missing.
    pub fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }
}

/// Totals over a chart.
/// A headline metrics panel that pairs selectable KPI tiles with an optional chart.
///
/// ```
/// use notra_ui::{MetricPanel, MetricPanelItem, MetricPanelTone, Theme};
///
/// let t = Theme::notra(false);
/// let _el = MetricPanel::new("kpi", "Overview")
///     .item(MetricPanelItem::new("deploys", "Deployments", "42").delta("+14%", MetricPanelTone::Good))
///     .build(&t);
/// ```
#[must_use]
pub struct MetricPanel {
    key: String,
    label: String,
    items: Vec<MetricPanelItem>,
    columns: usize,
    selected: Option<usize>,
    on_select: Option<ItemHandler>,
    chart: Option<El>,
    chart_title: Option<String>,
    chart_action: Option<El>,
}

impl MetricPanel {
    /// A panel keyed `key`. `label` names the group of totals for assistive technology.
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> MetricPanel {
        MetricPanel {
            key: key.into(),
            label: label.into(),
            items: Vec::new(),
            columns: 2,
            selected: None,
            on_select: None,
            chart: None,
            chart_title: None,
            chart_action: None,
        }
    }

    /// Adds one total.
    pub fn item(mut self, item: MetricPanelItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds totals.
    pub fn items(mut self, items: impl IntoIterator<Item = MetricPanelItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// How many totals sit in a row: two in a narrow panel, three or four in a wide one.
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns.max(1);
        self
    }

    /// The total the chart shows, by index. With [`Self::on_select`] it is the raised tile.
    pub fn selected(mut self, index: usize) -> Self {
        self.selected = Some(index);
        self
    }

    /// Makes the totals tiles that switch the chart: called with a tile's index and id when it
    /// is pressed. One tile always stays selected.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S, usize, &str) + 'static) -> Self {
        self.on_select = Some(std::rc::Rc::new(move |s: StateAccess<'_>, i: usize, id: &str, _: &mut Tx| {
            if let Some(s) = s.cast::<S>() {
                f(s, i, id);
            }
        }));
        self
    }

    /// The raised card under the totals, with `chart` in it. [`metric_panel_area_chart`] draws
    /// a series; any element works.
    pub fn chart(mut self, title: impl Into<String>, chart: El) -> Self {
        self.chart_title = Some(title.into());
        self.chart = Some(chart);
        self
    }

    /// Controls at the end of the chart's title row: a legend, a range.
    pub fn chart_action(mut self, e: El) -> Self {
        self.chart_action = Some(e);
        self
    }

    pub fn build(self, t: &Theme) -> El {
        let c = &t.c;
        let tiles = self.on_select.is_some();
        let has_chart = self.chart.is_some();
        let count = self.items.len();
        let columns = self.columns.min(count.max(1));
        let mut shell = card_shell(t, col().key(self.key.clone()).w_full().min_w(0.0).px(3.0).pb(3.0).pt(1.0));

        if tiles {
            let selected = self.selected.unwrap_or(0).min(count.saturating_sub(1));
            let mut group = headless::Segmented::new(format!("{}-totals", self.key))
                .as_toggle()
                .label(self.label)
                .container(el().w_full().equal_columns(columns).gap(2.0).pt(2.0))
                .selected(selected);
            for (i, item) in self.items.into_iter().enumerate() {
                let on = i == selected;
                let ink = if on { c.foreground } else { c.muted_foreground };
                let mut tile =
                    col().key(format!("{}-item-{}", self.key, item.id)).min_w(0.0).padding(17.0).gap(8.0).radius(13.0);
                tile = tile.child(label_text(t, &item.label, ink).group_color(c.foreground)).child(
                    col()
                        .gap(8.0)
                        .items_start()
                        .child(value_text(t, &item.value, ink).group_color(c.foreground))
                        .children(item.delta.as_ref().map(|(d, tone)| delta_chip(t, d, *tone))),
                );
                // The pressed tile is raised like the chart; the others light up under the pointer.
                // Notra: `transition-colors` (150 ms) on the tile; the card shadow does not animate.
                let colors = css(150.0, ease::IN_OUT);
                tile = if on { card_panel(t, tile) } else { tile.hover_group_pointer().hover_motion(colors, colors) };
                tile = tile.motion(t.motion.fast).focus_ring(2.0, -2.0, c.ring);
                let description = item.delta.map(|(d, _)| format!("{}, {d}", item.value)).unwrap_or(item.value);
                group =
                    group.item(headless::SegmentedItem::new(item.id, item.label).description(description).visual(tile));
            }
            if let Some(h) = self.on_select {
                group = group.on_select_handler(h);
            }
            shell = shell.child(group.build());
        } else if count > 0 {
            let rows = count.div_ceil(columns);
            let mut grid = el().key(format!("{}-totals", self.key)).role("group").label(self.label).w_full();
            grid = grid.equal_columns(columns);
            for (i, item) in self.items.into_iter().enumerate() {
                let (r, col_i) = (i / columns, i % columns);
                let last_row = r + 1 == rows;
                let mut cell = col()
                    .key(format!("{}-item-{}", self.key, item.id))
                    .min_w(0.0)
                    .px(20.0)
                    .pt(16.0)
                    // The chart overlaps the last row's bottom padding, so its dividers end behind
                    // the chart's corners.
                    .pb(if last_row && has_chart { 36.0 } else { 16.0 })
                    .gap(8.0)
                    .role("group")
                    .label(item.label.clone());
                let value_ink = if item.muted { c.muted_foreground } else { c.foreground };
                cell = cell.child(label_text(t, &item.label, c.foreground.alpha(0.75))).child(
                    row()
                        .gap(12.0)
                        .center_y()
                        .flex_wrap()
                        .child(value_text(t, &item.value, value_ink))
                        .children(item.delta.as_ref().map(|(d, tone)| delta_chip(t, d, *tone))),
                );
                let right = if col_i + 1 < columns && i + 1 < count { 1.0 } else { 0.0 };
                let bottom = if last_row { 0.0 } else { 1.0 };
                if right + bottom > 0.0 {
                    cell = cell.border_sides([0.0, right, bottom, 0.0], c.border);
                }
                grid = grid.child(cell);
            }
            shell = shell.child(grid);
        }

        if let Some(chart) = self.chart {
            let mut head = row().key("chart-header").w_full().mb(12.0).gap(12.0).center_y().justify_between();
            if let Some(title) = self.chart_title {
                head = head.child(
                    text(title).key("chart-title").role("heading").level(3).font(medium(t.ty.sm)).color(c.foreground),
                );
            }
            if let Some(action) = self.chart_action {
                head = head.child(row().gap(8.0).center_y().child(action));
            }
            let mut card = card_panel(t, col().key(format!("{}-chart", self.key)).w_full().padding(17.0));
            // After cells the chart rides up over their padding; after tiles it sits 2 points below.
            card = if tiles || count == 0 { card.mt(2.0) } else { card.mt(-20.0) };
            shell = shell.child(card.child(head).child(chart));
        }
        shell
    }
}

fn label_text(t: &Theme, label: &str, ink: Color) -> El {
    let font = TextStyle { tracking: -0.35, ..semibold(t.ty.sm) };
    text(label.to_owned()).key("label").font(font).color(ink).truncate().a11y_hidden()
}

fn value_text(t: &Theme, value: &str, ink: Color) -> El {
    let font = TextStyle { tracking: -0.6, line_height: 24.0, ..tabular(semibold(t.ty.xl2)) };
    text(value.to_owned()).key("value").font(font).color(ink)
}

/// The small change badge beside a total: a tinted chip in the tone's status colour.
fn delta_chip(t: &Theme, delta: &str, tone: MetricPanelTone) -> El {
    let c = &t.c;
    let (base, glyph) = match tone {
        MetricPanelTone::Good => (c.success, Some(&icons::ARROW_UP_RIGHT)),
        MetricPanelTone::Bad => (c.destructive, Some(&icons::ARROW_DOWN_RIGHT)),
        MetricPanelTone::Neutral => (c.muted_foreground, None),
    };
    // The text is a step toward the page's text colour so it reads on the tint.
    let ink = mix(base, c.foreground, 0.3);
    let mut chip = row().key("delta").h(20.0).px(9.0).gap(4.0).center().radius(6.0);
    chip = chip.fill(base.alpha(if t.dark { 0.2 } else { 0.1 }));
    if let Some(g) = glyph {
        chip = chip.child(icon(g, 12.0).color(ink).a11y_hidden());
    }
    chip.child(text(delta.to_owned()).font(tabular(medium(t.ty.xs))).color(ink))
}

/// An area chart of `values` from left to right: a line in the theme's primary colour over a
/// soft wash, `height` points tall and as wide as its parent. The line starts and ends at the
/// edges, and the lowest value sits a little above the floor.
pub fn metric_panel_area_chart(t: &Theme, values: &[f32], height: f32) -> El {
    let values: Vec<f32> = values.iter().copied().filter(|v| v.is_finite()).collect();
    let line = t.c.primary;
    let wash = t.c.primary.alpha(if t.dark { 0.16 } else { 0.1 });
    let label = match (values.first(), values.last()) {
        (Some(a), Some(b)) => format!("Trend from {a} to {b} over {} points", values.len()),
        _ => "No data".to_owned(),
    };
    canvas_with(move |[w, h], _| {
        let mut shape = Shape::new();
        if values.len() < 2 || w <= 0.0 || h <= 0.0 {
            return shape;
        }
        let (lo, hi) = values.iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
        let span = (hi - lo).max(f32::EPSILON);
        // Leave room for the stroke at the top and a floor under the lowest point.
        let (top, bottom) = (2.0, h - h * 0.06 - 1.0);
        let step = w / (values.len() - 1) as f32;
        let points: Vec<[f32; 2]> = values
            .iter()
            .enumerate()
            .map(|(i, v)| [i as f32 * step, bottom - (v - lo) / span * (bottom - top)])
            .collect();
        let mut area = Path::new().move_to([0.0, h]);
        for p in &points {
            area = area.line_to(*p);
        }
        area = area.line_to([w, h]).close();
        shape = shape.fill_path(&area, wash);
        shape.stroke_with(points, false, 1.5, LineCap::Round, line)
    })
    .key("chart")
    .w_full()
    .h(height)
    .label(label)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Cx, Env, Runtime};

    #[derive(Default)]
    struct App {
        metric: usize,
    }

    fn view(s: &App, _: &mut Cx<App>) -> El {
        let t = Theme::notra(false);
        col().w_full().padding(20.0).child(
            MetricPanel::new("panel", "Totals")
                .item(MetricPanelItem::new("calls", "Tool calls", "12,480").delta("+18%", MetricPanelTone::Good))
                .item(MetricPanelItem::new("errors", "Error rate", "1.4%").delta("+0.3%", MetricPanelTone::Bad))
                .selected(s.metric)
                .on_select(|s: &mut App, i, _| s.metric = i)
                .chart("Trend", metric_panel_area_chart(&t, &[1.0, 3.0, 2.0], 80.0))
                .build(&t),
        )
    }

    #[test]
    fn pressing_a_total_selects_it() {
        let mut rt = Runtime::new(App::default(), view, (560.0, 360.0), Env::new(false, 2.0));
        rt.frame(0.0);
        let (x, y) = rt.find("panel-item-errors").expect("the tile is drawn");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        for _ in 0..20 {
            rt.frame(1.0 / 60.0);
        }
        assert_eq!(rt.state.metric, 1);
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Error rate") && tree.contains("Totals"), "tiles and their group are named");
        assert!(rt.find("panel-chart").is_some());
    }

    #[test]
    fn read_only_totals_take_no_presses() {
        fn cells(_: &App, _: &mut Cx<App>) -> El {
            let t = Theme::notra(true);
            MetricPanel::new("panel", "Totals").item(MetricPanelItem::new("a", "Visits", "10")).build(&t)
        }
        let mut rt = Runtime::new(App::default(), cells, (300.0, 120.0), Env::new(true, 2.0));
        rt.frame(0.0);
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("Visits"));
        assert!(!tree.contains("\"button\""), "cells are not buttons");
    }
}
