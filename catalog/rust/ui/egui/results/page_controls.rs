//! Keyboard-focusable slice pagination with a compact wrapping layout.

use std::{num::NonZeroUsize, ops::Range};

use eframe::egui::{Button, Response, RichText, Ui};

use crate::page_range::page_range;

/// Pagination results for the current frame.
pub struct PageControlsResponse {
    /// Valid half-open slice range after normalization and navigation.
    pub range: Range<usize>,
    /// Previous-page button response, with the enabled state when drawn.
    pub previous: Response,
    /// Next-page button response, with the enabled state when drawn.
    pub next: Response,
}

/// Shows the current item span and lets the user move between pages.
///
/// An out-of-range page index is clamped to the last page. An empty slice has
/// index zero, an empty range and no enabled navigation actions. The index
/// remains zero-based, while the displayed item positions are one-based. For
/// example, 13 items with page size five and index two display "11–13 of 13".
/// The caller can immediately use the returned range to obtain visible items.
pub fn page_controls(
    ui: &mut Ui,
    item_count: usize,
    page_size: NonZeroUsize,
    page_index: &mut usize,
) -> PageControlsResponse {
    let last_page = item_count.div_ceil(page_size.get()).saturating_sub(1);
    *page_index = (*page_index).min(last_page);
    ui.horizontal_wrapped(|ui| {
        let previous = ui.add_enabled(*page_index > 0, Button::new("Previous").wrap());
        let next = ui.add_enabled(*page_index < last_page, Button::new("Next").wrap());
        if previous.clicked() {
            *page_index = page_index.saturating_sub(1);
        }
        if next.clicked() {
            *page_index = page_index.saturating_add(1).min(last_page);
        }
        let range = page_range(item_count, *page_index, page_size);
        let summary = if range.is_empty() {
            String::from("0 results")
        } else {
            let start = range.start.saturating_add(1);
            let end = range.end;
            format!("{start}–{end} of {item_count}")
        };
        ui.label(RichText::new(summary).weak());
        PageControlsResponse {
            range,
            previous,
            next,
        }
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, Vec2};

    fn frame(
        context: &Context,
        item_count: usize,
        page_index: &mut usize,
        events: Vec<Event>,
    ) -> PageControlsResponse {
        let mut response = None;
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(148.0, 200.0))),
                events,
                ..RawInput::default()
            },
            |ui| {
                response = Some(page_controls(
                    ui,
                    item_count,
                    NonZeroUsize::new(2).expect("size"),
                    page_index,
                ));
            },
        );
        output.textures_delta.clear();
        response.expect("page controls rendered")
    }

    fn key_press(key: Key) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    #[test]
    fn clamps_indices_and_navigates_with_keyboard() {
        let context = Context::default();
        let mut index = usize::MAX;
        let response = frame(&context, 5, &mut index, Vec::new());
        assert_eq!(index, 2);
        assert_eq!(response.range, 4..5);
        assert!(response.previous.enabled());
        assert!(!response.next.enabled());
        assert!(response.previous.rect.right() <= 148.0);
        assert!(response.next.rect.right() <= 148.0);

        response.previous.request_focus();
        let response = frame(&context, 5, &mut index, vec![key_press(Key::Enter)]);
        assert!(response.previous.clicked());
        assert_eq!(index, 1);
        assert_eq!(response.range, 2..4);
        let response = frame(&context, 5, &mut index, Vec::new());
        assert!(response.next.enabled());
        response.next.request_focus();
        let response = frame(&context, 5, &mut index, vec![key_press(Key::Space)]);
        assert!(response.next.clicked());
        assert_eq!(index, 2);
        assert_eq!(response.range, 4..5);

        let response = frame(&context, 1, &mut index, Vec::new());
        assert_eq!(index, 0);
        assert_eq!(response.range, 0..1);
        assert!(!response.previous.enabled());
        assert!(!response.next.enabled());
        let response = frame(&context, 0, &mut index, Vec::new());
        assert_eq!(index, 0);
        assert!(response.range.is_empty());
        assert!(!response.previous.enabled());
        assert!(!response.next.enabled());
        index = usize::MAX;
        let response = frame(&context, usize::MAX, &mut index, Vec::new());
        assert_eq!(index, usize::MAX / 2);
        assert_eq!(response.range, usize::MAX.saturating_sub(1)..usize::MAX);
    }
}
