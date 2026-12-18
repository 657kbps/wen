use std::time::{Duration, Instant};

use gpui::{Context, SharedString, Task, Window, div, prelude::*};

const FADE_MS: u64 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FadePhase {
    Idle,
    FadingOut,
    FadingIn,
}

/// Text label that cross-swaps content by fading out (100ms), swapping text,
/// and fading back in (100ms), matching src/components/SequentialFadeText.tsx.
pub struct SequentialFadeText {
    shown: SharedString,
    pending: SharedString,
    phase: FadePhase,
    phase_started: Instant,
    timer: Option<Task<()>>,
}

impl SequentialFadeText {
    pub fn new(initial: impl Into<SharedString>) -> Self {
        let s: SharedString = initial.into();
        Self {
            shown: s.clone(),
            pending: s,
            phase: FadePhase::Idle,
            phase_started: Instant::now(),
            timer: None,
        }
    }

    pub fn sync_value_silent(&mut self, value: impl Into<SharedString>, cx: &mut Context<Self>) {
        let next: SharedString = value.into();
        self.pending = next.clone();
        if next == self.shown {
            return;
        }
        // First reveal after blank: appear immediately without scheduling an extra frame.
        if self.shown.is_empty() && !next.is_empty() {
            self.shown = next;
            self.phase = FadePhase::Idle;
            self.timer = None;
            return;
        }
        if self.phase == FadePhase::Idle {
            self.start_fade_out(cx);
        }
    }

    pub fn reset(&mut self, value: impl Into<SharedString>) {
        let s: SharedString = value.into();
        self.shown = s.clone();
        self.pending = s;
        self.phase = FadePhase::Idle;
        self.timer = None;
    }

    fn start_fade_out(&mut self, cx: &mut Context<Self>) {
        self.phase = FadePhase::FadingOut;
        self.phase_started = Instant::now();
        self.timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(FADE_MS))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.shown = this.pending.clone();
                this.start_fade_in(cx);
            });
        }));
        cx.notify();
    }

    fn start_fade_in(&mut self, cx: &mut Context<Self>) {
        self.phase = FadePhase::FadingIn;
        self.phase_started = Instant::now();
        self.timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(FADE_MS))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.pending != this.shown {
                    this.start_fade_out(cx);
                } else {
                    this.phase = FadePhase::Idle;
                    this.timer = None;
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }

    pub fn current_opacity(&self) -> f32 {
        let elapsed = self.phase_started.elapsed().as_secs_f32() * 1000.0;
        let t = (elapsed / FADE_MS as f32).clamp(0.0, 1.0);
        // Smooth CSS `ease` approximation
        let eased = t * t * (3.0 - 2.0 * t);
        match self.phase {
            FadePhase::Idle => 1.0,
            FadePhase::FadingOut => 1.0 - eased,
            FadePhase::FadingIn => eased,
        }
    }

    pub fn render_label(&self, window: &mut Window) -> impl IntoElement {
        if self.phase != FadePhase::Idle {
            window.request_animation_frame();
        }
        div()
            .min_w_0()
            .overflow_hidden()
            .text_ellipsis()
            .whitespace_nowrap()
            .opacity(self.current_opacity())
            .child(self.shown.clone())
    }
}
