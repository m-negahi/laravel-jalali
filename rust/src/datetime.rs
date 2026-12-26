use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Sub};
use std::str::FromStr;

use laravel::time::civil::{self, Time};
use laravel::time::tz::TimeZone;
use laravel::time::{SignedDuration, Timestamp, ZonedDateTime};

use crate::date::whole;
use crate::locale::Unit;
use crate::{Error, JalaliDate, Locale, Weekday, config, format, parse};

const NANOSECOND: SignedDuration = SignedDuration::from_nanos(1);

/// A moment shown in the Jalali calendar, such as when an order was paid.
///
/// ```
/// use laravel_jalali::JalaliDateTime;
///
/// #[laravel::model::model]
/// pub struct Order {
///     pub id: i64,
///     pub paid_at: Option<JalaliDateTime>,
/// }
/// ```
///
/// It reads and writes a timestamp column, which keeps holding the moment in UTC, and it is the
/// Jalali date and time in JSON and in forms (`"1405-10-05 14:30:00"`), in the default time zone.
///
/// Every method that changes it returns a new one. Two are equal when they are the same moment,
/// even in different time zones.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JalaliDateTime(ZonedDateTime);

impl JalaliDateTime {
    /// Returns a moment in the default time zone.
    ///
    /// # Errors
    ///
    /// Returns an error when the date isn't a real day, or the time isn't a time of day.
    pub fn new(year: i16, month: i8, day: i8, hour: i8, minute: i8, second: i8) -> Result<Self, Error> {
        JalaliDate::new(year, month, day)?.at(hour, minute, second)
    }

    /// Returns the current time in the default time zone, from the application's clock, so time
    /// travel in tests moves it.
    ///
    /// # Panics
    ///
    /// Panics outside of the application, as [`laravel::now`] does. So do the methods that compare
    /// a moment with now.
    #[must_use]
    pub fn now() -> Self {
        Self::from(laravel::now())
    }

    /// Converts a time and keeps its time zone. [`From`] converts it to the default one.
    #[must_use]
    pub const fn from_zoned(time: ZonedDateTime) -> Self {
        Self(time)
    }

    /// Converts seconds since 1 January 1970 UTC.
    ///
    /// # Errors
    ///
    /// Returns an error when it is outside the years -9999 to 9999.
    pub fn from_unix(seconds: i64) -> Result<Self, Error> {
        Timestamp::from_second(seconds)
            .map(Self::from)
            .map_err(|_| Error::new(format!("{seconds} seconds since 1970 is outside the calendar")))
    }

    /// Reads a Jalali date and time, such as `1405-10-05 14:30:00`, `1405/10/05 14:30`,
    /// `1405-10-05T14:30:00+03:30`, or `5 دی 1405 14:30`. Text without a time is midnight, and text
    /// without an offset is in the default time zone.
    ///
    /// # Errors
    ///
    /// Returns an error when the text isn't a real date and time.
    pub fn parse(text: &str) -> Result<Self, Error> {
        Self::parse_in(text, &config::settings().timezone)
    }

    /// Reads text as [`parse`](Self::parse) does, written in another time zone.
    ///
    /// # Errors
    ///
    /// Returns an error when the text isn't a real date and time.
    pub fn parse_in(text: &str, timezone: &TimeZone) -> Result<Self, Error> {
        parse::datetime(text, timezone).ok_or_else(|| {
            Error::new(format!(
                "`{text}` isn't a Jalali date and time written as 1405-10-05 14:30:00"
            ))
        })
    }

    /// Reads text in exactly one layout, with the letters of [`format`](Self::format) for a year,
    /// month, day, weekday, or time of day, and `S`, `P`, `O`, and `U`:
    ///
    /// ```
    /// use laravel_jalali::JalaliDateTime;
    ///
    /// # fn main() -> Result<(), laravel_jalali::Error> {
    /// let starts_at = JalaliDateTime::parse_format("d/m/Y H:i", "۰۵/۱۰/۱۴۰۵ ۱۴:۳۰")?;
    ///
    /// assert_eq!(starts_at.to_string(), "1405-10-05 14:30:00");
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// The layout needs a year. Without a month or a day, it reads the first one. A two-digit year
    /// is from 1350 to 1449.
    ///
    /// # Errors
    ///
    /// Returns an error when the text isn't a real date in that layout.
    pub fn parse_format(layout: &str, text: &str) -> Result<Self, Error> {
        Self::parse_format_in(layout, text, &config::settings().timezone)
    }

