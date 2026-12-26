use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock, PoisonError, RwLock};

use laravel::config::Section;
use laravel::time::tz::TimeZone;

use crate::{Error, JalaliDate, Locale, Weekday, holidays, set_holidays};

/// The formats that [`JalaliConfig`] has unless set, which the parsers read by themselves.
pub const DATE_FORMAT: &str = "Y-m-d";
pub const DATETIME_FORMAT: &str = "Y-m-d H:i:s";

/// The package's settings, which every date in the process shares.
///
/// [`JalaliServiceProvider`](crate::JalaliServiceProvider) reads them from the environment. To set
/// them in code, change the section in the application's `with_config`.
#[derive(Clone, Debug, PartialEq, Section)]
pub struct JalaliConfig {
    /// The time zone that dates are shown and read in.
    #[env("JALALI_TIMEZONE", default = "Asia/Tehran")]
    pub timezone: String,
    /// The language that dates are written in, such as `fa` or `en`.
    #[env("JALALI_LOCALE", default = "fa")]
    pub locale: String,
    /// The layout that `to_string` and JSON write a date with.
    #[env("JALALI_DATE_FORMAT", default = "Y-m-d")]
    pub date_format: String,
    /// The layout that `to_string` and JSON write a date and time with.
    #[env("JALALI_DATETIME_FORMAT", default = "Y-m-d H:i:s")]
    pub datetime_format: String,
    /// The days off.
    #[section(default = vec![Weekday::Thursday, Weekday::Friday])]
    pub weekend: Vec<Weekday>,
    /// Changes to the official holidays that the package includes: a name adds a day off, and an
    /// empty one removes one. [`set_holidays`](crate::set_holidays) changes them later.
    #[section(default = BTreeMap::new())]
    pub holidays: BTreeMap<JalaliDate, String>,
    /// A JSON file with such changes, as in `{"1406-02-05": "Company anniversary", "1406-01-14":
    /// null}`. A day in `holidays` wins over the same day in the file.
    #[env("JALALI_HOLIDAYS")]
    pub holidays_file: Option<String>,
}

pub struct Settings {
    pub timezone: TimeZone,
    pub locale: Locale,
    pub date_format: String,
    pub datetime_format: String,
    pub weekend: Vec<Weekday>,
}

static CURRENT: LazyLock<RwLock<Arc<Settings>>> = LazyLock::new(|| {
    let settings = Settings::from_config(JalaliConfig::default()).expect("the default settings should be valid");

    RwLock::new(Arc::new(settings))
});

pub fn settings() -> Arc<Settings> {
    Arc::clone(&CURRENT.read().unwrap_or_else(PoisonError::into_inner))
}

impl Settings {
    fn from_config(config: JalaliConfig) -> Result<Self, Error> {
        let timezone = TimeZone::get(&config.timezone).map_err(|_| {
            Error::new(format!(
                "JALALI_TIMEZONE is `{}`, which isn't a time zone such as Asia/Tehran",
                config.timezone
            ))
        })?;
        let locale = Locale::new(&config.locale);
        if !locale.is_known() {
            return Err(Error::new(format!(
                "JALALI_LOCALE is `{}`, which isn't a language that the package has: add it with \
                 `laravel_jalali::register_locale`, or use one of fa, en, fa_AF, ar, az, haz, ku, and ps",
                config.locale
            )));
        }

        Ok(Self {
            timezone,
            locale,
            date_format: config.date_format,
            datetime_format: config.datetime_format,
            weekend: config.weekend,
        })
    }
}

/// Changes the settings of a program that doesn't register
/// [`JalaliServiceProvider`](crate::JalaliServiceProvider). Call it once, while the program starts.
///
/// # Errors
///
/// Returns an error when the time zone or the language is unknown, or when the file of holidays
/// can't be read.
pub fn configure(mut config: JalaliConfig) -> Result<(), Error> {
    let mut changes = match &config.holidays_file {
        Some(path) => holidays::read(path)?,
        None => BTreeMap::new(),
    };
    changes.append(&mut config.holidays);

    let settings = Settings::from_config(config)?;
    set_holidays(changes);
    *CURRENT.write().unwrap_or_else(PoisonError::into_inner) = Arc::new(settings);

    Ok(())
}
