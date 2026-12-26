use std::fmt;
use std::str::FromStr;

use laravel::time::civil;
use laravel::time::tz::TimeZone;

use crate::locale::Unit;
use crate::{
    Error, JalaliDateTime, Locale, Weekday, calendar, config, days_in_month, format, is_leap_year, is_valid_date, parse,
};

/// A day of the Jalali calendar without a time of day, such as a birthday or an invoice's due date.
///
/// ```
/// use laravel_jalali::JalaliDate;
///
/// #[laravel::model::model]
/// pub struct User {
///     pub id: i64,
///     pub birthday: Option<JalaliDate>,
/// }
/// ```
///
/// It reads and writes a `DATE` column, which keeps holding the Gregorian date, and it is the
/// Jalali date in JSON and in forms (`"1370-05-12"`). It always is a real day: arithmetic that
/// leaves the calendar stops at [`MIN`](Self::MIN) or [`MAX`](Self::MAX).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JalaliDate {
    year: i16,
    month: i8,
    day: i8,
}

/// Returns a date that is written in code. A day that isn't in the calendar stops the build:
///
/// ```
/// use laravel_jalali::jalali;
///
/// assert_eq!(jalali!(1405/10/5).format("l j F Y"), "شنبه 5 دی 1405");
/// ```
///
/// ```compile_fail
/// # use laravel_jalali::jalali;
/// let date = jalali!(1404/12/30); // 1404 isn't a leap year
/// ```
#[macro_export]
macro_rules! jalali {
    ($year:literal / $month:literal / $day:literal) => {
        const { $crate::JalaliDate::constant($year, $month, $day) }
    };
}

impl JalaliDate {
    /// The first day that the package converts, 1 Farvardin 1.
    pub const MIN: Self = Self::constant(1, 1, 1);
    /// The last day that the package converts, 10 Dey 9378, which is 31 December 9999.
    pub const MAX: Self = Self::from_unix_days(i64::MAX);

    /// Returns a date.
    ///
    /// # Errors
    ///
    /// Returns an error when it isn't a real day, such as 30 Esfand of a year that isn't a leap
    /// year.
    pub fn new(year: i16, month: i8, day: i8) -> Result<Self, Error> {
        if !is_valid_date(year, month, day) {
            return Err(Error::new(format!("{year:04}-{month:02}-{day:02} isn't a Jalali date")));
        }

        Ok(Self { year, month, day })
    }

    /// Returns a date that is written in code. [`jalali!`](crate::jalali) is the short form.
    ///
    /// # Panics
    ///
    /// Panics when it isn't a real day. In a `const`, that stops the build.
    #[must_use]
    pub const fn constant(year: i16, month: i8, day: i8) -> Self {
        assert!(is_valid_date(year, month, day), "not a Jalali date");

        Self { year, month, day }
    }

    /// Returns today's date in the default time zone, from the application's clock.
    ///
    /// # Panics
    ///
    /// Panics outside of the application, as [`laravel::now`] does. So do the methods that compare
    /// a date with today.
    #[must_use]
    pub fn today() -> Self {
        JalaliDateTime::now().date()
    }

    /// Returns the date after [`today`](Self::today).
    #[must_use]
    pub fn tomorrow() -> Self {
        Self::today().add_days(1)
    }

    /// Returns the date before [`today`](Self::today).
    #[must_use]
    pub fn yesterday() -> Self {
        Self::today().add_days(-1)
    }

    /// Reads a Jalali date written with its year first, such as `1405/10/05`, `1405-10-5`,
    /// `1405.10.05`, or `۱۴۰۵/۱۰/۰۵`, or with the month's name, such as `5 دی 1405` or
    /// `شنبه ۵ دی ۱۴۰۵`. For another order, use [`parse_format`](Self::parse_format).
    ///
    /// # Errors
    ///
    /// Returns an error for a day that isn't in the calendar, and for a year past 1699, which is a
    /// Gregorian date in the wrong place.
    pub fn parse(text: &str) -> Result<Self, Error> {
        parse::date(text).ok_or_else(|| Error::new(format!("`{text}` isn't a Jalali date written as 1405-10-05")))
    }

