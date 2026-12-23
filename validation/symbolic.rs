//! These properties also run with symbolic inputs under Kani.
use crate::{
    chebyshev_distance::chebyshev_distance, job_slack::job_slack,
    manhattan_distance::manhattan_distance, split_epoch_seconds::split_epoch_seconds,
    time_window::within_window,
};

#[test]
#[cfg_attr(kani, kani::proof)]
fn deadline_allows_exactly_the_remaining_wait() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(u64, u64, u64)>()
        .for_each(|&(now, deadline, duration)| {
            let finish = u128::from(now).saturating_add(u128::from(duration));
            let expected = u128::from(deadline)
                .checked_sub(finish)
                .and_then(|wait| u64::try_from(wait).ok());
            assert_eq!(job_slack(now, deadline, duration), expected);
        });
}

#[test]
#[cfg_attr(kani, kani::proof)]
fn inclusive_window_matches_elapsed_time() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(u64, u64, u64)>()
        .for_each(|&(start, now, duration)| {
            assert!(within_window(start, start, duration));
            assert!(within_window(
                start,
                start.saturating_add(duration),
                duration
            ));
            assert_eq!(
                within_window(start, now, duration),
                now.checked_sub(start)
                    .is_some_and(|elapsed| elapsed <= duration)
            );
        });
}

#[test]
#[cfg_attr(kani, kani::proof)]
fn diagonal_and_axis_distances_match_widened_coordinates() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<((i32, i32), (i32, i32))>()
        .for_each(|&(a, b)| {
            let dx = i64::from(a.0).abs_diff(i64::from(b.0));
            let dy = i64::from(a.1).abs_diff(i64::from(b.1));
            assert_eq!(manhattan_distance(a, b), dx.saturating_add(dy));
            assert_eq!(u64::from(chebyshev_distance(a, b)), dx.max(dy));
        });
}

#[test]
#[cfg_attr(kani, kani::proof)]
fn seconds_close_to_epoch_land_on_the_correct_day() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<i16>()
        .for_each(|&offset| {
            let seconds = i64::from(offset);
            let day = if seconds < 0 { -1 } else { 0 };
            let within_day = if seconds < 0 {
                seconds.saturating_add(86_400)
            } else {
                seconds
            };
            assert_eq!(split_epoch_seconds(seconds), (day, within_day));
        });
}

#[test]
#[cfg_attr(kani, kani::proof)]
fn a_fitting_panel_split_preserves_width_and_minima() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(u32, u32, u32, u32, u32)>()
        .for_each(|&(width, divider, wanted, left, right)| {
            let minimum = u64::from(divider)
                .saturating_add(u64::from(left))
                .saturating_add(u64::from(right));
            let split =
                crate::split_panel_widths::split_panel_widths(width, divider, wanted, left, right);
            assert_eq!(split.is_some(), minimum <= u64::from(width));
            if let Some((a, b)) = split {
                assert!(a >= left && b >= right);
                assert_eq!(
                    a.checked_add(b)
                        .and_then(|total| total.checked_add(divider)),
                    Some(width)
                );
                assert!(a == wanted || (a > wanted && a == left) || (a < wanted && b == right));
            }
        });
}

#[test]
#[cfg_attr(kani, kani::proof)]
fn centered_content_puts_the_spare_pixel_on_the_right() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(u64, u64)>()
        .for_each(|&(width, content)| {
            let span = crate::center_content_span::center_content_span(width, content);
            assert_eq!(span.is_some(), content <= width);
            if let Some(span) = span {
                assert_eq!(span.end.checked_sub(span.start), Some(content));
                let right = width.checked_sub(span.end).expect("inside container");
                assert!(span.start <= right && span.start.abs_diff(right) <= 1);
            }
        });
}

#[test]
#[cfg_attr(kani, kani::proof)]
fn signed_month_shifts_preserve_month_in_a_full_year() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(i32, u8)>()
        .for_each(|&(year, month)| {
            let next = crate::month_offset::month_offset(year, month, 12);
            let expected = year
                .checked_add(1)
                .filter(|_| (1..=12).contains(&month))
                .map(|year| (year, month));
            assert_eq!(next, expected);
        });
}

