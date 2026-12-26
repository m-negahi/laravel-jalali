//! Validation rules for Jalali dates. Use them in `#[validate(...)]` beside Laravel's own:
//!
//! ```
//! use laravel_jalali::{JalaliDate, jrule};
//!
//! #[laravel::input]
//! pub struct StoreBooking {
//!     #[validate(
//!         required,
//!         jrule::today_or_after(),
//!         invalid = "The :attribute field must be a valid Jalali date."
//!     )]
//!     starts_on: JalaliDate,
//!     #[validate(jrule::after_or_equal("starts_on"))]
//!     ends_on: Option<JalaliDate>,
//! }
//! ```
//!
//! Laravel checks a field's type before any rule runs, and says only that the field is invalid when
//! the text isn't a date. The `invalid` message above says more, and the package translates it.
//!
//! A field may be a [`JalaliDate`], a [`JalaliDateTime`], or a `String` in any of the forms that
//! [`JalaliDateTime::parse`] reads. For text in a layout of your own, use [`format()`], and give the
//! layout to the other rules on the field with [`Check::layout`]. Rules skip a field that is
//! missing or blank.
//!
//! Laravel's own `date`, `after`, and `before` rules read the submitted text as a Gregorian date, so
//! use the rules here in their place.

use laravel::time::{Timestamp, civil};
use laravel::validation::{Field, InputValue, Message, RuleError, ValidationRule};

use crate::format::{Token, tokens};
use crate::{Error, JalaliDate, JalaliDateTime, Locale, to_latin_digits, to_persian_digits};

/// A rule for a Jalali date.
#[derive(Clone, Debug)]
pub struct Check {
    kind: Kind,
    message: &'static str,
    layouts: Vec<String>,
}

#[derive(Clone, Debug)]
enum Kind {
    Date,
    DateTime,
    Format,
    Compare(fn(&Moment, &Moment) -> bool, Operand),
    Between(Operand, Operand),
    Today(fn(JalaliDate, JalaliDate) -> bool),
    Now(fn(&Moment, &Moment) -> bool),
    WorkingDay,
    MinAge(u8),
    MaxAge(u8),
}

/// What a rule compares a field with: another field of the input, or a date.
///
/// Text that starts with a digit is a Jalali date, such as `"1405/01/01"`, and any other text is
/// the name of a field, such as `"starts_on"`. A [`JalaliDate`], a [`JalaliDateTime`], a
/// [`Timestamp`], and a [`civil::Date`] are dates.
#[derive(Clone, Debug)]
pub struct Operand(Result<Side, Error>);

#[derive(Clone, Debug)]
enum Side {
    Field(String),
    Moment(Moment),
}

impl From<&str> for Operand {
    fn from(text: &str) -> Self {
        if to_latin_digits(text).starts_with(|first: char| first.is_ascii_digit()) {
            return Self(
                Moment::read(text, &[])
                    .map(Side::Moment)
                    .ok_or_else(|| Error::new(format!("a validation rule has `{text}`, which isn't a Jalali date"))),
            );
        }

        Self(Ok(Side::Field(text.to_owned())))
    }
}

impl From<String> for Operand {
    fn from(text: String) -> Self {
        text.as_str().into()
    }
}

impl From<JalaliDate> for Operand {
    fn from(date: JalaliDate) -> Self {
        Self(Ok(Side::Moment(Moment::Day(date))))
    }
}

impl From<JalaliDateTime> for Operand {
    fn from(time: JalaliDateTime) -> Self {
        Self(Ok(Side::Moment(Moment::Time(time))))
    }
}

impl From<Timestamp> for Operand {
    fn from(time: Timestamp) -> Self {
        JalaliDateTime::from(time).into()
    }
}

impl From<civil::Date> for Operand {
    fn from(date: civil::Date) -> Self {
        JalaliDate::from(date).into()
    }
}

/// Requires a real Jalali date without a time, such as `1405/10/05`, `1405-10-05`, or `۵ دی ۱۴۰۵`.
#[must_use]
pub const fn date() -> Check {
    Check::new(Kind::Date, "The :attribute field must be a valid Jalali date.")
}

/// Requires a real Jalali date with a time, such as `1405/10/05 14:30`. Without this rule, a
/// [`JalaliDateTime`] field that is sent as a date alone is its midnight.
#[must_use]
pub const fn datetime() -> Check {
    Check::new(
        Kind::DateTime,
        "The :attribute field must be a valid Jalali date and time.",
    )
}

/// Requires text in one of the layouts, with the letters that [`JalaliDateTime::format`] lists,
/// such as `jrule::format(["d/m/Y"])`.
#[must_use]
pub fn format<const N: usize>(layouts: [&str; N]) -> Check {
    Check::new(
        Kind::Format,
        "The :attribute field must be a Jalali date written as :example.",
    )
    .layout(layouts)
}