    /// Reads text as [`parse_format`](Self::parse_format) does, written in another time zone.
    ///
    /// # Errors
    ///
    /// Returns an error when the text isn't a real date in that layout.
    pub fn parse_format_in(layout: &str, text: &str, timezone: &TimeZone) -> Result<Self, Error> {
        parse::format(layout, text, timezone)
            .ok_or_else(|| Error::new(format!("`{text}` isn't a Jalali date written as {layout}")))
    }

    /// Returns a time of day on a date. When the clock moves back and shows that time twice, it is
    /// the first one. When the clock skips it, it is as much later as the clock moved.
    pub(crate) fn on(date: JalaliDate, time: Time, timezone: &TimeZone) -> Self {
        date.gregorian()
            .to_datetime(time)
            .to_zoned_datetime(timezone.clone())
            .map_or_else(|_| Self::last(timezone), Self)
    }

    /// Returns the last moment that a [`Timestamp`] holds, a day before the end of the calendar.
    fn last(timezone: &TimeZone) -> Self {
        Self(Timestamp::MAX.to_zoned_datetime(timezone.clone()))
    }

    fn at_midnight(&self, date: JalaliDate) -> Self {
        Self::on(date, Time::midnight(), self.time_zone())
    }

    pub(crate) fn end_of(&self, date: JalaliDate) -> Self {
        date.gregorian()
            .tomorrow()
            .and_then(|tomorrow| tomorrow.to_zoned_datetime(self.time_zone().clone()))
            .map_or_else(|_| Self::last(self.time_zone()), |tomorrow| Self(tomorrow) - NANOSECOND)
    }

    /// Returns the moment as a [`Timestamp`].
    #[must_use]
    pub fn timestamp(&self) -> Timestamp {
        self.0.timestamp()
    }

    /// Returns the moment in the Gregorian calendar.
    #[must_use]
    pub const fn gregorian(&self) -> &ZonedDateTime {
        &self.0
    }

    /// Returns the seconds since 1 January 1970 UTC.
    #[must_use]
    pub fn unix(&self) -> i64 {
        // `Timestamp::as_second` rounds towards 1970.
        self.timestamp().as_nanosecond().div_euclid(1_000_000_000) as i64
    }

    /// Returns the time zone that the date and time are shown in.
    #[must_use]
    pub fn time_zone(&self) -> &TimeZone {
        self.0.time_zone()
    }

    /// Returns the same moment in another time zone.
    #[must_use]
    pub fn with_time_zone(&self, timezone: TimeZone) -> Self {
        Self(self.0.with_time_zone(timezone))
    }

    /// Returns the Jalali date.
    #[must_use]
    pub fn date(&self) -> JalaliDate {
        self.0.date().into()
    }

    /// Returns the time of day.
    #[must_use]
    pub fn time(&self) -> Time {
        self.0.time()
    }

    /// Returns the Jalali year.
    #[must_use]
    pub fn year(&self) -> i16 {
        self.date().year()
    }

    /// Returns the Jalali month, from 1 to 12.
    #[must_use]
    pub fn month(&self) -> i8 {
        self.date().month()
    }

    /// Returns the day of the month.
    #[must_use]
    pub fn day(&self) -> i8 {
        self.date().day()
    }

    /// Returns the hour, from 0 to 23.
    #[must_use]
    pub fn hour(&self) -> i8 {
        self.0.hour()
    }

    /// Returns the minute, from 0 to 59.
    #[must_use]
    pub fn minute(&self) -> i8 {
        self.0.minute()
    }

    /// Returns the second, from 0 to 59.
    #[must_use]
    pub fn second(&self) -> i8 {
        self.0.second()
    }

    /// Returns the nanosecond within the second.
    #[must_use]
    pub fn subsec_nanosecond(&self) -> i32 {
        self.0.subsec_nanosecond()
    }

    /// Returns the month's name in the default language, such as "دی".
    #[must_use]
    pub fn month_name(&self) -> String {
        self.format("F")
    }

    /// Returns the day of the week.
    #[must_use]
    pub fn weekday(&self) -> Weekday {
        self.date().weekday()
    }

