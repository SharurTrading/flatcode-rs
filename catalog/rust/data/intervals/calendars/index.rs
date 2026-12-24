modules! {
    "data.capacity_calendar@0.1.0" => "capacity_calendar.rs" {
        overflow: Reject,
        architecture: true,
        binding: stringify!(use app_components::capacity_calendar::CapacityCalendar;),
        interface: "CapacityCalendar::new(window)? · include(capacity, demand, bookings)? -> Peak { units, at } · openings(duration, step, limit)? -> GridAvailability { gaps, slots }",
        name: "Shared capacity calendar",
        purpose: "Find booking times across resources with different quantities and capacities.",
        assumption: "Bookings: (Range<u64>, u64). Zero demand only measures usage. Duration and step: NonZeroU64, grid from zero. app_components::capacity_calendar::CapacityError: InvalidWindow, Reversed(index), Exceeded(tick) at first overload anywhere.",
        example: "calendar.include(units, required, reservations)?",
        requires: &["data.weighted_occupancy@0.1.0", "data.grid_availability@0.1.0"],
        aliases: &["booking availability", "shared equipment availability", "find booking times across resources", "resource availability"],
    }
    "data.grid_availability@0.1.0" => "grid_availability.rs" {
        binding: stringify!(use app_components::grid_availability::grid_availability;),
        interface: "grid_availability(busy: &[Range<u64>], bounds: Range<u64>, duration: NonZeroU64, step: NonZeroU64, limit: usize) -> Result<GridAvailability, InvalidRange>. Fields: gaps, slots both Vec<Range<u64>>.",
        name: "Free intervals and grid slots",
        purpose: "Return all maximal free gaps and the first grid-aligned slots across them, including overlapping alternatives.",
        assumption: "Half-open. Zero-based grid. Skip overflowing candidates. The limit bounds slot generation only. Reject reversed ranges even at limit zero.",
        example: "grid_availability(&blocked, shift, length, step, limit)?",
        requires: &["data.availability@0.1.0", "data.grid_slots@0.1.0"],
        aliases: &["free gaps and grid slots", "aligned openings and availability", "booking gaps and suggestions"],
    }
    "data.calendar_intervals@0.1.0" => "calendar_intervals.rs" {
        binding: stringify!(use app_components::calendar_intervals::calendar_intervals;),
        interface: "calendar_intervals(calendars: &[&[Range<u64>]]) -> Result<Vec<Range<u64>>, ReversedInterval>",
        name: "Validate and flatten busy calendars",
        purpose: "Find the first reversed busy interval by calendar and interval index before clipping.",
        assumption: "Indices are zero based. Preserve order, empty and repeated ranges.",
        example: "calendar_intervals(&[&rooms, &people])?",
        requires: &[],
        aliases: &["validate every interval", "calendar index", "first invalid range", "flatten calendars"],
    }
    "data.shared_slots@0.1.0" => "shared_slots.rs" {
        binding: stringify!(use app_components::shared_slots::shared_slots;),
        interface: "shared_slots(calendars: &[&[Range<u64>]], window: Range<u64>, duration: NonZeroU64) -> Result<Vec<Range<u64>>, CalendarError> (CalendarError::ReversedWindow or ReversedBusy(ReversedInterval { calendar_index, interval_index }))",
        name: "Shared calendar gaps by minimum duration",
        purpose: "Find maximal free intervals across busy calendars and report indexed input errors.",
        assumption: "Half-open bounds. Validate window first, then every range. Return entire gaps in start order.",
        example: "shared_slots(&[&team, &room], window, duration)",
        requires: &["data.calendar_intervals@0.1.0", "data.available_slots@0.1.0"],
        aliases: &["common availability minimum duration", "multiple calendar availability", "reversed busy interval index", "shared booking", "free time"],
    }
    "data.grid_slots@0.1.0" => "grid_slots.rs" {
        binding: stringify!(use app_components::grid_slots::grid_slots;),
        interface: "grid_slots(gap: Range<u64>, duration: NonZeroU64, step: NonZeroU64) -> Result<impl Iterator<Item = Range<u64>>, InvalidRange>",
        name: "Grid aligned booking slots",
        purpose: "Schedule fixed length slots on a regular grid inside a free interval.",
        assumption: "Grid starts at zero. Adjacent candidates may overlap. Produce lazily, stopping before overflow.",
        example: "grid_slots(gap, duration, step)?.take(3)",
        requires: &["data.merge_ranges@0.1.0"],
        aliases: &["align to grid", "slot starts", "fixed length appointments"],
    }
    "data.earliest_booking@0.1.0" => "earliest_booking.rs" {
        binding: stringify!(use app_components::earliest_booking::earliest_booking;),
        interface: "earliest_booking(calendars: &[&[Range<u64>]], bounds: Range<u64>, duration: NonZeroU64) -> Result<Option<Range<u64>>, CalendarError>",
        name: "Earliest shared booking",
        purpose: "Find the first exact duration interval that all calendars can accept.",
        assumption: "Use half-open intervals. Validate every busy range before returning a start including calendars after an apparent fit.",
        example: "earliest_booking(&calendars, bounds, duration)",
        requires: &["data.shared_slots@0.1.0"],
        aliases: &["first available appointment", "earliest slot", "meeting start"],
    }
    "data.appointment_options@0.1.0" => "appointment_options.rs" {
        binding: stringify!(use app_components::appointment_options::appointment_options;),
        interface: "appointment_options(calendars: &[&[Range<u64>]], bounds: Range<u64>, duration: NonZeroU64, step: NonZeroU64, limit: usize) -> Result<Vec<Range<u64>>, CalendarError>",
        name: "Limited grid booking options",
        purpose: "Find up to a requested number of grid aligned openings shared by every calendar.",
        assumption: "Duration and step are independent positive ticks. Validate all ranges even for zero results. Grid origin is zero.",
        example: "appointment_options(&calendars, bounds, duration, step, count)",
        requires: &["data.shared_slots@0.1.0", "data.grid_slots@0.1.0"],
        aliases: &["meeting suggestions", "appointment times", "aligned shared openings", "appointment slots across calendars"],
    }
}
