use std::borrow::Cow;
use std::fmt::Display;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

use crate::{Error, JalaliDate, JalaliDateTime, config};

/// Writes the Jalali date in the default format.
impl Serialize for JalaliDate {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

/// Writes the Jalali date and time in the default time zone and format, which leaves out fractions
/// of a second.
impl Serialize for JalaliDateTime {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&self.with_time_zone(config::settings().timezone.clone()))
    }
}

/// Reads any of the forms that [`JalaliDate::parse`] does, or the default format.
impl<'de> Deserialize<'de> for JalaliDate {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Cow::<str>::deserialize(deserializer)?
            .parse()
            .map_err(de::Error::custom)
    }
}

/// Reads any of the forms that [`JalaliDateTime::parse`] does, or the default format.
impl<'de> Deserialize<'de> for JalaliDateTime {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Cow::<str>::deserialize(deserializer)?
            .parse()
            .map_err(de::Error::custom)
    }
}

/// Shows and reads a [`Timestamp`](laravel::time::Timestamp), a
/// [`civil::Date`](laravel::time::civil::Date), or an `Option` of one as a Jalali date in JSON, for
/// a field whose type must stay Laravel's own:
///
/// ```
/// use laravel::time::Timestamp;
///
/// #[derive(serde::Serialize)]
/// struct OrderResource {
///     #[serde(with = "laravel_jalali::as_jalali")]
///     shipped_at: Option<Timestamp>,
/// }
/// ```
pub mod as_jalali {
    use super::{Cow, Deserialize, Deserializer, Error, JalaliText, Serialize, Serializer, de};

    /// Writes a date as its Jalali date.
    ///
    /// # Errors
    ///
    /// Returns the serializer's error.
    pub fn serialize<T: JalaliText, S: Serializer>(value: &T, serializer: S) -> Result<S::Ok, S::Error> {
        value.write().serialize(serializer)
    }

    /// Reads a date from its Jalali date.
    ///
    /// # Errors
    ///
    /// Returns an error when the text isn't a Jalali date.
    pub fn deserialize<'de, T: JalaliText, D: Deserializer<'de>>(deserializer: D) -> Result<T, D::Error> {
        let text = Option::<Cow<'de, str>>::deserialize(deserializer)?;

        T::read(text.as_deref()).map_err(|error: Error| de::Error::custom(error))
    }
}

/// A type that [`as_jalali`] converts.
#[doc(hidden)]
pub trait JalaliText: Sized {
    fn write(&self) -> Option<String>;
    fn read(text: Option<&str>) -> Result<Self, Error>;
}

macro_rules! jalali_text {
    ($type:ty as $jalali:ty) => {
        impl JalaliText for $type {
            fn write(&self) -> Option<String> {
                Some(display(&<$jalali>::from(*self)))
            }

            fn read(text: Option<&str>) -> Result<Self, Error> {
                let text = text.ok_or_else(|| Error::new("null isn't a Jalali date"))?;

                text.parse::<$jalali>().map(Into::into)
            }
        }
    };
}

fn display(value: &impl Display) -> String {
    value.to_string()
}

jalali_text!(laravel::time::Timestamp as JalaliDateTime);
jalali_text!(laravel::time::civil::Date as JalaliDate);

impl<T: JalaliText> JalaliText for Option<T> {
    fn write(&self) -> Option<String> {
        self.as_ref().and_then(T::write)
    }

    fn read(text: Option<&str>) -> Result<Self, Error> {
        text.map(|text| T::read(Some(text))).transpose()
    }
}