/// Requires a date after `other`, which is another field's name or a date, as [`Operand`] says.
///
/// A date compares with a moment by its day, so a date is not after a moment on the same day.
#[must_use]
pub fn after(other: impl Into<Operand>) -> Check {
    Check::new(
        Kind::Compare(|value, other| value.order(other).is_gt(), other.into()),
        "The :attribute field must be a date after :date.",
    )
}

/// Requires `other` or a later date. `other` is as in [`after`].
#[must_use]
pub fn after_or_equal(other: impl Into<Operand>) -> Check {
    Check::new(
        Kind::Compare(|value, other| value.order(other).is_ge(), other.into()),
        "The :attribute field must be :date or a later date.",
    )
}

/// Requires a date before `other`. `other` is as in [`after`].
#[must_use]
pub fn before(other: impl Into<Operand>) -> Check {
    Check::new(
        Kind::Compare(|value, other| value.order(other).is_lt(), other.into()),
        "The :attribute field must be a date before :date.",
    )
}

/// Requires `other` or an earlier date. `other` is as in [`after`].
#[must_use]
pub fn before_or_equal(other: impl Into<Operand>) -> Check {
    Check::new(
        Kind::Compare(|value, other| value.order(other).is_le(), other.into()),
        "The :attribute field must be :date or an earlier date.",
    )
}

/// Requires the same date or moment as `other`. `other` is as in [`after`].
#[must_use]
pub fn equal(other: impl Into<Operand>) -> Check {
    Check::new(
        Kind::Compare(|value, other| value.order(other).is_eq(), other.into()),
        "The :attribute field must be the same date as :date.",
    )
}

/// Requires another date or moment than `other`. `other` is as in [`after`].
#[must_use]
pub fn not_equal(other: impl Into<Operand>) -> Check {
    Check::new(
        Kind::Compare(|value, other| value.order(other).is_ne(), other.into()),
        "The :attribute field must be a different date from :date.",
    )
}

/// Requires a date from `first` to `last`, both included. Each is as in [`after`].
#[must_use]
pub fn between(first: impl Into<Operand>, last: impl Into<Operand>) -> Check {
    Check::new(
        Kind::Between(first.into(), last.into()),
        "The :attribute field must be a date from :min to :max.",
    )
}

/// Requires a date after today.
#[must_use]
pub const fn after_today() -> Check {
    Check::new(
        Kind::Today(|date, today| date > today),
        "The :attribute field must be a date after today.",
    )
}

/// Requires today or a later date.
#[must_use]
pub const fn today_or_after() -> Check {
    Check::new(
        Kind::Today(|date, today| date >= today),
        "The :attribute field must be today or a later date.",
    )
}

/// Requires a date before today.
#[must_use]
pub const fn before_today() -> Check {
    Check::new(
        Kind::Today(|date, today| date < today),
        "The :attribute field must be a date before today.",
    )
}

/// Requires today or an earlier date.
#[must_use]
pub const fn today_or_before() -> Check {
    Check::new(
        Kind::Today(|date, today| date <= today),
        "The :attribute field must be today or an earlier date.",
    )
}

/// Requires a moment after now, or a date after today.
#[must_use]
pub const fn future() -> Check {
    Check::new(
        Kind::Now(|value, now| value.order(now).is_gt()),
        "The :attribute field must be in the future.",
    )
}

/// Requires a moment before now, or a date before today.
#[must_use]
pub const fn past() -> Check {
    Check::new(
        Kind::Now(|value, now| value.order(now).is_lt()),
        "The :attribute field must be in the past.",
    )
}

/// Requires a date that is neither in the weekend nor a holiday, as
/// [`JalaliDate::is_working_day`] says.
#[must_use]
pub const fn working_day() -> Check {
    Check::new(Kind::WorkingDay, "The :attribute field must be a working day.")
}

/// Requires the birthday of someone who is at least `years` old today.
#[must_use]
pub const fn min_age(years: u8) -> Check {
    Check::new(
        Kind::MinAge(years),
        "The :attribute field must be the birthday of someone at least :min years old.",
    )
}

/// Requires the birthday of someone who is at most `years` old today, and was born by today.
#[must_use]
pub const fn max_age(years: u8) -> Check {
    Check::new(
        Kind::MaxAge(years),
        "The :attribute field must be the birthday of someone at most :max years old.",
    )
}

impl Check {
    const fn new(kind: Kind, message: &'static str) -> Self {
        Self {
            kind,
            message,
            layouts: Vec::new(),
        }
    }

    /// Returns the rule reading text in one of the layouts, in the field and in a field it compares
    /// with, such as `jrule::after("starts_on").layout(["d/m/Y"])`.
    #[must_use]
    pub fn layout<const N: usize>(mut self, layouts: [&str; N]) -> Self {
        self.layouts = layouts.map(str::to_owned).into();
        self
    }

    /// Reads the other side of a comparison, and how the message names it.
    fn side(&self, operand: &Operand, field: &Field<'_>) -> Result<(Option<Moment>, String), Error> {
        Ok(match operand.0.clone()? {
            Side::Moment(moment) => {
                let label = localized(&moment.to_string());
                (Some(moment), label)
            }
            Side::Field(name) => (
                field.get(&name).and_then(|value| self.read(value.as_str()?)),
                field.other_label(&name),
            ),
        })
    }

