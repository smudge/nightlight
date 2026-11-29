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
        write!(f, "{}", self.format(Locale::current().is_24_hr()))
    }
}

impl Time {
    fn format(&self, is_24_hr: bool) -> String {
        match is_24_hr {
            true => self.inner.format("%-H:%M"),
            false => self.inner.format("%-I:%M%p"),
        }
    }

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

#[cfg(test)]
mod tests {
    use super::Time;

    fn parse(value: &str) -> Result<(u8, u8), String> {
        Time::parse(&value.to_string()).map(|time| time.tuple())
    }

    fn invalid(value: &str) -> Result<(u8, u8), String> {
        Err(format!("Invalid string value '{}'", value))
    }

    #[test]
    fn parses_12_hour_times() {
        assert_eq!(parse("7:45pm"), Ok((19, 45)));
        assert_eq!(parse("7:45PM"), Ok((19, 45)));
        assert_eq!(parse("9:30am"), Ok((9, 30)));
        assert_eq!(parse("7pm"), Ok((19, 0)));
        assert_eq!(parse("7PM"), Ok((19, 0)));
    }

    #[test]
    fn parses_midnight_and_noon_in_12_hour_time() {
        assert_eq!(parse("12am"), Ok((0, 0)));
        assert_eq!(parse("12:30am"), Ok((0, 30)));
        assert_eq!(parse("12pm"), Ok((12, 0)));
        assert_eq!(parse("12:30pm"), Ok((12, 30)));
    }

    #[test]
    fn parses_24_hour_times() {
        assert_eq!(parse("19:45"), Ok((19, 45)));
        assert_eq!(parse("7:05"), Ok((7, 5)));
        assert_eq!(parse("07:05"), Ok((7, 5)));
        assert_eq!(parse("0:00"), Ok((0, 0)));
        assert_eq!(parse("23:59"), Ok((23, 59)));
        assert_eq!(parse("19"), Ok((19, 0)));
        assert_eq!(parse("0"), Ok((0, 0)));
    }

    #[test]
    fn rejects_invalid_times() {
        for value in ["", "abc", "24:00", " 7pm"] {
            assert_eq!(parse(value), invalid(value));
        }
    }

    #[test]
    fn tuples_round_trip_within_a_day() {
        for tuple in [(0, 0), (12, 30), (23, 59)] {
            assert_eq!(Time::from_tuple(tuple).unwrap().tuple(), tuple);
        }
        assert!(Time::from_tuple((24, 0)).is_err());
        assert!(Time::from_tuple((23, 60)).is_err());
    }

    #[test]
    fn formats_12_hour_times() {
        let format = |tuple| Time::from_tuple(tuple).unwrap().format(false);
        assert_eq!(format((0, 5)), "12:05am");
        assert_eq!(format((9, 30)), "9:30am");
        assert_eq!(format((12, 0)), "12:00pm");
        assert_eq!(format((13, 5)), "1:05pm");
        assert_eq!(format((23, 59)), "11:59pm");
    }

    #[test]
    fn formats_24_hour_times() {
        let format = |tuple| Time::from_tuple(tuple).unwrap().format(true);
        assert_eq!(format((0, 5)), "0:05");
        assert_eq!(format((9, 30)), "9:30");
        assert_eq!(format((13, 5)), "13:05");
        assert_eq!(format((23, 59)), "23:59");
    }

    #[test]
    fn formatted_times_parse_back() {
        for hour in 0..24 {
            for minute in [0, 1, 30, 59] {
                let time = Time::from_tuple((hour, minute)).unwrap();
                for is_24_hr in [true, false] {
                    assert_eq!(parse(&time.format(is_24_hr)), Ok((hour, minute)));
                }
            }
        }
    }
}
