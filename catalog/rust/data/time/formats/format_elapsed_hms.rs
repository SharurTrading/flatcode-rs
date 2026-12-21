//! Format elapsed seconds with unbounded hours and two-digit minute and second components.

/// Format elapsed seconds with unbounded hours and two-digit minute and second components.
///
/// Does not reset hours at midnight.
#[must_use]
pub fn format_elapsed_hms(seconds: u64) -> String {
    let hours = seconds / 3600;
    let minutes = seconds % 3600 / 60;
    let seconds = seconds % 60;
    format!("{hours}:{minutes:02}:{seconds:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_hours_beyond_one_day() {
        assert_eq!(format_elapsed_hms(176_523), "49:02:03");
    }

    #[test]
    fn formats_zero_and_subminute_values() {
        assert_eq!(
            [format_elapsed_hms(0), format_elapsed_hms(9)],
            ["0:00:00".to_owned(), "0:00:09".to_owned()]
        );
    }
}