    /// Reads text in exactly one layout, as [`JalaliDateTime::parse_format`] does.
    ///
    /// # Errors
    ///
    /// Returns an error when the text isn't a date in that layout.
    pub fn parse_format(layout: &str, text: &str) -> Result<Self, Error> {
        Ok(JalaliDateTime::parse_format(layout, text)?.date())
    }

    /// Returns the Jalali year.
    #[must_use]
    pub const fn year(self) -> i16 {
        self.year
    }

    /// Returns the Jalali month, from 1 to 12.
    #[must_use]
    pub const fn month(self) -> i8 {
        self.month
    }

    /// Returns the day of the month.
    #[must_use]
    pub const fn day(self) -> i8 {
        self.day
    }

    /// Returns the same day in the Gregorian calendar.
    #[must_use]
    pub fn gregorian(self) -> civil::Date {
        // A timestamp ends a day before the calendar does.
        laravel::time::Timestamp::from_second(self.unix_days() * 86_400)
            .map_or(civil::Date::MAX, |midnight| TimeZone::UTC.to_datetime(midnight).date())
    }

    const fn unix_days(self) -> i64 {
        calendar::unix_days(self.year as i64, self.month as i64, self.day as i64)
    }

    /// Converts a Gregorian date, or returns an error when it is outside the calendar.
    pub(crate) fn checked(date: civil::Date) -> Result<Self, Error> {
        let jalali = Self::from(date);
        if jalali.gregorian() != date {
            return Err(Error::new(format!("{date} is outside the Jalali calendar")));
        }

        Ok(jalali)
    }

    /// Returns a day of a month, or the month's last day when it is shorter, inside the calendar.
    const fn clamped(year: i64, month: i8, day: i8) -> Self {
        if year < calendar::MIN_YEAR {
            return Self::MIN;
        }
        if year > calendar::MAX_YEAR {
            return Self::MAX;
        }
        let last = days_in_month(year as i16, month);
        let day = if day > last { last } else { day };
        if year == calendar::MAX_YEAR {
            return Self::from_unix_days(calendar::unix_days(year, month as i64, day as i64));
        }

        Self {
            year: year as i16,
            month,
            day,
        }
    }

    const fn from_unix_days(days: i64) -> Self {
        let (year, month, day) = calendar::from_unix_days(days);

        Self { year, month, day }
    }

    /// Returns the date at a time of day in the default time zone. When the clock skips that time,
    /// as Iran's did at midnight each spring until 2022, it is as much later as the clock moved, so
    /// 00:30 becomes 01:30.
    ///
    /// # Errors
    ///
    /// Returns an error when the time isn't a time of day.
    pub fn at(self, hour: i8, minute: i8, second: i8) -> Result<JalaliDateTime, Error> {
        self.at_in(hour, minute, second, &config::settings().timezone)
    }

    /// Returns the date at a time of day in a time zone, as [`at`](Self::at) does.
    ///
    /// # Errors
    ///
    /// Returns an error when the time isn't a time of day.
    pub fn at_in(self, hour: i8, minute: i8, second: i8, timezone: &TimeZone) -> Result<JalaliDateTime, Error> {
        let time = civil::Time::new(hour, minute, second, 0)
            .ok()
            .filter(|_| second <= 59)
            .ok_or_else(|| Error::new(format!("{hour:02}:{minute:02}:{second:02} isn't a time of day")))?;

        Ok(JalaliDateTime::on(self, time, timezone))
    }

    /// Returns the first instant of the date in the default time zone.
    #[must_use]
    pub fn start_of_day(self) -> JalaliDateTime {
        JalaliDateTime::on(self, civil::Time::midnight(), &config::settings().timezone)
    }

    /// Returns the last instant of the date in the default time zone.
    #[must_use]
    pub fn end_of_day(self) -> JalaliDateTime {
        self.start_of_day().end_of(self)
    }

    /// Returns the month's name in the default language, such as "دی".
    #[must_use]
    pub fn month_name(self) -> String {
        self.format("F")
    }

    /// Returns the day of the week.
    #[must_use]
    pub const fn weekday(self) -> Weekday {
        Weekday::of(self.unix_days())
    }

