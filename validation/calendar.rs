//! Calendar conversions checked against independent representations.
// Widened arithmetic covers signed timestamps. Calendar loops span at most one month.
#![allow(clippy::arithmetic_side_effects)]

use crate::{
    calendar_month_span::calendar_month_span, epoch_days_gregorian_date::epoch_days_gregorian_date,
    gregorian_date_epoch_days::gregorian_date_epoch_days,
    gregorian_date_from_week::gregorian_date_from_week,
    gregorian_days_in_month::gregorian_days_in_month, gregorian_ordinal_day::gregorian_ordinal_day,
    gregorian_week_date::gregorian_week_date, month_offset::month_offset,
    ordinal_to_month_day::ordinal_to_month_day, split_epoch_seconds::split_epoch_seconds,
    utc_offset_epoch_seconds::utc_offset_epoch_seconds,
    weekday_from_epoch_days::weekday_from_epoch_days, weekday_nth_in_month::weekday_nth_in_month,
    weekday_occurrences_in_span::weekday_occurrences_in_span,
};

#[test]
fn signed_seconds_reconstruct_the_original_instant() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<i64>()
        .for_each(|&seconds| {
            let (day, second) = split_epoch_seconds(seconds);
            assert!((0..86400).contains(&second));
            assert_eq!(
                i128::from(day) * 86400 + i128::from(second),
                i128::from(seconds)
            );
        });
}

#[test]
fn civil_ordinal_and_week_dates_identify_the_same_day() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<i32>()
        .for_each(|&days| {
            let days = i64::from(days);
            let (year, month, day) =
                epoch_days_gregorian_date(days).expect("i32 days fit the civil year range");
            assert_eq!(gregorian_date_epoch_days(year, month, day), Some(days));
            let (week_year, week, weekday) =
                gregorian_week_date(year, month, day).expect("valid civil date");
            assert_eq!(
                gregorian_date_from_week(week_year, week, weekday),
                Some((year, month, day))
            );
            assert_eq!(i64::from(weekday), weekday_from_epoch_days(days));
            let ordinal = gregorian_ordinal_day(year, month, day).expect("valid day");
            assert_eq!(ordinal_to_month_day(year, ordinal), Some((month, day)));
            let january = gregorian_date_epoch_days(year, 1, 1).expect("valid year");
            assert_eq!(i64::from(ordinal), days - january + 1);
        });
}

#[test]
fn calendar_months_join_without_gaps_and_count_each_weekday() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(i16, u8, u8)>()
        .for_each(|&(year, month, wanted)| {
            let year = i32::from(year);
            let month = month % 12 + 1;
            let wanted = wanted % 7 + 1;
            let span = calendar_month_span(year, month).expect("valid month");
            let length = gregorian_days_in_month(year, month).expect("valid month");
            let (next_year, next) = month_offset(year, month, 1).expect("year has headroom");
            assert_eq!(
                Some(span.end),
                gregorian_date_epoch_days(next_year, next, 1)
            );
            assert_eq!(span.end - span.start, i64::from(length));
            let first = u8::try_from(weekday_from_epoch_days(span.start)).expect("ISO weekday");
            let mut occurrences = 0_u8;
            for (day, date) in (1..=length).zip(span) {
                if weekday_from_epoch_days(date) == i64::from(wanted) {
                    occurrences += 1;
                    assert_eq!(
                        weekday_nth_in_month(first, length, wanted, occurrences),
                        Some(day)
                    );
                }
            }
            assert_eq!(
                weekday_nth_in_month(first, length, wanted, occurrences + 1),
                None
            );
            assert_eq!(
                weekday_occurrences_in_span(first, u64::from(length), wanted),
                Some(u64::from(occurrences))
            );
        });
}

#[test]
fn legal_time_offsets_fail_only_outside_signed_seconds() {
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(i64, i16)>()
        .for_each(|&(seconds, minutes)| {
            let offset = i32::from(minutes) % 1441;
            let expected = if offset.abs() >= 1440 {
                None
            } else {
                i64::try_from(i128::from(seconds) + 60 * i128::from(offset)).ok()
            };
            assert_eq!(utc_offset_epoch_seconds(seconds, offset), expected);
        });
}

#[test]
fn next_tick_keeps_phase_and_returns_none_only_on_overflow() {
    use std::num::NonZeroU64;
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(u64, u64, u64)>()
        .for_each(|&(origin, now, interval)| {
            let period = NonZeroU64::new(interval).unwrap_or(NonZeroU64::MIN);
            let width = u128::from(period.get());
            let steps = if now < origin {
                0
            } else {
                1 + u128::from(now - origin) / width
            };
            let expected = u64::try_from(u128::from(origin) + steps * width).ok();
            assert_eq!(
                crate::next_periodic_tick::next_periodic_tick(origin, now, period),
                expected
            );
        });
}

#[test]
fn increasing_entropy_cannot_reduce_a_retry_delay() {
    use crate::jittered_delay::jittered_delay;
    bolero::check!()
        .with_iterations(4096)
        .with_type::<(u64, u64, u64, u64)>()
        .for_each(|&(a, b, x, y)| {
            let (low, high) = (a.min(b), a.max(b));
            assert_eq!(jittered_delay(low, high, 0), Some(low));
            assert_eq!(jittered_delay(low, high, u64::MAX), Some(high));
            let first = jittered_delay(low, high, x.min(y)).expect("ordered bounds");
            let last = jittered_delay(low, high, x.max(y)).expect("ordered bounds");
            assert!(low <= first && first <= last && last <= high);
        });
}