    fn read(&self, text: &str) -> Option<Moment> {
        Moment::read(text, &self.layouts)
    }

    /// Reads the field. A rule about the text itself needs the text that was sent, and any other the
    /// date that the form holds.
    fn value(&self, field: &Field<'_>, value: &InputValue) -> Option<Moment> {
        let about_text = matches!(self.kind, Kind::Date | Kind::DateTime | Kind::Format) || !self.layouts.is_empty();
        let value = sent(field).filter(|_| about_text).unwrap_or(value);

        self.read(value.as_str()?)
    }
}

impl ValidationRule for Check {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        // A query field that wasn't sent has the default that the struct gives it.
        let Some(value) = field.value else {
            return Ok(());
        };
        let mut message = Message::new(self.message);
        let value = self.value(field, value);

        let passes = match &self.kind {
            Kind::Date => matches!(value, Some(Moment::Day(_))),
            Kind::DateTime => matches!(value, Some(Moment::Time(_))),
            Kind::Format => {
                let sample = JalaliDateTime::new(1405, 10, 25, 14, 30, 0)?;
                let examples: Vec<_> = self.layouts.iter().map(|layout| sample.format(layout)).collect();
                message = message
                    .with("example", localized(&examples.join(", ")))
                    .with("format", self.layouts.join(", "));
                value.is_some()
            }
            Kind::Compare(passes, other) => {
                let (other, label) = self.side(other, field)?;
                message = message.with("date", label.clone()).with("other", label);
                value.zip(other).is_some_and(|(value, other)| passes(&value, &other))
            }
            Kind::Between(first, last) => {
                let ((first, min), (last, max)) = (self.side(first, field)?, self.side(last, field)?);
                message = message.with("min", min).with("max", max);
                value
                    .zip(first.zip(last))
                    .is_some_and(|(value, (first, last))| value.order(&first).is_ge() && value.order(&last).is_le())
            }
            Kind::Today(passes) => value.is_some_and(|value| passes(value.date(), JalaliDate::today())),
            Kind::Now(passes) => value.is_some_and(|value| passes(&value, &Moment::Time(JalaliDateTime::now()))),
            Kind::WorkingDay => value.is_some_and(|value| value.date().is_working_day()),
            Kind::MinAge(years) => {
                message = message.with("min", localized(&years.to_string()));
                value
                    .map(|value| value.date())
                    .is_some_and(|born| !born.is_future() && born.age() >= i64::from(*years))
            }
            Kind::MaxAge(years) => {
                message = message.with("max", localized(&years.to_string()));
                value
                    .map(|value| value.date())
                    .is_some_and(|born| !born.is_future() && born.age() <= i64::from(*years))
            }
        };

        if passes { Ok(()) } else { Err(field.reject(message)) }
    }
}

/// Returns the value at the field's path as the request sent it.
fn sent<'a>(field: &Field<'a>) -> Option<&'a InputValue> {
    let mut path = field.name.split('.');
    let first = field.input.get(path.next()?)?;

    path.try_fold(first, |value, key| match value.as_array() {
        Some(items) => items.get(key.parse::<usize>().ok()?),
        None => value.get(key),
    })
}

/// Writes a date's digits as the request's language does.
fn localized(text: &str) -> String {
    if Locale::current() == Locale::ENGLISH {
        text.to_owned()
    } else {
        to_persian_digits(text)
    }
}

/// A date, or a date with a time.
#[derive(Clone, Debug)]
enum Moment {
    Day(JalaliDate),
    Time(JalaliDateTime),
}

impl Moment {
    fn read(text: &str, layouts: &[String]) -> Option<Self> {
        if layouts.is_empty() {
            return text
                .parse()
                .map(Self::Day)
                .or_else(|_| text.parse().map(Self::Time))
                .ok();
        }

        layouts.iter().find_map(|layout| {
            let time = JalaliDateTime::parse_format(layout, text).ok()?;

            Some(if has_time(layout) {
                Self::Time(time)
            } else {
                Self::Day(time.date())
            })
        })
    }

    fn date(&self) -> JalaliDate {
        match self {
            Self::Day(date) => *date,
            Self::Time(time) => time.date(),
        }
    }

    fn order(&self, other: &Self) -> std::cmp::Ordering {
        match (self, other) {
            (Self::Time(time), Self::Time(other)) => time.cmp(other),
            _ => self.date().cmp(&other.date()),
        }
    }
}

impl std::fmt::Display for Moment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&match self {
            Self::Day(date) => date.format("Y/m/d"),
            Self::Time(time) => time.format("Y/m/d H:i"),
        })
    }
}

/// Returns whether a layout shows a time of day.
fn has_time(layout: &str) -> bool {
    tokens(layout)
        .iter()
        .any(|token| matches!(token, Token::Letter(letter) if "HGhgisvuAaBcrU".contains(*letter)))
}