    /// Returns the day of the year, from 1 to 366.
    #[must_use]
    pub fn day_of_year(&self) -> i16 {
        self.date().day_of_year()
    }

    /// Returns the week of the year, as [`JalaliDate::week_of_year`] counts it.
    #[must_use]
    pub fn week_of_year(&self) -> i8 {
        self.date().week_of_year()
    }

    /// Returns the season, from 1 for spring to 4 for winter.
    #[must_use]
    pub fn quarter(&self) -> i8 {
        self.date().quarter()
    }

    /// Returns the number of days in the month.
    #[must_use]
    pub fn days_in_month(&self) -> i8 {
        self.date().days_in_month()
    }

    /// Returns whether the year has 366 days.
    #[must_use]
    pub fn is_leap_year(&self) -> bool {
        self.date().is_leap_year()
    }

    /// Returns the same time of day on another date.
    #[must_use]
    pub fn with_date(&self, date: JalaliDate) -> Self {
        if date == self.date() {
            return self.clone();
        }

        Self::on(date, self.time(), self.time_zone())
    }

    /// Returns another time of day on the same date.
    ///
    /// # Errors
    ///
    /// Returns an error when the time isn't a time of day.
    pub fn with_time(&self, hour: i8, minute: i8, second: i8) -> Result<Self, Error> {
        self.date().at_in(hour, minute, second, self.time_zone())
    }

    /// Returns the time of day that `text` writes, such as `14:30` or `14:30:05`, on the same date.
    ///
    /// # Errors
    ///
    /// Returns an error when the text isn't a time of day.
    pub fn with_time_string(&self, text: &str) -> Result<Self, Error> {
        parse::clock(text)
            .and_then(|[hour, minute, second]| self.with_time(hour, minute, second).ok())
            .ok_or_else(|| Error::new(format!("`{text}` isn't a time of day written as 14:30:05")))
    }

    /// Returns the moment in another year, as [`JalaliDate::with_year`] does.
    #[must_use]
    pub fn with_year(&self, year: i16) -> Self {
        self.with_date(self.date().with_year(year))
    }

    /// Returns the moment in another month, as [`JalaliDate::with_month`] does.
    #[must_use]
    pub fn with_month(&self, month: i8) -> Self {
        self.with_date(self.date().with_month(month))
    }

    /// Returns the moment on another day of its month, as [`JalaliDate::with_day`] does.
    #[must_use]
    pub fn with_day(&self, day: i8) -> Self {
        self.with_date(self.date().with_day(day))
    }

    /// Returns the moment `seconds` later, or earlier when it is negative.
    #[must_use]
    pub fn add_seconds(&self, seconds: i64) -> Self {
        self.clone() + SignedDuration::from_secs(seconds)
    }

    /// Returns the moment `minutes` later, or earlier when it is negative.
    #[must_use]
    pub fn add_minutes(&self, minutes: i64) -> Self {
        self.add_seconds(minutes.saturating_mul(60))
    }

    /// Returns the moment `hours` later, or earlier when it is negative.
    #[must_use]
    pub fn add_hours(&self, hours: i64) -> Self {
        self.add_seconds(hours.saturating_mul(3600))
    }

    /// Returns the same time of day `days` later, or earlier when it is negative.
    #[must_use]
    pub fn add_days(&self, days: i64) -> Self {
        self.with_date(self.date().add_days(days))
    }

    /// Returns the same time of day `weeks` later, or earlier when it is negative.
    #[must_use]
    pub fn add_weeks(&self, weeks: i64) -> Self {
        self.with_date(self.date().add_weeks(weeks))
    }

    /// Returns the same time of day `months` later, stopping at the end of a shorter month as
    /// [`JalaliDate::add_months`] does.
    #[must_use]
    pub fn add_months(&self, months: i64) -> Self {
        self.with_date(self.date().add_months(months))
    }

    /// Returns the same time of day `years` later. A year after 30 Esfand is 29 Esfand.
    #[must_use]
    pub fn add_years(&self, years: i64) -> Self {
        self.with_date(self.date().add_years(years))
    }

    /// Returns the first instant of the minute.
    #[must_use]
    pub fn start_of_minute(&self) -> Self {
        let into = SignedDuration::new(i64::from(self.second()), self.subsec_nanosecond());

        self.clone() - into
    }

