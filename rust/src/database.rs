use laravel::db::{Decode, Nullable, Row, Value};
use laravel::time::{Timestamp, civil};

use crate::{JalaliDate, JalaliDateTime};

/// Reads the Gregorian date that a `DATE` column holds. One before the calendar starts is an error,
/// because saving the model would change it.
impl Decode for JalaliDate {
    fn decode(row: &Row, index: usize) -> laravel::Result<Self> {
        Ok(Self::checked(civil::Date::decode(row, index)?)?)
    }
}

/// Reads the moment that a timestamp column holds.
impl Decode for JalaliDateTime {
    fn decode(row: &Row, index: usize) -> laravel::Result<Self> {
        Timestamp::decode(row, index).map(Into::into)
    }
}

macro_rules! values {
    ($type:ty => $variant:ident, $convert:ident) => {
        impl Nullable for $type {
            fn null() -> Value<'static> {
                Value::$variant(None)
            }
        }

        impl From<$type> for Value<'_> {
            fn from(value: $type) -> Self {
                Self::$variant(Some(value.$convert()))
            }
        }

        impl From<&$type> for Value<'_> {
            fn from(value: &$type) -> Self {
                Self::$variant(Some(value.$convert()))
            }
        }

        impl From<&&$type> for Value<'_> {
            fn from(value: &&$type) -> Self {
                (*value).into()
            }
        }
    };
}

values!(JalaliDate => Date, gregorian);
values!(JalaliDateTime => Timestamp, timestamp);
