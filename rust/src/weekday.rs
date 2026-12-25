use std::fmt;

use laravel::time;

use crate::{Locale, config};

/// A day of the Iranian week, which starts on Saturday.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Weekday {
    /// شنبه
    Saturday,
    /// یکشنبه
    Sunday,
    /// دوشنبه
    Monday,
    /// سه شنبه
    Tuesday,
    /// چهارشنبه
    Wednesday,
    /// پنج شنبه
    Thursday,
    /// جمعه
    Friday,
}

impl Weekday {
    const ALL: [Self; 7] = [
        Self::Saturday,
        Self::Sunday,
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
    ];

    /// The weekday of a number of days after 1 January 1970, which was a Thursday.
    pub(crate) const fn of(unix_days: i64) -> Self {
        Self::ALL[(unix_days + 5).rem_euclid(7) as usize]
    }

    /// Returns the days from Saturday, from 0 to 6.
    #[must_use]
    pub const fn number(self) -> i8 {
        self as i8
    }

    /// Returns the day's name in a language, such as "Saturday" in [`Locale::ENGLISH`].
    #[must_use]
    pub fn name_in(self, locale: &Locale) -> String {
        locale.messages().weekdays[self as usize].clone()
    }
}

/// Writes the day's name in the default language, such as "شنبه".
impl fmt::Display for Weekday {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&config::settings().locale.messages().weekdays[*self as usize])
    }
}

impl From<time::Weekday> for Weekday {
    fn from(weekday: time::Weekday) -> Self {
        Self::ALL[(weekday.to_sunday_zero_offset() as usize + 1) % 7]
    }
}

impl From<Weekday> for time::Weekday {
    fn from(weekday: Weekday) -> Self {
        match weekday {
            Weekday::Saturday => Self::Saturday,
            Weekday::Sunday => Self::Sunday,
            Weekday::Monday => Self::Monday,
            Weekday::Tuesday => Self::Tuesday,
            Weekday::Wednesday => Self::Wednesday,
            Weekday::Thursday => Self::Thursday,
            Weekday::Friday => Self::Friday,
        }
    }
}
