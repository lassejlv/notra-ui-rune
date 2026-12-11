//! Gallery page: Fun Slider.

use notra_ui::{FunSlider, FunSliderPhase, FunSliderState, Theme};
use rune::{El, Tx, col};

use crate::frame::{caption, page, section, specimen};
use crate::{Scene, State};

#[derive(Default)]
pub struct Demo {
    pub publish: FunSliderState,
    pub failing: FunSliderState,
}

pub const SCENES: &[Scene] = &[
    ("fun_slider_pending", |s| {
        s.page = "fun_slider";
        s.fun_slider.publish = FunSliderState { phase: FunSliderPhase::Pending, progress: 1.0 };
        s.fun_slider.failing = FunSliderState { phase: FunSliderPhase::Dragging, progress: 0.45 };
    }),
    ("fun_slider_settled", |s| {
        s.page = "fun_slider";
        s.fun_slider.publish.succeed();
        s.fun_slider.failing.fail();
    }),
];

/// Runs `f` once the window's clock passes `due`, checking after each presented frame. The
/// gallery has no poll hook of its own; an app would use `tx.wake_at(due)` and its `poll`.
fn later(tx: &mut Tx, due: f64, f: fn(&mut State)) {
    tx.after_presented(move |s: &mut State, _, tx: &mut Tx| {
        if tx.clock() >= due {
            f(s);
        } else {
            later(tx, due, f);
        }
    });
}

fn frozen(t: &Theme, key: &str, label: &str, phase: FunSliderPhase, progress: f32, disabled: bool) -> El {
    let state = FunSliderState { phase, progress };
    col().w(300.0).gap(6.0).child(caption(t, label)).child(
        FunSlider::new(key, "Slide to publish", &state)
            .pending_label("Publishing 3 files")
            .success_label("Published")
            .detail("a1b2c3d")
            .error_label("Couldn't publish")
            .disabled(disabled)
            .build(t),
    )
}

pub fn view(s: &State, t: &Theme, _layer: &mut Vec<El>) -> El {
    let d = &s.fun_slider;
    let live = col()
        .w(400.0)
        .gap(16.0)
        .child(
            FunSlider::new("publish", "Slide to publish to main", &d.publish)
                .pending_label("Publishing 3 files to main")
                .success_label("Published to main")
                .detail("4f9c2ab")
                .error_label("Couldn't publish")
                .bind(
                    |s: &mut State| &mut s.fun_slider.publish,
                    |_: &mut State, tx: &mut Tx| {
                        let due = tx.clock() + 1.6;
                        later(tx, due, |s| s.fun_slider.publish.succeed());
                        later(tx, due + 3.0, |s| s.fun_slider.publish.reset());
                    },
                )
                .build(t),
        )
        .child(
            FunSlider::new("failing", "Slide to publish (this one fails)", &d.failing)
                .pending_label("Publishing 3 files to main")
                .success_label("Published to main")
                .error_label("Couldn't publish")
                .bind(
                    |s: &mut State| &mut s.fun_slider.failing,
                    |_: &mut State, tx: &mut Tx| {
                        let due = tx.clock() + 1.2;
                        later(tx, due, |s| s.fun_slider.failing.fail());
                        later(tx, due + 1.4, |s| {
                            if s.fun_slider.failing.phase == FunSliderPhase::Error {
                                s.fun_slider.failing.reset();
                            }
                        });
                    },
                )
                .build(t),
        );

    let states = rune::row()
        .w_full()
        .gaps(20.0, 24.0)
        .flex_wrap()
        .justify_center()
        .child(frozen(t, "s-idle", "Idle", FunSliderPhase::Idle, 0.0, false))
        .child(frozen(t, "s-drag", "Dragging", FunSliderPhase::Dragging, 0.4, false))
        .child(frozen(t, "s-far", "Far enough to confirm", FunSliderPhase::Dragging, 0.92, false))
        .child(frozen(t, "s-pending", "Pending", FunSliderPhase::Pending, 1.0, false))
        .child(frozen(t, "s-success", "Success", FunSliderPhase::Success, 1.0, false))
        .child(frozen(t, "s-error", "Error", FunSliderPhase::Error, 0.0, false))
        .child(frozen(t, "s-disabled", "Disabled", FunSliderPhase::Idle, 0.0, true));

    page(t, "Fun Slider", "Slide to confirm, with a little face on the thumb that reacts as you drag.")
        .child(section(t, "Slide to publish").child(specimen(t, live)))
        .child(section(t, "States").child(specimen(t, states)))
}