    /// Returns the day of the year, from 1 to 366.
    #[must_use]
    pub const fn day_of_year(self) -> i16 {
        (self.unix_days() - self.start_of_year().unix_days() + 1) as i16
    }

    /// Returns the week of the year, from 1 to 54. Weeks start on Saturday, and 1 Farvardin is in
    /// the first one.
    #[must_use]
    pub const fn week_of_year(self) -> i8 {
        ((self.day_of_year() + self.start_of_year().weekday().number() as i16 + 6) / 7) as i8
    }

    /// Returns the season, from 1 for spring to 4 for winter.
    #[must_use]
    pub const fn quarter(self) -> i8 {
        (self.month + 2) / 3
    }

    /// Returns the number of days in the date's month.
    #[must_use]
    pub const fn days_in_month(self) -> i8 {
        days_in_month(self.year, self.month)
    }

    /// Returns whether the date's year has 366 days.
    #[must_use]
    pub const fn is_leap_year(self) -> bool {
        is_leap_year(self.year)
    }

    /// Returns the date in another year. 30 Esfand becomes 29 Esfand in a year that isn't a leap
    /// year.
    #[must_use]
    pub fn with_year(self, year: i16) -> Self {
        self.add_years(i64::from(year) - i64::from(self.year))
    }

    /// Returns the date in another month of its year, on the month's last day when it is shorter.
    /// A month past 12 or before 1 moves the year.
    #[must_use]
    pub fn with_month(self, month: i8) -> Self {
        self.add_months(i64::from(month) - i64::from(self.month))
    }

    /// Returns another day of the date's month. A day past the end of the month is the month's
    /// last day.
    #[must_use]
    pub fn with_day(self, day: i8) -> Self {
        Self::clamped(i64::from(self.year), self.month, day.max(1))
    }

    /// Returns the date `days` later, or earlier when it is negative.
    #[must_use]
    pub const fn add_days(self, days: i64) -> Self {
        Self::from_unix_days(self.unix_days().saturating_add(days))
    }

    /// Returns the date `weeks` later, or earlier when it is negative.
    #[must_use]
    pub const fn add_weeks(self, weeks: i64) -> Self {
        self.add_days(weeks.saturating_mul(7))
    }

    /// Returns the date `months` later, or earlier when it is negative. It stops at the end of a
    /// shorter month, so a month after 31 Shahrivar is 30 Mehr.
    #[must_use]
    pub fn add_months(self, months: i64) -> Self {
        let months = (i64::from(self.year) * 12 + i64::from(self.month) - 1).saturating_add(months);

        Self::clamped(months.div_euclid(12), (months.rem_euclid(12) + 1) as i8, self.day)
    }

    /// Returns the date `years` later, or earlier when it is negative. A year after 30 Esfand is
    /// 29 Esfand.
    #[must_use]
    pub fn add_years(self, years: i64) -> Self {
        self.add_months(years.saturating_mul(12))
    }

    /// Returns the Saturday that starts the date's week.
    #[must_use]
    pub const fn start_of_week(self) -> Self {
        self.add_days(-(self.weekday().number() as i64))
    }

    /// Returns the Friday that ends the date's week.
    #[must_use]
    pub const fn end_of_week(self) -> Self {
        self.add_days(6 - self.weekday().number() as i64)
    }

    /// Returns the first day of the date's month.
    #[must_use]
    pub const fn start_of_month(self) -> Self {
        Self { day: 1, ..self }
    }

    /// Returns the last day of the date's month.
    #[must_use]
    pub const fn end_of_month(self) -> Self {
        Self::clamped(self.year as i64, self.month, 31)
    }

    /// Returns the first day of the date's season.
    #[must_use]
    pub const fn start_of_quarter(self) -> Self {
        Self {
            month: self.quarter() * 3 - 2,
            day: 1,
            ..self
        }
    }

    /// Returns the last day of the date's season.
    #[must_use]
    pub const fn end_of_quarter(self) -> Self {
        Self {
            month: self.quarter() * 3,
            ..self
        }
        .end_of_month()
    }

    /// Returns 1 Farvardin of the date's year.
    #[must_use]
    pub const fn start_of_year(self) -> Self {
        Self {
            month: 1,
            day: 1,
            ..self
        }
    }

