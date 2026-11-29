extern crate time;

use crate::os::Locale;
use std::fmt;

/// A time of day, to the minute, for a [`Schedule::Custom`](crate::Schedule::Custom).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Time {
    inner: time::Time,
}

// Formats in the system's 12 or 24-hour style.
impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let text = if Locale::current().is_24_hr() {
            self.inner.format("%-H:%M")
        } else {
            self.inner.format("%-I:%M%p")
        };
        write!(f, "{}", text)
    }
}

impl Time {
    fn new(inner: time::Time) -> Result<Time, String> {
        Locale::initialize()?;
        Ok(Time { inner })
    }

    /// Parses 12-hour (`7:45pm`, `7pm`) or 24-hour (`19:45`, `19`) times.
    pub fn parse(value: &String) -> Result<Time, String> {
        let mut time = time::Time::parse(value.to_uppercase(), "%-I:%M%P");
        if time.is_err() {
            time = time::Time::parse(value.to_uppercase(), "%-I%P");
        }
        if time.is_err() {
            time = time::Time::parse(value, "%-H:%M");
        }
        if time.is_err() {
            time = time::Time::parse(value, "%-H");
        }

        match time {
            Ok(time) => Time::new(time),
            Err(_) => Err(format!("Invalid string value '{}'", value)),
        }
    }

    /// Builds a time from an `(hour, minute)` pair, with hours from 0 to 23.
    pub fn from_tuple(tuple: (u8, u8)) -> Result<Time, String> {
        match time::Time::try_from_hms(tuple.0, tuple.1, 0) {
            Ok(time) => Time::new(time),
            Err(_) => Err("Unable to read time value".to_string()),
        }
    }

    /// The `(hour, minute)` pair, with hours from 0 to 23.
    pub fn tuple(&self) -> (u8, u8) {
        (self.inner.hour(), self.inner.minute())
    }
}
