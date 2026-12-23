modules! {
    "data.gregorian_days_in_month@0.1.0" => "gregorian_days_in_month.rs" {
        proof: ("gregorian_days_in_month.verus", "exact Gregorian month length including leap centuries and invalid months"),
        binding: stringify!(use app_components::gregorian_days_in_month::gregorian_days_in_month;),
        interface: "gregorian_days_in_month(year: i32, month: u8) -> Option<u8>",
        name: "Gregorian days in month",
        purpose: "Determine the length of a proleptic Gregorian calendar month.",
        assumption: "January is month one; Gregorian leap-year rules apply to all signed years.",
        example: "gregorian_days_in_month(year, month)",
        requires: &[],
        aliases: &["gregorian days in month"],
    }
    "data.gregorian_ordinal_day@0.1.0" => "gregorian_ordinal_day.rs" {
        binding: stringify!(use app_components::gregorian_ordinal_day::gregorian_ordinal_day;),
        interface: "gregorian_ordinal_day(year: i32, month: u8, day: u8) -> Option<u16>",
        name: "Gregorian ordinal day",
        purpose: "Convert a validated Gregorian date to its one-based day-of-year.",
        assumption: "Uses proleptic Gregorian rules; year zero is valid.",
        example: "gregorian_ordinal_day(year, month, day)",
        requires: &[],
        aliases: &["gregorian ordinal day"],
    }
    "data.ordinal_to_month_day@0.1.0" => "ordinal_to_month_day.rs" {
        binding: stringify!(use app_components::ordinal_to_month_day::ordinal_to_month_day;),
        interface: "ordinal_to_month_day(year: i32, ordinal: u16) -> Option<(u8, u8)>",
        name: "Ordinal to month day",
        purpose: "Convert one-based Gregorian day-of-year to a month and day.",
        assumption: "Rejects zero and ordinal dates beyond the length of the given year.",
        example: "ordinal_to_month_day(year, ordinal)",
        requires: &[],
        aliases: &["ordinal to month day"],
    }
    "data.weekday_from_epoch_days@0.1.0" => "weekday_from_epoch_days.rs" {
        binding: stringify!(use app_components::weekday_from_epoch_days::weekday_from_epoch_days;),
        interface: "weekday_from_epoch_days(days: i64) -> i64",
        name: "Weekday from epoch days",
        purpose: "Compute ISO-style weekday number from signed UTC epoch days.",
        assumption: "Day zero is Thursday 1970-01-01; Monday is one, Sunday seven; no timezone conversion.",
        example: "weekday_from_epoch_days(days)",
        requires: &[],
        aliases: &["weekday from epoch days"],
    }
    "data.weekday_occurrences_in_span@0.1.0" => "weekday_occurrences_in_span.rs" {
        binding: stringify!(use app_components::weekday_occurrences_in_span::weekday_occurrences_in_span;),
        interface: "weekday_occurrences_in_span(first_weekday: u8, days: u64, chosen_weekday: u8) -> Option<u64>",
        name: "Weekday occurrences in span",
        purpose: "Count a particular weekday in a contiguous calendar day span.",
        assumption: "Weekday numbers are one through seven; the first day is included in the span.",
        example: "weekday_occurrences_in_span(first_weekday, days, chosen_weekday)",
        requires: &[],
        aliases: &["weekday occurrences in span"],
    }
    "data.month_offset@0.1.0" => "month_offset.rs" {
        binding: stringify!(use app_components::month_offset::month_offset;),
        interface: "month_offset(year: i32, month: u8, delta: i64) -> Option<(i32, u8)>",
        name: "Month offset",
        purpose: "Shift a calendar month by a signed number of months across year boundaries.",
        assumption: "Month numbers are one through twelve; returns None when the destination year exceeds i32.",
        example: "month_offset(year, month, delta)",
        requires: &[],
        aliases: &["month offset"],
    }
    "data.weekday_nth_in_month@0.1.0" => "weekday_nth_in_month.rs" {
        binding: stringify!(use app_components::weekday_nth_in_month::weekday_nth_in_month;),
        interface: "weekday_nth_in_month(first_weekday: u8, month_days: u8, wanted_weekday: u8, occurrence: u8) -> Option<u8>",
        name: "Weekday nth in month",
        purpose: "Find the day-of-month for the nth occurrence of a weekday.",
        assumption: "Caller supplies the first weekday and a month length from 28 through 31; days and occurrences are one-based, and weekdays range from 1 through 7.",
        example: "weekday_nth_in_month(first_weekday, month_days, wanted_weekday, occurrence)",
        requires: &[],
        aliases: &["weekday nth in month"],
    }
    "data.split_epoch_seconds@0.1.0" => "split_epoch_seconds.rs" {
        binding: stringify!(use app_components::split_epoch_seconds::split_epoch_seconds;),
        interface: "split_epoch_seconds(seconds: i64) -> (i64, i64)",
        name: "Split epoch seconds",
        purpose: "Split signed UTC epoch seconds into a whole epoch day and nonnegative second-of-day.",
        assumption: "Days are exactly 86400 seconds; leap seconds and timezones are outside this representation.",
        example: "split_epoch_seconds(seconds)",
        requires: &[],
        aliases: &["split epoch seconds"],
    }
    "data.utc_offset_epoch_seconds@0.1.0" => "utc_offset_epoch_seconds.rs" {
        proof: ("utc_offset_epoch_seconds.verus", "exact minute shift or rejection of invalid offsets and overflow"),
        binding: stringify!(use app_components::utc_offset_epoch_seconds::utc_offset_epoch_seconds;),
        interface: "utc_offset_epoch_seconds(seconds: i64, offset_minutes: i32) -> Option<i64>",
        name: "Utc offset epoch seconds",
        purpose: "Shift a signed epoch-second value by a fixed offset in minutes.",
        assumption: "Offset must lie between negative and positive 23:59; returns None on overflow.",
        example: "utc_offset_epoch_seconds(seconds, offset_minutes)",
        requires: &[],
        aliases: &["utc offset epoch seconds"],
    }
    "data.gregorian_date_epoch_days@0.1.0" => "gregorian_date_epoch_days.rs" {
        binding: stringify!(use app_components::gregorian_date_epoch_days::gregorian_date_epoch_days;),
        interface: "gregorian_date_epoch_days(year: i32, month: u8, day: u8) -> Option<i64>",
        name: "Gregorian date epoch days",
        purpose: "Convert a valid proleptic Gregorian calendar date into signed days relative to 1970-01-01.",
        assumption: "Uses Gregorian civil dates with astronomical year numbering and no timezone.",
        example: "gregorian_date_epoch_days(year, month, day)",
        requires: &["data.gregorian_days_in_month@0.1.0"],
        aliases: &["gregorian date epoch days"],
    }
    "data.epoch_days_gregorian_date@0.1.0" => "epoch_days_gregorian_date.rs" {
        binding: stringify!(use app_components::epoch_days_gregorian_date::epoch_days_gregorian_date;),
        interface: "epoch_days_gregorian_date(days: i64) -> Option<(i32, u8, u8)>",
        name: "Epoch days gregorian date",
        purpose: "Convert signed days relative to 1970-01-01 to a proleptic Gregorian civil date.",
        assumption: "Year uses astronomical numbering; returns None if the civil year cannot fit i32.",
        example: "epoch_days_gregorian_date(days)",
        requires: &[],
        aliases: &["epoch days gregorian date"],
    }
    "data.gregorian_week_date@0.1.0" => "gregorian_week_date.rs" {
        binding: stringify!(use app_components::gregorian_week_date::gregorian_week_date;),
        interface: "gregorian_week_date(year: i32, month: u8, day: u8) -> Option<(i32, u8, u8)>",
        name: "Gregorian week date",
        purpose: "Map a Gregorian civil date to its ISO-style week-based year, week number and weekday.",
        assumption: "Week one is the week containing January 4; Monday is weekday one; adjacent week-year must fit i32.",
        example: "gregorian_week_date(year, month, day)",
        requires: &["data.epoch_days_gregorian_date@0.1.0", "data.gregorian_date_epoch_days@0.1.0", "data.weekday_from_epoch_days@0.1.0"],
        aliases: &["gregorian week date"],
    }
    "data.gregorian_date_from_week@0.1.0" => "gregorian_date_from_week.rs" {
        binding: stringify!(use app_components::gregorian_date_from_week::gregorian_date_from_week;),
        interface: "gregorian_date_from_week(week_year: i32, week: u8, weekday: u8) -> Option<(i32, u8, u8)>",
        name: "Gregorian date from week",
        purpose: "Convert a validated ISO-style week date into a Gregorian civil date.",
        assumption: "Week numbers are one through 53, weekday Monday is one, and nonexistent week 53 is rejected; the civil result year must fit i32.",
        example: "gregorian_date_from_week(week_year, week, weekday)",
        requires: &["data.epoch_days_gregorian_date@0.1.0", "data.gregorian_date_epoch_days@0.1.0", "data.gregorian_week_date@0.1.0", "data.weekday_from_epoch_days@0.1.0"],
        aliases: &["gregorian date from week"],
    }
    "data.calendar_month_span@0.1.0" => "calendar_month_span.rs" {
        binding: stringify!(use app_components::calendar_month_span::calendar_month_span;),
        interface: "calendar_month_span(year: i32, month: u8) -> Option<std::ops::Range<i64>>",
        name: "Calendar month span",
        purpose: "Return the half-open epoch-day range occupied by one Gregorian month.",
        assumption: "Month indexes are one through twelve; uses proleptic Gregorian dates.",
        example: "calendar_month_span(year, month)",
        requires: &["data.gregorian_date_epoch_days@0.1.0", "data.gregorian_days_in_month@0.1.0"],
        aliases: &["calendar month span"],
    }
}
