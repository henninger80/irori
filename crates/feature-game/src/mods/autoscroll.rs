//! Scrolling the page while a mod is dragged to its top or bottom edge, so a
//! mod can travel the whole of a long list.

use std::time::Duration;

use gpui_kit::{Context, ScrollHandle, Window, point, px};

use super::ModsPanel;

/// How close to the page's edge the pointer starts the scroll.
const EDGE: f32 = 80.;
/// Pixels scrolled per step at the very edge.
const MAX_STEP: f32 = 22.;
const TICK: Duration = Duration::from_millis(16);

/// How far to move the page for a pointer at `y` inside a page spanning
/// `top..bottom`: positive scrolls up, negative down, 0 away from the edges.
fn step_at(y: f32, top: f32, bottom: f32) -> f32 {
    let edge = EDGE.min((bottom - top) / 3.);
    if y < top + edge {
        MAX_STEP * ((top + edge - y) / edge).min(1.)
    } else if y > bottom - edge {
        -MAX_STEP * ((y - (bottom - edge)) / edge).min(1.)
    } else {
        0.
    }
}

impl ModsPanel {
    /// The page's scroll state, so a drag can scroll it.
    pub(crate) fn scrolling(mut self, page: ScrollHandle) -> Self {
        self.page_scroll = Some(page);
        self
    }

    /// Keep scrolling while a drag runs near the page's edge.
    pub(super) fn follow_drag(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.page_scroll.is_none() || self.autoscroll.is_some() {
            return;
        }
        self.autoscroll = Some(cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let more = this
                    .update_in(cx, |this, w, cx| {
                        let more = cx.has_active_drag() && this.scroll_step(w);
                        if !more {
                            this.autoscroll = None;
                        }
                        more
                    })
                    .unwrap_or(false);
                if !more {
                    break;
                }
            }
        }));
    }

    /// One step of the scroll; false once the drag is over.
    fn scroll_step(&self, window: &mut Window) -> bool {
        let Some(page) = &self.page_scroll else {
            return false;
        };
        let (bounds, offset) = (page.bounds(), page.offset());
        let (top, bottom): (f32, f32) = (bounds.top().into(), bounds.bottom().into());
        let step = step_at(window.mouse_position().y.into(), top, bottom);
        if step != 0. {
            let max: f32 = page.max_offset().y.into();
            let y: f32 = offset.y.into();
            let next = (y + step).clamp(-max.abs(), 0.);
            if next != y {
                page.set_offset(point(offset.x, px(next)));
                window.refresh();
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrolls_only_near_the_edges_and_faster_closer_to_them() {
        assert_eq!(step_at(400., 0., 800.), 0.);
        assert!(step_at(10., 0., 800.) > step_at(60., 0., 800.));
        assert!(step_at(60., 0., 800.) > 0.);
        assert!(step_at(790., 0., 800.) < step_at(740., 0., 800.));
        assert!(step_at(740., 0., 800.) < 0.);
        assert_eq!(step_at(-50., 0., 800.), MAX_STEP);
    }
}
