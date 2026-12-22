//! Pure validated calendar date range state with presets and non-clobbering errors.

/// A validated Gregorian calendar date.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CalendarDate {
    year: i32,
    month: u8,
    day: u8,
}

impl CalendarDate {
    /// Constructs a validated calendar date, returning `None` for out-of-range dates.
    #[must_use]
    pub fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        let max_day = days_in_month(year, month)?;
        if day == 0 || day > max_day {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// Year component.
    #[must_use]
    pub const fn year(self) -> i32 {
        self.year
    }

    /// Month component (`1..=12`).
    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    /// Day component (`1..=31`).
    #[must_use]
    pub const fn day(self) -> u8 {
        self.day
    }

    /// Subtracts `days` calendar days, crossing month, year and leap boundaries safely.
    #[must_use]
    pub fn sub_days(self, mut days: u32) -> Option<Self> {
        let mut year = self.year;
        let mut month = self.month;
        let mut day = self.day;
        while days > 0 {
            let day_u32 = u32::from(day);
            if days < day_u32 {
                let next_day = day_u32.checked_sub(days)?;
                return Self::new(year, month, u8::try_from(next_day).ok()?);
            }
            days = days.checked_sub(day_u32)?;
            if month == 1 {
                year = year.checked_sub(1)?;
                month = 12;
            } else {
                month = month.checked_sub(1)?;
            }
            day = days_in_month(year, month)?;
        }
        Self::new(year, month, day)
    }
}

/// Whether the end date is included in the range.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RangeBoundsMode {
    /// Both `start` and `end` are included (`[start, end]`).
    #[default]
    Inclusive,
    /// `start` is included and `end` is excluded (`[start, end)`).
    Exclusive,
}

/// Named relative presets resolved against an anchor date.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateRangePreset {
    /// Single day equal to the anchor date (inclusive only).
    Today,
    /// Seven-day window ending on the anchor date.
    Last7Days,
    /// Thirty-day window ending on the anchor date.
    Last30Days,
    /// From the first of the anchor's month through the anchor date.
    MonthToDate,
    /// From January 1 of the anchor's year through the anchor date.
    YearToDate,
}

/// Typed validation error returned without mutating the prior valid state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateRangeError {
    /// End date precedes start date.
    Inverted {
        /// Attempted start date.
        start: CalendarDate,
        /// Attempted end date.
        end: CalendarDate,
    },
    /// Equal start and end dates are empty in exclusive mode.
    EmptyExclusive {
        /// Shared boundary date.
        date: CalendarDate,
    },
    /// Preset calculation underflowed the calendar range.
    PresetOutOfBounds,
}

/// Validated `(start, end)` date interval.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateRange {
    start: CalendarDate,
    end: CalendarDate,
}

impl DateRange {
    /// Range start date.
    #[must_use]
    pub const fn start(self) -> CalendarDate {
        self.start
    }

    /// Range end date.
    #[must_use]
    pub const fn end(self) -> CalendarDate {
        self.end
    }
}

/// Validated date range holder that preserves the last valid range on error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateRangeState {
    current: DateRange,
    mode: RangeBoundsMode,
    last_error: Option<DateRangeError>,
}

impl DateRangeState {
    /// Validates and constructs initial range state.
    ///
    /// # Errors
    /// Returns [`DateRangeError`] if the interval is inverted or empty under `mode`.
    pub fn new(
        start: CalendarDate,
        end: CalendarDate,
        mode: RangeBoundsMode,
    ) -> Result<Self, DateRangeError> {
        validate_range(start, end, mode)?;
        Ok(Self {
            current: DateRange { start, end },
            mode,
            last_error: None,
        })
    }

    /// Active valid date range.
    #[must_use]
    pub const fn range(self) -> DateRange {
        self.current
    }

    /// Current boundary semantics.
    #[must_use]
    pub const fn mode(self) -> RangeBoundsMode {
        self.mode
    }

    /// Most recent rejected validation error, if any.
    #[must_use]
    pub const fn last_error(self) -> Option<DateRangeError> {
        self.last_error
    }

    /// Clears the sticky last error without altering the valid range.
    pub const fn clear_error(&mut self) {
        self.last_error = None;
    }

    /// Validates and applies a new `(start, end)` interval without clobbering
    /// the prior valid range on failure.
    ///
    /// # Errors
    /// Returns [`DateRangeError`] when inverted or empty under the active mode.
    pub fn try_set(
        &mut self,
        start: CalendarDate,
        end: CalendarDate,
    ) -> Result<DateRange, DateRangeError> {
        if let Err(err) = validate_range(start, end, self.mode) {
            self.last_error = Some(err);
            return Err(err);
        }
        self.current = DateRange { start, end };
        self.last_error = None;
        Ok(self.current)
    }

    /// Changes inclusive/exclusive bounds if the existing range remains valid.
    ///
    /// # Errors
    /// Returns [`DateRangeError::EmptyExclusive`] if `start == end` when switching to exclusive.
    pub fn set_mode(&mut self, mode: RangeBoundsMode) -> Result<(), DateRangeError> {
        if let Err(err) = validate_range(self.current.start, self.current.end, mode) {
            self.last_error = Some(err);
            return Err(err);
        }
        self.mode = mode;
        self.last_error = None;
        Ok(())
    }