    /// Returns the last day of Esfand of the date's year.
    #[must_use]
    pub const fn end_of_year(self) -> Self {
        Self { month: 12, ..self }.end_of_month()
    }

    /// Returns whether the date is from `a` to `b`, both included, in either order.
    #[must_use]
    pub fn is_between(self, a: Self, b: Self) -> bool {
        self >= a.min(b) && self <= a.max(b)
    }

    /// Returns the days from this date to `other`, negative when `other` is earlier.
    #[must_use]
    pub const fn diff_in_days(self, other: Self) -> i64 {
        other.unix_days() - self.unix_days()
    }

    /// Returns the whole weeks from this date to `other`.
    #[must_use]
    pub const fn diff_in_weeks(self, other: Self) -> i64 {
        self.diff_in_days(other) / 7
    }

    /// Returns the whole Jalali months from this date to `other`, negative when `other` is earlier.
    #[must_use]
    pub fn diff_in_months(self, other: Self) -> i64 {
        let months =
            (i64::from(other.year) - i64::from(self.year)) * 12 + i64::from(other.month) - i64::from(self.month);

        whole(months, &self.add_months(months), &other)
    }

    /// Returns the whole Jalali years from this date to `other`, negative when `other` is earlier.
    #[must_use]
    pub fn diff_in_years(self, other: Self) -> i64 {
        self.diff_in_months(other) / 12
    }

    /// Returns how many years old someone born on this date is today.
    #[must_use]
    pub fn age(self) -> i64 {
        self.diff_in_years(Self::today())
    }

    /// Returns whether the date is today.
    #[must_use]
    pub fn is_today(self) -> bool {
        self == Self::today()
    }

    /// Returns whether the date is tomorrow.
    #[must_use]
    pub fn is_tomorrow(self) -> bool {
        self == Self::tomorrow()
    }

    /// Returns whether the date is yesterday.
    #[must_use]
    pub fn is_yesterday(self) -> bool {
        self == Self::yesterday()
    }

    /// Returns whether the date is before today.
    #[must_use]
    pub fn is_past(self) -> bool {
        self < Self::today()
    }

    /// Returns whether the date is after today.
    #[must_use]
    pub fn is_future(self) -> bool {
        self > Self::today()
    }

    /// Returns whether the date is in this week.
    #[must_use]
    pub fn is_current_week(self) -> bool {
        self.start_of_week() == Self::today().start_of_week()
    }

    /// Returns whether the date is in the week after this one.
    #[must_use]
    pub fn is_next_week(self) -> bool {
        self.start_of_week() == Self::today().add_weeks(1).start_of_week()
    }

    /// Returns whether the date is in the week before this one.
    #[must_use]
    pub fn is_last_week(self) -> bool {
        self.start_of_week() == Self::today().add_weeks(-1).start_of_week()
    }

    /// Returns whether the date is in this month of this year.
    #[must_use]
    pub fn is_current_month(self) -> bool {
        self.is_same_month(Self::today())
    }

    /// Returns whether the date is in the month after this one.
    #[must_use]
    pub fn is_next_month(self) -> bool {
        self.is_same_month(Self::today().add_months(1))
    }

    /// Returns whether the date is in the month before this one.
    #[must_use]
    pub fn is_last_month(self) -> bool {
        self.is_same_month(Self::today().add_months(-1))
    }

    /// Returns whether the date is in this year.
    #[must_use]
    pub fn is_current_year(self) -> bool {
        self.year == Self::today().year
    }

    /// Returns whether the date is in the year after this one.
    #[must_use]
    pub fn is_next_year(self) -> bool {
        self.year == Self::today().year + 1
    }

    /// Returns whether the date is in the year before this one.
    #[must_use]
    pub fn is_last_year(self) -> bool {
        self.year == Self::today().year - 1
    }

    /// Returns whether both dates are in the same month of the same year.
    #[must_use]
    pub const fn is_same_month(self, other: Self) -> bool {
        self.year == other.year && self.month == other.month
    }