    /// Returns the last instant of the minute.
    #[must_use]
    pub fn end_of_minute(&self) -> Self {
        self.start_of_minute().add_minutes(1) - NANOSECOND
    }

    /// Returns the first instant of the hour.
    #[must_use]
    pub fn start_of_hour(&self) -> Self {
        let start = self.start_of_minute().add_minutes(-i64::from(self.minute()));
        if start.hour() != self.hour()
            && let Some(moved) = self.time_zone().preceding(self.timestamp() + NANOSECOND).next()
        {
            // The clock moved to the middle of the hour.
            return Self(moved.timestamp().to_zoned_datetime(self.time_zone().clone()));
        }

        start
    }

    /// Returns the last instant of the hour.
    #[must_use]
    pub fn end_of_hour(&self) -> Self {
        self.start_of_minute().add_minutes(60 - i64::from(self.minute())) - NANOSECOND
    }

    /// Returns the first instant of the day.
    #[must_use]
    pub fn start_of_day(&self) -> Self {
        self.at_midnight(self.date())
    }

    /// Returns the last instant of the day.
    #[must_use]
    pub fn end_of_day(&self) -> Self {
        self.end_of(self.date())
    }

    /// Returns the first instant of the Saturday of the week.
    #[must_use]
    pub fn start_of_week(&self) -> Self {
        self.at_midnight(self.date().start_of_week())
    }

    /// Returns the last instant of the Friday of the week.
    #[must_use]
    pub fn end_of_week(&self) -> Self {
        self.end_of(self.date().end_of_week())
    }

    /// Returns the first instant of the Jalali month.
    #[must_use]
    pub fn start_of_month(&self) -> Self {
        self.at_midnight(self.date().start_of_month())
    }

    /// Returns the last instant of the Jalali month.
    #[must_use]
    pub fn end_of_month(&self) -> Self {
        self.end_of(self.date().end_of_month())
    }

    /// Returns the first instant of the season.
    #[must_use]
    pub fn start_of_quarter(&self) -> Self {
        self.at_midnight(self.date().start_of_quarter())
    }

    /// Returns the last instant of the season.
    #[must_use]
    pub fn end_of_quarter(&self) -> Self {
        self.end_of(self.date().end_of_quarter())
    }

    /// Returns the first instant of 1 Farvardin.
    #[must_use]
    pub fn start_of_year(&self) -> Self {
        self.at_midnight(self.date().start_of_year())
    }

    /// Returns the last instant of Esfand.
    #[must_use]
    pub fn end_of_year(&self) -> Self {
        self.end_of(self.date().end_of_year())
    }

    /// Returns whether the moment is from `a` to `b`, both included, in either order.
    #[must_use]
    pub fn is_between(&self, a: &Self, b: &Self) -> bool {
        self >= a.min(b) && self <= a.max(b)
    }

    /// Returns whichever of `a` and `b` is closer.
    #[must_use]
    pub fn closest<'a>(&self, a: &'a Self, b: &'a Self) -> &'a Self {
        if self.distance(b) < self.distance(a) { b } else { a }
    }

    /// Returns whichever of `a` and `b` is farther.
    #[must_use]
    pub fn farthest<'a>(&self, a: &'a Self, b: &'a Self) -> &'a Self {
        if self.distance(b) > self.distance(a) { b } else { a }
    }

    fn distance(&self, other: &Self) -> SignedDuration {
        self.0.duration_until(&other.0).abs()
    }

    /// Returns the whole seconds from this moment to `other`, negative when `other` is earlier, as
    /// every `diff` method is.
    #[must_use]
    pub fn diff_in_seconds(&self, other: &Self) -> i64 {
        self.0.duration_until(&other.0).as_secs()
    }

    /// Returns the whole minutes from this moment to `other`.
    #[must_use]
    pub fn diff_in_minutes(&self, other: &Self) -> i64 {
        self.diff_in_seconds(other) / 60
    }

    /// Returns the whole hours from this moment to `other`.
    #[must_use]
    pub fn diff_in_hours(&self, other: &Self) -> i64 {
        self.diff_in_seconds(other) / 3600
    }