    /// Resolves and applies `preset` relative to `anchor`, keeping prior valid state on error.
    ///
    /// # Errors
    /// Returns [`DateRangeError`] if the computed preset is invalid under `self.mode`.
    pub fn apply_preset(
        &mut self,
        anchor: CalendarDate,
        preset: DateRangePreset,
    ) -> Result<DateRange, DateRangeError> {
        let start = match preset {
            DateRangePreset::Today => anchor,
            DateRangePreset::Last7Days => anchor
                .sub_days(6)
                .ok_or(DateRangeError::PresetOutOfBounds)?,
            DateRangePreset::Last30Days => anchor
                .sub_days(29)
                .ok_or(DateRangeError::PresetOutOfBounds)?,
            DateRangePreset::MonthToDate => CalendarDate::new(anchor.year(), anchor.month(), 1)
                .ok_or(DateRangeError::PresetOutOfBounds)?,
            DateRangePreset::YearToDate => {
                CalendarDate::new(anchor.year(), 1, 1).ok_or(DateRangeError::PresetOutOfBounds)?
            }
        };
        self.try_set(start, anchor)
    }

    /// Tests whether `date` lies inside the active range under `self.mode`.
    #[must_use]
    pub fn contains(self, date: CalendarDate) -> bool {
        match self.mode {
            RangeBoundsMode::Inclusive => date >= self.current.start && date <= self.current.end,
            RangeBoundsMode::Exclusive => date >= self.current.start && date < self.current.end,
        }
    }
}

fn validate_range(
    start: CalendarDate,
    end: CalendarDate,
    mode: RangeBoundsMode,
) -> Result<(), DateRangeError> {
    if end < start {
        return Err(DateRangeError::Inverted { start, end });
    }
    if mode == RangeBoundsMode::Exclusive && start == end {
        return Err(DateRangeError::EmptyExclusive { date: start });
    }
    Ok(())
}

fn is_leap_year(year: i32) -> bool {
    let div_by = |d| year.checked_rem(d) == Some(0);
    (div_by(4) && !div_by(100)) || div_by(400)
}

fn days_in_month(year: i32, month: u8) -> Option<u8> {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 => Some(if is_leap_year(year) { 29 } else { 28 }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u8, d: u8) -> CalendarDate {
        CalendarDate::new(y, m, d).unwrap_or(CalendarDate {
            year: 1970,
            month: 1,
            day: 1,
        })
    }

    #[test]
    fn validates_gregorian_dates_including_leap_years() {
        assert!(CalendarDate::new(2024, 2, 29).is_some());
        assert!(CalendarDate::new(2023, 2, 29).is_none());
        assert!(CalendarDate::new(2000, 2, 29).is_some());
        assert!(CalendarDate::new(1900, 2, 29).is_none());
        assert!(CalendarDate::new(2024, 13, 1).is_none());
        assert!(CalendarDate::new(2024, 4, 0).is_none());
    }

    #[test]
    fn rejects_inverted_range_without_clobbering_prior_valid_state() {
        let initial_start = date(2026, 3, 1);
        let initial_end = date(2026, 3, 10);
        let Ok(mut state) =
            DateRangeState::new(initial_start, initial_end, RangeBoundsMode::Inclusive)
        else {
            return;
        };

        let bad_start = date(2026, 3, 20);
        let bad_end = date(2026, 3, 5);
        assert_eq!(
            state.try_set(bad_start, bad_end),
            Err(DateRangeError::Inverted {
                start: bad_start,
                end: bad_end
            })
        );
        assert_eq!(state.range().start(), initial_start);
        assert_eq!(state.range().end(), initial_end);
        assert!(state.last_error().is_some());
        state.clear_error();
        assert!(state.last_error().is_none());
    }

    #[test]
    fn enforces_inclusive_and_exclusive_boundary_semantics() {
        let d = date(2026, 5, 1);
        assert_eq!(
            DateRangeState::new(d, d, RangeBoundsMode::Exclusive),
            Err(DateRangeError::EmptyExclusive { date: d })
        );
        let Ok(mut state) = DateRangeState::new(d, d, RangeBoundsMode::Inclusive) else {
            return;
        };
        assert!(state.contains(d));
        assert_eq!(
            state.set_mode(RangeBoundsMode::Exclusive),
            Err(DateRangeError::EmptyExclusive { date: d })
        );
        assert_eq!(state.mode(), RangeBoundsMode::Inclusive);

        let end = date(2026, 5, 5);
        assert!(state.try_set(d, end).is_ok());
        assert!(state.set_mode(RangeBoundsMode::Exclusive).is_ok());
        assert!(state.contains(d));
        assert!(!state.contains(end));
    }

    #[test]
    fn presets_cross_leap_and_year_boundaries_accurately() {
        let anchor = date(2024, 3, 3);
        let Ok(mut state) = DateRangeState::new(anchor, anchor, RangeBoundsMode::Inclusive) else {
            return;
        };
        assert_eq!(
            state
                .apply_preset(anchor, DateRangePreset::Last7Days)
                .map(DateRange::start),
            Ok(date(2024, 2, 26))
        );
        assert_eq!(
            state
                .apply_preset(date(2024, 1, 10), DateRangePreset::Last30Days)
                .map(DateRange::start),
            Ok(date(2023, 12, 12))
        );
        assert_eq!(
            state
                .apply_preset(anchor, DateRangePreset::MonthToDate)
                .map(DateRange::start),
            Ok(date(2024, 3, 1))
        );
        assert_eq!(
            state
                .apply_preset(anchor, DateRangePreset::YearToDate)
                .map(DateRange::start),
            Ok(date(2024, 1, 1))
        );
    }
}
