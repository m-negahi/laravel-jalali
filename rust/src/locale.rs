use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, LazyLock, PoisonError, RwLock};

use serde::Deserialize;

use crate::config;
use crate::parse::normalize;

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
        let languages = languages();

        Arc::clone(
            languages
                .messages
                .get(self.code())
                .unwrap_or_else(|| &languages.messages["fa"]),
        )
    }

    pub(crate) fn is_known(&self) -> bool {
        languages().messages.contains_key(self.code())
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

/// The words of every language, with the names that a parser looks for.
pub struct Languages {
    messages: BTreeMap<String, Arc<Messages>>,
    pub months: Vec<Name>,
    pub short_months: Vec<Name>,
    pub weekdays: Vec<Name>,
    pub short_weekdays: Vec<Name>,
    pub ordinals: Vec<Name>,
    pub meridiems: Vec<Name>,
}

/// A normalized name of a month, or of another part of a date.
pub struct Name {
    pub text: String,
    /// The place among the language's names, from 1.
    pub position: i64,
    pub locale: String,
}

static LANGUAGES: LazyLock<RwLock<Arc<Languages>>> = LazyLock::new(|| {
    let messages: BTreeMap<String, Messages> =
        serde_json::from_str(include_str!("../locales.json")).expect("locales.json should be valid");
    let messages = messages
        .into_iter()
        .map(|(code, messages)| (code, Arc::new(messages)))
        .collect();

    RwLock::new(Arc::new(Languages::new(messages)))
});

pub fn languages() -> Arc<Languages> {
    Arc::clone(&LANGUAGES.read().unwrap_or_else(PoisonError::into_inner))
}

impl Languages {
    fn new(messages: BTreeMap<String, Arc<Messages>>) -> Self {
        let names = |read: fn(&Messages) -> Vec<(i64, String)>| {
            let mut names: Vec<_> = messages
                .iter()
                .flat_map(|(locale, messages)| {
                    read(messages).into_iter().map(|(position, text)| Name {
                        text: normalize(&text).into_owned(),
                        position,
                        locale: locale.clone(),
                    })
                })
                .filter(|name| !name.text.is_empty())
                .collect();
            // The longest name first, because one may start with another.
            names.sort_by(|a, b| b.text.len().cmp(&a.text.len()).then_with(|| a.text.cmp(&b.text)));

            names
        };

        Self {
            months: names(|messages| (1..).zip(messages.months.clone()).collect()),
            short_months: names(|messages| {
                (1..)
                    .zip(messages.months.iter().map(|month| month.chars().take(3).collect()))
                    .collect()
            }),
            weekdays: names(|messages| {
                (1..)
                    .zip(&messages.weekdays)
                    .flat_map(|(position, weekday)| spellings(weekday).into_iter().map(move |text| (position, text)))
                    .collect()
            }),
            short_weekdays: names(|messages| (1..).zip(messages.short_weekdays.clone()).collect()),
            ordinals: names(|messages| {
                [&*messages.ordinal, "st", "nd", "rd", "th"]
                    .map(|suffix| (1, suffix.to_owned()))
                    .into()
            }),
            meridiems: names(|messages| {
                [
                    (1, &*messages.am),
                    (1, &messages.ante_meridiem),
                    (1, "am"),
                    (2, &messages.pm),
                    (2, &messages.post_meridiem),
                    (2, "pm"),
                ]
                .map(|(half, text)| (half, text.to_owned()))
                .into()
            }),
            messages,
        }
    }
}

/// Returns the ways to write a weekday such as پنجشنبه, which people write as one word or as two.
fn spellings(weekday: &str) -> Vec<String> {
    let joined = normalize(weekday).replace(' ', "");
    match joined.strip_suffix("شنبه") {
        Some(number) if !number.is_empty() => vec![format!("{number} شنبه"), joined],
        _ => vec![weekday.to_owned()],
    }
}

/// Adds a language, or replaces the words of one the package includes. Call it while the
/// application starts.
pub fn register_locale(locale: &Locale, messages: Messages) {
    let mut languages = LANGUAGES.write().unwrap_or_else(PoisonError::into_inner);
    let mut all = languages.messages.clone();
    all.insert(locale.code().to_owned(), Arc::new(messages));
    *languages = Arc::new(Languages::new(all));
}