    /// Returns the whole days from this moment to `other`. A day ends at the same time of day, even
    /// when it is 23 or 25 hours long.
    #[must_use]
    pub fn diff_in_days(&self, other: &Self) -> i64 {
        let days = self.date().diff_in_days(self.date_of(other));

        whole(days, &self.add_days(days), other)
    }

    /// Returns the whole weeks from this moment to `other`.
    #[must_use]
    pub fn diff_in_weeks(&self, other: &Self) -> i64 {
        self.diff_in_days(other) / 7
    }

    /// Returns the whole Jalali months from this moment to `other`.
    #[must_use]
    pub fn diff_in_months(&self, other: &Self) -> i64 {
        let (from, to) = (self.date(), self.date_of(other));
        let months =
            (i64::from(to.year()) - i64::from(from.year())) * 12 + i64::from(to.month()) - i64::from(from.month());

        whole(months, &self.add_months(months), other)
    }

    /// Returns the whole Jalali years from this moment to `other`.
    #[must_use]
    pub fn diff_in_years(&self, other: &Self) -> i64 {
        self.diff_in_months(other) / 12
    }

    /// The date of another moment in this one's time zone.
    fn date_of(&self, other: &Self) -> JalaliDate {
        other.with_time_zone(self.time_zone().clone()).date()
    }

    /// Returns whether the moment is before now.
    #[must_use]
    pub fn is_past(&self) -> bool {
        *self < Self::now()
    }

    /// Returns whether the moment is after now.
    #[must_use]
    pub fn is_future(&self) -> bool {
        *self > Self::now()
    }

    /// Returns whether the moment is today, in its own time zone. For the other checks, such as
    /// [`JalaliDate::is_current_month`], call them on [`date`](Self::date).
    #[must_use]
    pub fn is_today(&self) -> bool {
        self.is_same_day(&Self::now())
    }

    /// Returns whether the moment is tomorrow, in its own time zone.
    #[must_use]
    pub fn is_tomorrow(&self) -> bool {
        self.date() == self.date_of(&Self::now()).add_days(1)
    }

    /// Returns whether the moment was yesterday, in its own time zone.
    #[must_use]
    pub fn is_yesterday(&self) -> bool {
        self.date() == self.date_of(&Self::now()).add_days(-1)
    }

    /// Returns whether the moment is in the weekend, as [`JalaliDate::is_weekend`] does.
    #[must_use]
    pub fn is_weekend(&self) -> bool {
        self.date().is_weekend()
    }

    /// Returns whether the moment isn't in the weekend.
    #[must_use]
    pub fn is_weekday(&self) -> bool {
        !self.is_weekend()
    }

    /// Returns whether the moment is on a holiday, as [`JalaliDate::is_holiday`] does.
    #[must_use]
    pub fn is_holiday(&self) -> bool {
        self.date().is_holiday()
    }

    /// Returns whether the moment is on a working day, as [`JalaliDate::is_working_day`] does.
    #[must_use]
    pub fn is_working_day(&self) -> bool {
        self.date().is_working_day()
    }

    /// Returns whether both moments are on the same date, in this one's time zone.
    #[must_use]
    pub fn is_same_day(&self, other: &Self) -> bool {
        self.date() == self.date_of(other)
    }

    /// Returns whether both moments format to the same text, so `is_same_as("Y-m", &other)`
    /// compares their months.
    #[must_use]
    pub fn is_same_as(&self, layout: &str, other: &Self) -> bool {
        self.format(layout) == other.with_time_zone(self.time_zone().clone()).format(layout)
    }

