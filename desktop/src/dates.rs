//! Calendar helpers for the heatmap. Dates are `YYYY-MM-DD` strings in the user's time zone.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl Day {
    pub fn parse(s: &str) -> Option<Self> {
        let mut parts = s.splitn(3, '-');
        let day = Day {
            year: parts.next()?.parse().ok()?,
            month: parts.next()?.parse().ok()?,
            day: parts.next()?.parse().ok()?,
        };
        (1..=12).contains(&day.month).then_some(day)
    }

    pub fn today() -> Self {
        let d = jiff::ZonedDateTime::now().date();
        Day {
            year: d.year() as i32,
            month: d.month() as u32,
            day: d.day() as u32,
        }
    }

    /// Days since 1970-01-01 (Howard Hinnant's days_from_civil).
    pub fn ordinal(self) -> i64 {
        let y = self.year as i64 - (self.month <= 2) as i64;
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = self.month as i64;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + self.day as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146097 + doe - 719468
    }

    pub fn from_ordinal(z: i64) -> Self {
        let z = z + 719468;
        let era = z.div_euclid(146097);
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let year = (yoe + era * 400 + (month <= 2) as i64) as i32;
        Day { year, month, day }
    }

    /// 0 = Sunday .. 6 = Saturday.
    pub fn weekday(self) -> u32 {
        (self.ordinal() + 4).rem_euclid(7) as u32
    }

    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// One heatmap cell: `column` is the week (0..=53), `row` the weekday (0 = Sunday).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    pub date: Day,
    pub column: u32,
    pub row: u32,
}

/// Every day of `year` placed GitHub-style: columns are Sunday-first weeks starting with Jan 1's week.
pub fn year_grid(year: i32) -> Vec<Cell> {
    let first = Day { year, month: 1, day: 1 };
    let last = Day { year: year + 1, month: 1, day: 1 }.ordinal();
    let offset = first.weekday() as i64;
    (first.ordinal()..last)
        .map(|n| {
            let index = n - first.ordinal() + offset;
            Cell {
                date: Day::from_ordinal(n),
                column: (index / 7) as u32,
                row: (index % 7) as u32,
            }
        })
        .collect()
}

pub fn system_time_zone() -> String {
    jiff::tz::TimeZone::system()
        .iana_name()
        .unwrap_or("UTC")
        .to_string()
}

pub fn format_minutes(minutes: u32) -> String {
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m}m"),
        (h, 0) => format!("{h}h"),
        (h, m) => format!("{h}h {m}m"),
    }
}

pub const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinal_round_trips_and_weekdays() {
        let epoch = Day::parse("1970-01-01").unwrap();
        assert_eq!(epoch.ordinal(), 0);
        assert_eq!(epoch.weekday(), 4, "1970-01-01 was a Thursday");
        let d = Day::parse("2026-12-21").unwrap();
        assert_eq!(d.weekday(), 1, "2026-12-21 is a Monday");
        assert_eq!(Day::from_ordinal(d.ordinal()), d);
        assert_eq!(Day::parse("2024-02-29").unwrap().iso(), "2024-02-29");
        assert_eq!(Day::parse("2026-13-01"), None);
    }

    #[test]
    fn grid_places_year_in_53_or_54_weeks() {
        let grid = year_grid(2026);
        assert_eq!(grid.len(), 365);
        assert_eq!((grid[0].column, grid[0].row), (0, 4), "2026-01-01 is a Thursday");
        let last = grid.last().unwrap();
        assert_eq!(last.date.iso(), "2026-12-31");
        assert_eq!((last.column, last.row), (52, 4));
        assert_eq!(year_grid(2028).len(), 366);
    }

    #[test]
    fn minutes_format() {
        assert_eq!(format_minutes(0), "0m");
        assert_eq!(format_minutes(60), "1h");
        assert_eq!(format_minutes(95), "1h 35m");
    }
}