    /// Returns whether `other` is an anniversary of this date. Someone born on 30 Esfand has their
    /// birthday on 29 Esfand in years without that day.
    #[must_use]
    pub fn is_birthday(self, other: Self) -> bool {
        self.with_year(other.year) == other
    }

    /// Returns whether the date is a Thursday or a Friday, or one of the days that
    /// [`JalaliConfig::weekend`](crate::JalaliConfig::weekend) sets.
    #[must_use]
    pub fn is_weekend(self) -> bool {
        config::settings().weekend.contains(&self.weekday())
    }

    /// Returns whether the date isn't in the weekend. [`is_working_day`](Self::is_working_day)
    /// leaves out the holidays too.
    #[must_use]
    pub fn is_weekday(self) -> bool {
        !self.is_weekend()
    }

    /// Formats the date with a layout such as `l j F Y`, in the default language.
    /// [`JalaliDateTime::format`] lists the letters. A time of day in the layout is midnight.
    #[must_use]
    pub fn format(self, layout: &str) -> String {
        self.format_in(&config::settings().locale, layout)
    }

    /// Formats the date as [`format`](Self::format) does, in another language.
    #[must_use]
    pub fn format_in(self, locale: &Locale, layout: &str) -> String {
        format::write(self, None, locale, layout, false)
    }

    /// Formats the date with its numbers in words, as [`JalaliDateTime::format_word`] does.
    #[must_use]
    pub fn format_word(self, layout: &str) -> String {
        format::write(self, None, &config::settings().locale, layout, true)
    }

    /// Formats the same day of the Gregorian calendar with a `strftime` layout, such as
    /// `%Y-%m-%d`.
    #[must_use]
    pub fn format_gregorian(self, layout: &str) -> String {
        self.gregorian().strftime(layout).to_string()
    }

    /// Describes the date relative to today in the default language, such as "امروز", "فردا", or
    /// "3 روز قبل".
    #[must_use]
    pub fn for_humans(self) -> String {
        self.for_humans_in(&config::settings().locale)
    }

    /// Describes the date as [`for_humans`](Self::for_humans) does, in another language.
    #[must_use]
    pub fn for_humans_in(self, locale: &Locale) -> String {
        let (today, messages) = (Self::today(), locale.messages());
        match today.diff_in_days(self) {
            0 => return messages.today.clone(),
            1 => return messages.tomorrow.clone(),
            -1 => return messages.yesterday.clone(),
            _ => {}
        }

        let (months, days) = (today.diff_in_months(self), today.diff_in_days(self));
        let (number, unit) = match (months / 12, months, days / 7) {
            (0, 0, 0) => (days, Unit::Day),
            (0, 0, weeks) => (weeks, Unit::Week),
            (0, months, _) => (months, Unit::Month),
            (years, ..) => (years, Unit::Year),
        };

        messages.relative(number, unit)
    }
}

/// Drops a unit that `reached` completes only after `other`.
pub fn whole<T: PartialOrd>(number: i64, reached: &T, other: &T) -> i64 {
    if number > 0 && reached > other {
        number - 1
    } else if number < 0 && reached < other {
        number + 1
    } else {
        number
    }
}

/// Writes the date in the default format, such as `1405-10-05`.
impl fmt::Display for JalaliDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let settings = config::settings();

        f.pad(&self.format_in(&settings.locale, &settings.date_format))
    }
}

impl fmt::Debug for JalaliDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Reads the default format, or any of the forms that [`JalaliDate::parse`] does.
impl FromStr for JalaliDate {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        let settings = config::settings();
        // `parse` reads the usual format by itself, and faster.
        if settings.date_format != config::DATE_FORMAT
            && let Some(time) = parse::format(&settings.date_format, text, &settings.timezone)
        {
            return Ok(time.date());
        }

        Self::parse(text)
    }
}

/// Converts a Gregorian date. One outside the years that the package converts is the first or the
/// last day.
impl From<civil::Date> for JalaliDate {
    fn from(date: civil::Date) -> Self {
        let epoch = civil::Date::constant(1970, 1, 1);

        Self::from_unix_days(epoch.duration_until(date).as_hours() / 24)
    }
}

impl From<JalaliDate> for civil::Date {
    fn from(date: JalaliDate) -> Self {
        date.gregorian()
    }
}