    /// Formats the moment with a layout in the default language. Layouts use the letters of PHP's
    /// `date` function, as Laravel's PHP packages do:
    ///
    /// ```
    /// # fn main() -> Result<(), laravel_jalali::Error> {
    /// let paid_at = laravel_jalali::JalaliDateTime::new(1405, 10, 5, 14, 30, 0)?;
    ///
    /// assert_eq!(paid_at.format("Y/m/d H:i"), "1405/10/05 14:30");
    /// assert_eq!(paid_at.format("l j F Y"), "شنبه 5 دی 1405");
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// | Letters | Meaning |
    /// | --- | --- |
    /// | `Y` `o` `y` | Year: 1405, 1405, 05 |
    /// | `m` `n` | Month: 01 to 12, 1 to 12 |
    /// | `F` `M` | Month's name: فروردین, فرو |
    /// | `d` `j` | Day: 01 to 31, 1 to 31 |
    /// | `S` | The suffix of an ordinal: م |
    /// | `l` `D` | Weekday's name: شنبه, ش |
    /// | `w` `N` | Weekday: 0 to 6, 1 to 7, from Saturday |
    /// | `z` `W` | Day of the year from 1, week of the year |
    /// | `t` `L` | Days in the month, 1 in a leap year |
    /// | `Q` `q` | Season's name and number |
    /// | `H` `G` | Hour: 00 to 23, 0 to 23 |
    /// | `h` `g` | Hour: 01 to 12, 1 to 12 |
    /// | `i` `s` | Minute and second: 00 to 59 |
    /// | `v` `u` | Milliseconds and microseconds |
    /// | `A` `a` | قبل از ظهر, ق ظ |
    /// | `e` `T` | Time zone's name and abbreviation |
    /// | `P` `O` `Z` | Offset from UTC: +03:30, +0330, 12600 |
    /// | `c` | 1405-10-05T14:30:00+03:30 |
    /// | `r` | ش، 5 دی 1405 14:30:00 +03:30 |
    /// | `U` | Seconds since 1 January 1970 UTC |
    /// | `B` | Swatch Internet Time: 000 to 999 |
    /// | `I` | 1 while daylight saving time applies |
    ///
    /// Any other character stands for itself. Write a backslash before a letter to show the letter.
    /// A layout may also use `strftime`'s directives, such as `%d %B %Y`.
    #[must_use]
    pub fn format(&self, layout: &str) -> String {
        self.format_in(&config::settings().locale, layout)
    }

    /// Formats the moment as [`format`](Self::format) does, in another language, such as
    /// [`Locale::ENGLISH`] or the request's own, [`Locale::current`].
    #[must_use]
    pub fn format_in(&self, locale: &Locale, layout: &str) -> String {
        format::write(self.date(), Some(self), locale, layout, false)
    }

    /// Formats the moment with its numbers in words, so `l jS F Y` returns
    /// "شنبه پنجم دی یک هزار و چهارصد و پنج".
    #[must_use]
    pub fn format_word(&self, layout: &str) -> String {
        self.format_word_in(&config::settings().locale, layout)
    }

    /// Formats the moment as [`format_word`](Self::format_word) does, in another language.
    #[must_use]
    pub fn format_word_in(&self, locale: &Locale, layout: &str) -> String {
        format::write(self.date(), Some(self), locale, layout, true)
    }

    /// Formats the moment in the Gregorian calendar with a `strftime` layout, such as
    /// `%Y-%m-%d %H:%M`.
    #[must_use]
    pub fn format_gregorian(&self, layout: &str) -> String {
        self.0.strftime(layout).to_string()
    }

    /// Describes the moment relative to now in the default language, in its largest whole unit,
    /// such as "3 دقیقه قبل" or "2 ماه بعد".
    #[must_use]
    pub fn for_humans(&self) -> String {
        self.diff_for_humans(&Self::now())
    }

    /// Describes the moment as [`for_humans`](Self::for_humans) does, in another language.
    #[must_use]
    pub fn for_humans_in(&self, locale: &Locale) -> String {
        self.diff_for_humans_in(locale, &Self::now())
    }

    /// Describes the moment relative to another one in the default language.
    #[must_use]
    pub fn diff_for_humans(&self, other: &Self) -> String {
        self.diff_for_humans_in(&config::settings().locale, other)
    }

    /// Describes the moment relative to another one, in another language.
    #[must_use]
    pub fn diff_for_humans_in(&self, locale: &Locale, other: &Self) -> String {
        let other = other.with_time_zone(self.time_zone().clone());
        let messages = locale.messages();

        let days = other.diff_in_days(self);
        let (number, unit) = if days == 0 {
            let seconds = other.diff_in_seconds(self);
            match (seconds / 3600, seconds / 60, seconds) {
                (0, 0, 0) => return messages.now.clone(),
                (0, 0, seconds) => (seconds, Unit::Second),
                (0, minutes, _) => (minutes, Unit::Minute),
                (hours, ..) => (hours, Unit::Hour),
            }
        } else {
            let months = other.diff_in_months(self);
            match (months / 12, months, days / 7) {
                (0, 0, 0) => (days, Unit::Day),
                (0, 0, weeks) => (weeks, Unit::Week),
                (0, months, _) => (months, Unit::Month),
                (years, ..) => (years, Unit::Year),
            }
        };

        messages.relative(number, unit)
    }
}

