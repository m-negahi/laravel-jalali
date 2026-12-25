use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, LazyLock, PoisonError, RwLock};

use serde::Deserialize;

use crate::config;

/// A language that dates are written in.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Locale(Cow<'static, str>);

impl Locale {
    /// `fa`
    pub const PERSIAN: Self = Self(Cow::Borrowed("fa"));
    /// `en`
    pub const ENGLISH: Self = Self(Cow::Borrowed("en"));
    /// `fa_AF`
    pub const DARI: Self = Self(Cow::Borrowed("fa_AF"));
    /// `ar`
    pub const ARABIC: Self = Self(Cow::Borrowed("ar"));
    /// `az`
    pub const AZERBAIJANI: Self = Self(Cow::Borrowed("az"));
    /// `haz`
    pub const HAZARAGI: Self = Self(Cow::Borrowed("haz"));
    /// `ku`
    pub const KURDISH: Self = Self(Cow::Borrowed("ku"));
    /// `ps`
    pub const PASHTO: Self = Self(Cow::Borrowed("ps"));

    /// Returns the language with a code, such as `fa` or `fa_AF`. For a language that the package
    /// doesn't have, add its words with [`register_locale`]. Until then it writes Persian.
    #[must_use]
    pub fn new(code: &str) -> Self {
        Self(Cow::Owned(code.replace('-', "_")))
    }

    /// Returns the language of the current request or job, for
    /// [`JalaliDateTime::format_in`](crate::JalaliDateTime::format_in) on a site in several
    /// languages. When the package doesn't have that language, it returns the default one.
    ///
    /// # Panics
    ///
    /// Panics outside of the application, as [`laravel::lang::locale`] does.
    #[must_use]
    pub fn current() -> Self {
        let locale = Self::new(&laravel::lang::locale());
        if locale.is_known() {
            return locale;
        }
        if let Some((language, _)) = locale.0.split_once('_') {
            let language = Self::new(language);
            if language.is_known() {
                return language;
            }
        }

        config::settings().locale.clone()
    }

    /// Returns the language's code, such as `fa`.
    #[must_use]
    pub fn code(&self) -> &str {
        &self.0
    }

    /// Returns the language's words, to change some of them and pass them to [`register_locale`].
    /// A language that the package doesn't have returns Persian's.
    #[must_use]
    pub fn messages(&self) -> Arc<Messages> {
        let locales = LOCALES.read().unwrap_or_else(PoisonError::into_inner);

        Arc::clone(locales.get(self.code()).unwrap_or_else(|| &locales["fa"]))
    }

    pub(crate) fn is_known(&self) -> bool {
        LOCALES
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .contains_key(self.code())
    }
}

impl fmt::Display for Locale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.code())
    }
}

/// The words that a language writes dates with.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Messages {
    /// The names from Farvardin to Esfand.
    pub months: [String; 12],
    /// The names from Saturday to Friday.
    pub weekdays: [String; 7],
    /// The short names from Saturday to Friday.
    pub short_weekdays: [String; 7],
    /// The names from spring to winter.
    pub seasons: [String; 4],
    /// Second, minute, hour, day, week, month, and year.
    pub units: [String; 7],
    /// The units for a number other than 1, in a language that has them.
    #[serde(default)]
    pub plural_units: Option<[String; 7]>,
    /// A time in the past, with the length of time in place of `:time`.
    pub ago: String,
    /// A time in the future, with the length of time in place of `:time`.
    pub later: String,
    /// "الان"
    pub now: String,
    /// "امروز"
    pub today: String,
    /// "فردا"
    pub tomorrow: String,
    /// "دیروز"
    pub yesterday: String,
    /// The short form of before noon.
    pub am: String,
    /// The short form of after noon.
    pub pm: String,
    /// The long form of before noon.
    pub ante_meridiem: String,
    /// The long form of after noon.
    pub post_meridiem: String,
    /// The suffix of an ordinal number.
    pub ordinal: String,
}

#[derive(Clone, Copy)]
pub enum Unit {
    Second,
    Minute,
    Hour,
    Day,
    Week,
    Month,
    Year,
}

impl Messages {
    /// Writes a signed number of units before or after now.
    pub(crate) fn relative(&self, number: i64, unit: Unit) -> String {
        let names = match &self.plural_units {
            Some(plural) if number.abs() != 1 => plural,
            _ => &self.units,
        };
        let template = if number < 0 { &self.ago } else { &self.later };

        template.replace(":time", &format!("{} {}", number.abs(), names[unit as usize]))
    }
}

static LOCALES: LazyLock<RwLock<BTreeMap<String, Arc<Messages>>>> = LazyLock::new(|| {
    let locales: BTreeMap<String, Messages> =
        serde_json::from_str(include_str!("../locales.json")).expect("locales.json should be valid");

    RwLock::new(
        locales
            .into_iter()
            .map(|(code, messages)| (code, Arc::new(messages)))
            .collect(),
    )
});

/// Adds a language, or replaces the words of one the package includes. Call it while the
/// application starts.
pub fn register_locale(locale: &Locale, messages: Messages) {
    LOCALES
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(locale.code().to_owned(), Arc::new(messages));
}

/// Calls `read` with the words of every language.
pub fn each_language(mut read: impl FnMut(&Messages)) {
    for messages in LOCALES.read().unwrap_or_else(PoisonError::into_inner).values() {
        read(messages);
    }
}
