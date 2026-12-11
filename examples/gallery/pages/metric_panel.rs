//! Gallery page: Metric Panel.

use notra_ui::{MetricPanel, MetricPanelItem, MetricPanelTone, Theme, metric_panel_area_chart};
use rune::{El, col};

use crate::frame::{page, section, specimen};
use crate::{Scene, State};

#[derive(Default)]
pub struct Demo {
    pub metric: usize,
}

pub const SCENES: &[Scene] = &[("metric_panel_latency", |s| {
    s.page = "metric_panel";
    s.metric_panel.metric = 3;
})];

/// A total: id, label, value, change, tone and its last seven days.
type Series = (&'static str, &'static str, &'static str, &'static str, MetricPanelTone, [f32; 7]);

const SERIES: [Series; 4] = [
    ("calls", "Tool calls", "12,480", "+18%", MetricPanelTone::Good, [820.0, 1240.0, 1460.0, 1100.0, 1980.0, 2230.0, 2210.0]),
    ("sessions", "Sessions", "1,906", "+6%", MetricPanelTone::Good, [240.0, 260.0, 255.0, 290.0, 270.0, 300.0, 291.0]),
    ("errors", "Error rate", "1.4%", "\u{2212}0.3%", MetricPanelTone::Good, [2.1, 1.9, 1.8, 1.9, 1.6, 1.5, 1.4]),
    ("latency", "p95 latency", "842 ms", "+12%", MetricPanelTone::Bad, [710.0, 730.0, 705.0, 760.0, 790.0, 835.0, 842.0]),
];

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let metric = s.metric_panel.metric.min(SERIES.len() - 1);
    let totals = SERIES.map(|(id, label, value, delta, tone, _)| MetricPanelItem::new(id, label, value).delta(delta, tone));

    let overview = MetricPanel::new("overview", "Agent totals")
        .items(totals)
        .selected(metric)
        .on_select(|s: &mut State, i, _| s.metric_panel.metric = i)
        .chart(SERIES[metric].1, metric_panel_area_chart(t, &SERIES[metric].5, 180.0))
        .build(t);

    let read_only = MetricPanel::new("visibility", "AI visibility")
        .item(MetricPanelItem::new("crawler", "Crawler requests", "1,240").delta("+40%", MetricPanelTone::Good))
        .item(MetricPanelItem::new("cited", "Cited in answer", "318").delta("+25%", MetricPanelTone::Good))
        .item(MetricPanelItem::new("referrals", "AI referrals", "92").delta("+8%", MetricPanelTone::Good))
        .item(MetricPanelItem::new("conversions", "Conversions", "14").delta("+2%", MetricPanelTone::Good))
        .build(t);

    let with_chart = MetricPanel::new("traffic", "Traffic")
        .columns(3)
        .item(MetricPanelItem::new("visits", "Visits", "48,210").delta("+9%", MetricPanelTone::Good))
        .item(MetricPanelItem::new("bounce", "Bounce rate", "37%").delta("+4%", MetricPanelTone::Bad))
        .item(MetricPanelItem::new("duration", "Avg. duration", "\u{2014}").muted(true))
        .chart("Visits", metric_panel_area_chart(t, &[31.0, 34.0, 30.0, 38.0, 41.0, 44.0, 43.0, 48.0], 140.0))
        .build(t);

    page(t, "Metric Panel", "Headline totals over a chart. Pressing a total switches the chart to its trend.")
        .child(section(t, "Totals that switch the chart").child(specimen(t, col().w(622.0).child(overview))))
        .child(section(t, "Read-only totals").child(specimen(t, col().w(622.0).child(read_only))))
        .child(section(t, "Read-only totals over a chart").child(specimen(t, col().w(622.0).child(with_chart))))
}
