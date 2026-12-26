#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

mod calendar;
mod config;
mod database;
mod date;
mod datetime;
mod digits;
mod error;
mod form;
mod format;
mod holidays;
pub mod jrule;
mod locale;
mod parse;
mod period;
mod provider;
mod serialize;
mod weekday;
mod words;

pub use calendar::{days_in_month, days_in_year, is_leap_year, is_valid_date, is_valid_time, to_gregorian, to_jalali};
pub use config::{JalaliConfig, configure};
pub use date::JalaliDate;
pub use datetime::{JalaliDateTime, ToJalali};
pub use digits::{to_arabic_digits, to_latin_digits, to_persian_digits};
pub use error::Error;
pub use holidays::{Holiday, holidays_known, set_holidays};
pub use locale::{Locale, Messages, register_locale};
pub use period::{Period, PeriodColumn, count_by_month};
pub use provider::JalaliServiceProvider;
pub use serialize::as_jalali;
pub use weekday::Weekday;
pub use words::number_to_words;
