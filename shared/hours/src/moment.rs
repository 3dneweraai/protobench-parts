//! A date and a time.

/// A date and a time, from 2000 to 2099.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Moment {
    /// From 2000 to 2099.
    pub year: u16,
    /// From 1 to 12.
    pub month: u8,
    /// From 1 to 31.
    pub day: u8,
    /// From 0 to 23.
    pub hour: u8,
    /// From 0 to 59.
    pub minute: u8,
    /// From 0 to 59.
    pub second: u8,
}

/// How many days a month has. The chips take every fourth year for a leap one.
fn days(month: u8, year: u16) -> u8 {
    match month {
        2 if year.is_multiple_of(4) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Moment {
    /// Whether there is such a day and such a time.
    #[must_use]
    pub fn is_real(&self) -> bool {
        (2000..2100).contains(&self.year)
            && (1..=12).contains(&self.month)
            && (1..=days(self.month, self.year)).contains(&self.day)
            && self.hour < 24
            && self.minute < 60
            && self.second < 60
    }

    /// The one that is so many seconds after the year 2000 began. One that is
    /// not from 2000 to 2099 is the nearest of them.
    #[must_use]
    pub fn after(seconds: f64) -> Self {
        const DAY: u32 = 86_400;
        // A hundred years are under 2³² seconds.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let seconds = seconds.clamp(0.0, 3_155_759_999.0) as u32;
        let (mut left, mut moment) = (seconds / DAY, FORGOT);
        let all = |year| if days(2, year) == 29 { 366 } else { 365 };
        while left >= all(moment.year) {
            left -= all(moment.year);
            moment.year += 1;
        }
        while left >= u32::from(days(moment.month, moment.year)) {
            left -= u32::from(days(moment.month, moment.year));
            moment.month += 1;
        }
        // Each is under 60.
        let small = |number: u32| u8::try_from(number).unwrap_or(0);
        moment.day += small(left);
        moment.hour = small(seconds % DAY / 3_600);
        moment.minute = small(seconds / 60 % 60);
        moment.second = small(seconds % 60);
        moment
    }

    /// How many days of its year went by before it.
    fn passed(self) -> u16 {
        let before = |month| u16::from(days(month, self.year));
        (1..self.month).map(before).sum::<u16>() + u16::from(self.day) - 1
    }

    /// How many seconds after the year 2000 began it is.
    #[must_use]
    pub fn seconds(&self) -> f64 {
        let years = u32::from(self.year.saturating_sub(2000));
        let days = years * 365 + years.div_ceil(4) + u32::from(self.passed());
        let hours = days * 24 + u32::from(self.hour);
        f64::from(hours * 3_600 + u32::from(self.minute) * 60 + u32::from(self.second))
    }

    /// The day of the week, from 1 for Monday to 7 for Sunday.
    #[must_use]
    pub fn weekday(&self) -> u8 {
        let years = self.year.saturating_sub(2000);
        let passed = years * 365 + years.div_ceil(4) + self.passed();
        // The first of January of 2000 was a Saturday.
        u8::try_from((passed + 5) % 7).unwrap_or(0) + 1
    }

    /// One second later. Answers whether it is another day.
    pub(crate) fn tick(&mut self) -> bool {
        self.second += 1;
        if self.second < 60 {
            return false;
        }
        (self.second, self.minute) = (0, self.minute + 1);
        if self.minute < 60 {
            return false;
        }
        (self.minute, self.hour) = (0, self.hour + 1);
        if self.hour < 24 {
            return false;
        }
        (self.hour, self.day) = (0, self.day + 1);
        if self.day > days(self.month, self.year) {
            (self.day, self.month) = (1, self.month + 1);
        }
        if self.month > 12 {
            (self.month, self.year) = (1, self.year + 1);
        }
        if self.year > 2099 {
            self.year = 2000;
        }
        true
    }
}

/// What it wakes up to with nothing to remember.
pub(crate) const FORGOT: Moment = Moment {
    year: 2000,
    month: 1,
    day: 1,
    hour: 0,
    minute: 0,
    second: 0,
};

#[cfg(test)]
mod tests {
    use super::*;

    /// Ten to midnight of a day that ends a February of 29 days.
    const START: Moment = Moment {
        year: 2028,
        month: 2,
        day: 29,
        hour: 23,
        minute: 59,
        second: 50,
    };

    #[test]
    fn a_day_has_its_day_of_the_week() {
        let day = |year, month, day| Moment {
            year,
            month,
            day,
            ..START
        };
        assert_eq!(START.weekday(), 2);
        assert_eq!(day(2000, 1, 1).weekday(), 6);
        assert_eq!(day(2000, 3, 1).weekday(), 3);
        assert_eq!(day(2026, 12, 31).weekday(), 4);
        assert_eq!(day(2099, 12, 31).weekday(), 4);
        assert!(day(2028, 2, 29).is_real());
        assert!(!day(2027, 2, 29).is_real());
        assert!(!day(2027, 13, 1).is_real());
    }

    #[test]
    fn a_moment_is_its_seconds_since_2000_and_back() {
        for at in [0.0, 86_399.0, 852_107_400.0, 3_155_759_999.0] {
            let moment = Moment::after(at);
            assert!(moment.is_real());
            assert_eq!(moment.seconds().to_bits(), at.to_bits());
        }
        assert_eq!(Moment::after(START.seconds()), START);
        // Past its ends it is the nearest there is.
        assert_eq!(Moment::after(-5.0), Moment::after(0.0));
        assert_eq!(Moment::after(1e12).year, 2099);
    }
}