#[test]
#[cfg_attr(kani, kani::proof)]
fn partial_audio_frames_are_rejected_for_stereo_i24() {
    use std::num::NonZeroUsize;
    bolero::check!()
        .with_iterations(4096)
        .with_type::<u16>()
        .for_each(|&bytes| {
            let count = crate::pcm_frame_count::pcm_frame_count(
                usize::from(bytes),
                NonZeroUsize::new(2).expect("stereo"),
                NonZeroUsize::new(3).expect("24-bit"),
            );
            assert_eq!(count.is_some(), bytes.is_multiple_of(6));
            if let Some(n) = count {
                assert_eq!(n.checked_mul(6), Some(usize::from(bytes)));
            }
        });
}

#[test]
#[cfg_attr(kani, kani::proof)]
fn an_opaque_pixel_preserves_all_channels() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<[u8; 3]>()
        .for_each(|&[r, g, b]| {
            let pixel = [r, g, b, 255];
            assert_eq!(crate::premultiply_rgba::premultiply_rgba(pixel), pixel);
            assert_eq!(
                crate::unpremultiply_rgba::unpremultiply_rgba(pixel),
                Some(pixel)
            );
        });
}

#[test]
#[cfg_attr(kani, kani::proof)]
fn small_file_parts_clip_at_the_end_of_the_file() {
    use std::num::NonZeroU64;
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(u8, u8, u8)>()
        .for_each(|&(length, size, part)| {
            let size = NonZeroU64::new(size.into()).unwrap_or(NonZeroU64::MIN);
            let start = u64::from(part).saturating_mul(size.get());
            let end = start.saturating_add(size.get()).min(length.into());
            assert_eq!(
                crate::file_part_span::file_part_span(length.into(), size, part.into()),
                (start < end).then_some(start..end)
            );
        });
}

#[test]
#[cfg_attr(kani, kani::proof)]
fn fixed_stride_grid_rejects_invalid_rows_and_columns() {
    use std::num::NonZeroUsize;
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(usize, usize)>()
        .for_each(|&(row, column)| {
            let width = NonZeroUsize::new(64).expect("positive");
            let result = crate::grid_index::grid_index(row, column, width, 48);
            assert_eq!(result.is_some(), row < 48 && column < 64);
            if let Some(index) = result {
                assert_eq!((index >> 6, index & 63), (row, column));
            }
        });
}

#[test]
#[cfg_attr(kani, kani::proof)]
fn half_units_round_to_the_adjacent_even_invoice_amount() {
    use std::num::NonZeroU64;
    bolero::check!()
        .with_iterations(4096)
        .with_type::<u64>()
        .for_each(|&n| {
            let odd = n | 1;
            let rounded = crate::round_ratio_half_even::round_ratio_half_even(
                odd,
                NonZeroU64::new(2).expect("half units"),
            );
            assert!(rounded.is_multiple_of(2));
            assert_eq!(
                u128::from(rounded)
                    .saturating_mul(2)
                    .abs_diff(u128::from(odd)),
                1
            );
        });
}

#[test]
#[cfg_attr(kani, kani::proof)]
fn only_the_current_submission_can_finish_or_cancel_a_search() {
    use crate::{
        revision_mailbox::Revision,
        revision_status::{CurrentStatus, RevisionStatus},
    };
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(u64, u64, u8)>()
        .for_each(|&(submitted, observed, value)| {
            let response = RevisionStatus::Finished(Revision {
                number: observed,
                value,
            });
            let cancellation = RevisionStatus::<u8>::Cancelled(observed);
            assert_eq!(response.current(None), CurrentStatus::Idle);
            assert_eq!(
                response.current(Some(observed)),
                CurrentStatus::Finished(&value)
            );
            assert_eq!(
                cancellation.current(Some(observed)),
                CurrentStatus::Cancelled
            );
            if observed != submitted {
                assert_eq!(response.current(Some(submitted)), CurrentStatus::Pending);
                assert_eq!(
                    cancellation.current(Some(submitted)),
                    CurrentStatus::Pending
                );
            }
        });
}
