//! Represent a validated time of day with exact seconds-since-midnight storage and canonical clock text.

use std::{fmt, str::FromStr};

/// Invalid clock time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClockTimeError {
    /// Required two-digit fields or separators are malformed.
    Format,
    /// A time component or seconds count is outside daily bounds.
    Range,
}

impl fmt::Display for ClockTimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Format => "invalid clock time format",
            Self::Range => "clock time outside daily range",
        })
    }
}
impl std::error::Error for ClockTimeError {}

/// Validated time of day, not a timestamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClockTime(u32);

impl TryFrom<u32> for ClockTime {
    type Error = ClockTimeError;
    fn try_from(seconds: u32) -> Result<Self, Self::Error> {
        if seconds < 86_400 {
            Ok(Self(seconds))
        } else {
            Err(ClockTimeError::Range)
        }
    }
}

impl ClockTime {
    /// Return seconds since midnight.
    #[must_use]
    pub const fn seconds(self) -> u32 {
        self.0
    }
}

fn pair(bytes: &[u8]) -> Option<u32> {
    if bytes.len() != 2 || !bytes.iter().all(u8::is_ascii_digit) {
        return None;
    }
    u32::from(bytes[0].checked_sub(b'0')?)
        .checked_mul(10)?
        .checked_add(u32::from(bytes[1].checked_sub(b'0')?))
}

impl FromStr for ClockTime {
    type Err = ClockTimeError;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let bytes = text.as_bytes();
        if bytes.len() != 8 || bytes[2] != b':' || bytes[5] != b':' {
            return Err(ClockTimeError::Format);
        }
        let hours = pair(&bytes[..2]).ok_or(ClockTimeError::Format)?;
        let minutes = pair(&bytes[3..5]).ok_or(ClockTimeError::Format)?;
        let seconds = pair(&bytes[6..]).ok_or(ClockTimeError::Format)?;
        if hours >= 24 || minutes >= 60 || seconds >= 60 {
            return Err(ClockTimeError::Range);
        }
        let hour_seconds = hours.checked_mul(3600).ok_or(ClockTimeError::Range)?;
        let minute_seconds = minutes.checked_mul(60).ok_or(ClockTimeError::Range)?;
        let total = hour_seconds
            .checked_add(minute_seconds)
            .and_then(|partial| partial.checked_add(seconds))
            .ok_or(ClockTimeError::Range)?;
        Self::try_from(total)
    }
}

impl fmt::Display for ClockTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let hours = self.0 / 3600;
        let minutes = self.0 % 3600 / 60;
        let seconds = self.0 % 60;
        write!(f, "{hours:02}:{minutes:02}:{seconds:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_valid_daily_times() {
        for seconds in [0, 1, 3661, 86_399] {
            let time = ClockTime::try_from(seconds).expect("within day");
            assert_eq!(time.to_string().parse::<ClockTime>(), Ok(time));
        }
        assert_eq!(
            ClockTime::try_from(3661).expect("valid").to_string(),
            "01:01:01"
        );
    }

    #[test]
    fn distinguishes_malformed_text_from_out_of_range_time() {
        assert_eq!("1:02:03".parse::<ClockTime>(), Err(ClockTimeError::Format));
        assert_eq!("12:aa:03".parse::<ClockTime>(), Err(ClockTimeError::Format));
        assert_eq!("24:00:00".parse::<ClockTime>(), Err(ClockTimeError::Range));
        assert_eq!(ClockTime::try_from(86_400), Err(ClockTimeError::Range));
    }
}
