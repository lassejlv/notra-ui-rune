//! Gallery page: Calendar.

use notra_ui::{
    Button, ButtonSize, ButtonVariant, Calendar, CalendarDate, CalendarMonth, CalendarRange, CalendarState,
    CalendarView, Theme,
};
use rune::{El, Tx, col, row};

use crate::frame::{caption, page, section, specimen};
use crate::{Scene, State};

/// The gallery's "today": the calendar has no clock, an app passes the real date.
fn today() -> CalendarDate {
    date(2026, 12, 11)
}

fn date(y: i32, m: u8, d: u8) -> CalendarDate {
    CalendarDate::new(y, m, d).expect("a real date")
}

pub struct Demo {
    pub single: CalendarState,
    pub date: Option<CalendarDate>,
    pub range_view: CalendarState,
    pub range: CalendarRange,
    pub preview_view: CalendarState,
    pub preview: CalendarRange,
    pub picker_view: CalendarState,
    pub picked: Option<CalendarDate>,
    pub preset_view: CalendarState,
    pub preset: CalendarRange,
    pub preset_days: Option<i32>,
}

impl Default for Demo {
    fn default() -> Self {
        Demo {
            single: CalendarState::new(2026, 12),
            date: Some(today()),
            range_view: CalendarState::new(2026, 12),
            range: CalendarRange::new(date(2026, 12, 8), date(2026, 12, 18)),
            preview_view: CalendarState::new(2026, 12),
            preview: CalendarRange { from: Some(date(2026, 12, 15)), to: None },
            picker_view: CalendarState::new(2026, 12),
            picked: Some(date(2026, 12, 24)),
            preset_view: CalendarState::new(2026, 12),
            preset: CalendarRange::new(date(2026, 12, 5), today()),
            preset_days: Some(7),
        }
    }
}

pub const SCENES: &[Scene] = &[
    ("calendar_months", |s| {
        s.page = "calendar";
        s.calendar.picker_view.set_view(CalendarView::Months);
    }),
    ("calendar_years", |s| {
        s.page = "calendar";
        s.calendar.picker_view.set_view(CalendarView::Years);
        s.calendar.range = CalendarRange::new(date(2026, 12, 28), date(2027, 1, 9));
    }),
];

fn card(t: &Theme, content: El) -> El {
    row().radius(16.0).fill(t.c.card).border(1.0, t.c.border).child(content)
}

fn summary(t: &Theme, words: String) -> El {
    caption(t, &words)
}

fn long(d: CalendarDate) -> String {
    format!("{} {}, {}", CalendarDate::month_short_name(d.month()), d.day(), d.year())
}

fn range_words(range: CalendarRange) -> String {
    match (range.from, range.to) {
        (Some(from), Some(to)) => format!("{} to {}", long(from), long(to)),
        (Some(from), None) => format!("From {}: pick the other end", long(from)),
        _ => "Pick the first day".to_owned(),
    }
}

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let d = &s.calendar;

    let single = col()
        .gap(10.0)
        .items_center()
        .child(card(
            t,
            Calendar::new("single", &d.single)
                .selected(d.date)
                .today(today())
                .bind(|s: &mut State| &mut s.calendar.single, |s: &mut State, day, _: &mut Tx| s.calendar.date = Some(day))
                .build(t),
        ))
        .child(summary(t, d.date.map(long).unwrap_or_else(|| "No day picked".to_owned())));

    let range = col()
        .gap(10.0)
        .items_center()
        .child(card(
            t,
            Calendar::new("range", &d.range_view)
                .range(d.range)
                .months(2)
                .today(today())
                .bind(|s: &mut State| &mut s.calendar.range_view, |s: &mut State, day, _: &mut Tx| s.calendar.range.pick(day))
                .build(t),
        ))
        .child(summary(t, range_words(d.range)));

    let preview = col()
        .gap(10.0)
        .items_center()
        .child(card(
            t,
            Calendar::new("preview", &d.preview_view)
                .range(d.preview)
                .range_preview(true)
                .months(2)
                .today(today())
                .bind(
                    |s: &mut State| &mut s.calendar.preview_view,
                    |s: &mut State, day, _: &mut Tx| s.calendar.preview.pick(day),
                )
                .build(t),
        ))
        .child(summary(t, range_words(d.preview)));

    let picker = card(
        t,
        Calendar::new("picker", &d.picker_view)
            .selected(d.picked)
            .today(today())
            .picker(true)
            .bind(
                |s: &mut State| &mut s.calendar.picker_view,
                |s: &mut State, day, _: &mut Tx| s.calendar.picked = Some(day),
            )
            .build(t),
    );

    // Presets drive the calendar from outside: each sets the range and shows its last month.
    let mut presets = col().w(118.0).h_full().padding(8.0).gap(4.0).border_sides([0.0, 1.0, 0.0, 0.0], t.c.border);
    for days in [7, 14, 30, 90] {
        let on = d.preset_days == Some(days);
        presets = presets.child(
            Button::new(format!("Last {days} days"))
                .size(ButtonSize::Sm)
                .variant(if on { ButtonVariant::Outline } else { ButtonVariant::GhostMuted })
                .on_press(move |s: &mut State| {
                    let from = today().add_days(1 - days).unwrap_or(today());
                    s.calendar.preset = CalendarRange::new(from, today());
                    s.calendar.preset_days = Some(days);
                    s.calendar.preset_view.show(CalendarMonth::from_date(today()));
                })
                .build(t)
                .key(format!("preset-{days}"))
                .self_start(),
        );
    }
    let with_presets = card(
        t,
        row().items_stretch().child(presets).child(
            Calendar::new("presets", &d.preset_view)
                .range(d.preset)
                .today(today())
                .max(today())
                .cell_size(40.0)
                .bind(
                    |s: &mut State| &mut s.calendar.preset_view,
                    |s: &mut State, day, _: &mut Tx| {
                        s.calendar.preset.pick(day);
                        s.calendar.preset_days = None;
                    },
                )
                .build(t),
        ),
    );

    page(t, "Calendar", "A month grid for picking a day or a range, styled like the rest of Notra UI.")
        .child(section(t, "Single day").child(specimen(t, single)))
        .child(section(t, "Range").child(specimen(t, range)))
        .child(section(t, "Range preview").child(specimen(t, preview)))
        .child(section(t, "Month and year picker").child(specimen(t, picker)))
        .child(section(t, "Presets").child(specimen(t, with_presets)))
}