/// Writes the date and time in the default format, such as `1405-10-05 14:30:00`.
impl fmt::Display for JalaliDateTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let settings = config::settings();

        f.pad(&self.format_in(&settings.locale, &settings.datetime_format))
    }
}

impl fmt::Debug for JalaliDateTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.format("c"))
    }
}

/// Reads the default format, or any of the forms that [`JalaliDateTime::parse`] does.
impl FromStr for JalaliDateTime {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        let settings = config::settings();
        // `parse` reads the usual format by itself, and faster.
        if settings.datetime_format != config::DATETIME_FORMAT
            && let Some(time) = parse::format(&settings.datetime_format, text, &settings.timezone)
        {
            return Ok(time);
        }

        Self::parse_in(text, &settings.timezone)
    }
}

impl PartialEq<Timestamp> for JalaliDateTime {
    fn eq(&self, other: &Timestamp) -> bool {
        self.timestamp() == *other
    }
}

impl PartialOrd<Timestamp> for JalaliDateTime {
    fn partial_cmp(&self, other: &Timestamp) -> Option<Ordering> {
        self.timestamp().partial_cmp(other)
    }
}

/// Moves the moment by an exact length of time. It stops at the end of the year 9999.
impl Add<SignedDuration> for JalaliDateTime {
    type Output = Self;

    fn add(self, duration: SignedDuration) -> Self {
        Self(self.0.saturating_add(duration))
    }
}

/// Moves the moment back by an exact length of time.
impl Sub<SignedDuration> for JalaliDateTime {
    type Output = Self;

    fn sub(self, duration: SignedDuration) -> Self {
        Self(self.0.saturating_sub(duration))
    }
}

/// Shows a moment in the default time zone, which is Asia/Tehran unless you change it.
impl From<Timestamp> for JalaliDateTime {
    fn from(timestamp: Timestamp) -> Self {
        Self(timestamp.to_zoned_datetime(config::settings().timezone.clone()))
    }
}

/// Shows a moment in the default time zone. To keep its own, use [`JalaliDateTime::from_zoned`].
impl From<ZonedDateTime> for JalaliDateTime {
    fn from(time: ZonedDateTime) -> Self {
        time.timestamp().into()
    }
}

impl From<&ZonedDateTime> for JalaliDateTime {
    fn from(time: &ZonedDateTime) -> Self {
        time.timestamp().into()
    }
}

impl From<JalaliDateTime> for Timestamp {
    fn from(time: JalaliDateTime) -> Self {
        time.timestamp()
    }
}

impl From<JalaliDateTime> for ZonedDateTime {
    fn from(time: JalaliDateTime) -> Self {
        time.0
    }
}

/// Converts Laravel's own dates, for the methods that show a model's columns:
///
/// ```
/// use laravel::time::Timestamp;
/// use laravel_jalali::ToJalali;
///
/// struct Order {
///     created_at: Timestamp,
/// }
///
/// impl Order {
///     fn ordered_on(&self) -> String {
///         self.created_at.to_jalali().format("j F Y")
///     }
/// }
/// ```
pub trait ToJalali {
    /// [`JalaliDate`] for a date, and [`JalaliDateTime`] for a moment.
    type Jalali;

    /// Converts the value to the Jalali calendar, a moment in the default time zone.
    fn to_jalali(&self) -> Self::Jalali;
}

impl ToJalali for Timestamp {
    type Jalali = JalaliDateTime;

    fn to_jalali(&self) -> JalaliDateTime {
        (*self).into()
    }
}

impl ToJalali for ZonedDateTime {
    type Jalali = JalaliDateTime;

    fn to_jalali(&self) -> JalaliDateTime {
        self.into()
    }
}

impl ToJalali for civil::Date {
    type Jalali = JalaliDate;

    fn to_jalali(&self) -> JalaliDate {
        (*self).into()
    }
}

impl<T: ToJalali> ToJalali for Option<T> {
    type Jalali = Option<T::Jalali>;

    fn to_jalali(&self) -> Self::Jalali {
        self.as_ref().map(T::to_jalali)
    }
}
