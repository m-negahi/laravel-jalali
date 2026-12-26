use laravel::time::civil;

use crate::{Error, JalaliDate};

/// The days the package converts are from 1 Farvardin 1 to 10 Dey 9378, which is 31 December 9999,
/// the last day that a database holds.
pub const MIN_YEAR: i64 = 1;
pub const MAX_YEAR: i64 = 9378;
const FIRST_DAY: i64 = -EPOCH_DAYS;
const LAST_DAY: i64 = 2_932_896;

/// The days from 1 Farvardin of the year 1 to 1 January 1970.
const EPOCH_DAYS: i64 = 492_268;

/// Returns whether Esfand of `year` has 30 days.
///
/// Leap years follow the 33-year cycle, which matches the official calendar of Iran for every year
/// up to 1501 (2122 in the Gregorian calendar).
#[must_use]
pub const fn is_leap_year(year: i16) -> bool {
    days_in_year(year) == 366
}

/// Returns 366 for a leap year and 365 for any other.
#[must_use]
pub const fn days_in_year(year: i16) -> i16 {
    (year_days(year as i64 + 1) - year_days(year as i64)) as i16
}

/// Returns the number of days in a month of a year, or 0 when `month` isn't from 1 to 12.
#[must_use]
pub const fn days_in_month(year: i16, month: i8) -> i8 {
    match month {
        1..=6 => 31,
        7..=11 => 30,
        12 if is_leap_year(year) => 30,
        12 => 29,
        _ => 0,
    }
}

/// Returns whether a Jalali date is a real day, so 30 Esfand is valid only in a leap year. The last
/// day is 9378-10-10, which is 31 December 9999.
#[must_use]
pub const fn is_valid_date(year: i16, month: i8, day: i8) -> bool {
    year as i64 >= MIN_YEAR
        && year as i64 <= MAX_YEAR
        && day >= 1
        && day <= days_in_month(year, month)
        && unix_days(year as i64, month as i64, day as i64) <= LAST_DAY
}

/// Returns whether `hour`, `minute`, and `second` are a time of day.
#[must_use]
pub const fn is_valid_time(hour: i8, minute: i8, second: i8) -> bool {
    hour >= 0 && hour <= 23 && minute >= 0 && minute <= 59 && second >= 0 && second <= 59
}

/// Converts a Jalali date to a Gregorian year, month, and day.
///
/// # Errors
///
/// Returns an error when the Jalali date isn't a real day.
pub fn to_gregorian(year: i16, month: i8, day: i8) -> Result<(i16, i8, i8), Error> {
    let date = civil::Date::from(JalaliDate::new(year, month, day)?);

    Ok((date.year(), date.month(), date.day()))
}

/// Converts a Gregorian date to a Jalali year, month, and day.
///
/// # Errors
///
/// Returns an error when the Gregorian date isn't a real day, or is before the calendar starts on
/// 21 March 622.
pub fn to_jalali(year: i16, month: i8, day: i8) -> Result<(i16, i8, i8), Error> {
    let date = civil::Date::new(year, month, day)
        .map_err(|_| Error::new(format!("{year:04}-{month:02}-{day:02} isn't a Gregorian date")))?;
    let date = JalaliDate::checked(date)?;

    Ok((date.year(), date.month(), date.day()))
}

/// Returns the days from the start of the calendar to 1 Farvardin of `year`.
const fn year_days(year: i64) -> i64 {
    365 * (year - 1) + (8 * year + 21).div_euclid(33)
}

/// Returns the days from 1 January 1970 to a Jalali date.
pub const fn unix_days(year: i64, month: i64, day: i64) -> i64 {
    let days = year_days(year) + day - 1 - EPOCH_DAYS;

    if month <= 7 {
        days + 31 * (month - 1)
    } else {
        days + 30 * (month - 1) + 6
    }
}

/// Returns the Jalali year, month, and day that is `days` after 1 January 1970, or the first or
/// last day that the package converts when it is outside them.
pub const fn from_unix_days(days: i64) -> (i16, i8, i8) {
    let days = if days < FIRST_DAY {
        FIRST_DAY
    } else if days > LAST_DAY {
        LAST_DAY
    } else {
        days
    } + EPOCH_DAYS;

    let mut year = 1 + (33 * days + 3).div_euclid(12_053);
    while year_days(year) > days {
        year -= 1;
    }
    while year_days(year + 1) <= days {
        year += 1;
    }

    let day = days - year_days(year);
    if day < 186 {
        (year as i16, (day / 31 + 1) as i8, (day % 31 + 1) as i8)
    } else {
        (year as i16, ((day - 186) / 30 + 7) as i8, ((day - 186) % 30 + 1) as i8)
    }
}
