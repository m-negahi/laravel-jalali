use std::collections::BTreeMap;
use std::fs;
use std::sync::{Arc, LazyLock, PoisonError, RwLock};

use serde::Deserialize;

use crate::{Error, JalaliDate, Locale, Period, config};

/// An official holiday of Iran, or a day off that the application added.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holiday {
    /// The day.
    pub date: JalaliDate,
    /// What the day is for. A day with two occasions has both.
    pub name: String,
}

#[derive(Deserialize)]
struct Occasion {
    #[serde(default)]
    day: String,
    #[serde(default)]
    days: Vec<String>,
    fa: String,
    en: String,
}

/// The file of the holidays that the package includes.
#[derive(Deserialize)]
struct File {
    every_year: Vec<Occasion>,
    by_year: Vec<Occasion>,
}

/// The holidays that the package includes: those on a fixed month and day of the Jalali year, and
/// those of the lunar calendar.
struct Official {
    every_year: BTreeMap<(i8, i8), Arc<Occasion>>,
    by_date: BTreeMap<JalaliDate, Vec<Arc<Occasion>>>,
}

static OFFICIAL: LazyLock<Official> = LazyLock::new(|| {
    const VALID: &str = "holidays.json should be valid";

    let file: File = serde_json::from_str(include_str!("../holidays.json")).expect(VALID);
    let every_year = file.every_year.into_iter().map(|occasion| {
        let (month, day) = occasion.day.split_once('-').expect(VALID);
        let day = (month.parse().expect(VALID), day.parse().expect(VALID));

        (day, Arc::new(occasion))
    });
    let mut official = Official {
        every_year: every_year.collect(),
        by_date: BTreeMap::new(),
    };
    for occasion in file.by_year.into_iter().map(Arc::new) {
        for day in &occasion.days {
            let date = JalaliDate::parse(day).expect(VALID);
            official.by_date.entry(date).or_default().push(Arc::clone(&occasion));
        }
    }

    official
});

impl Official {
    fn on(&self, date: JalaliDate) -> impl Iterator<Item = &Occasion> {
        self.every_year
            .get(&(date.month(), date.day()))
            .into_iter()
            .chain(self.by_date.get(&date).into_iter().flatten())
            .map(|occasion| &**occasion)
    }
}

type Changes = BTreeMap<JalaliDate, String>;

/// What the application changed in the official list.
static CHANGES: LazyLock<RwLock<Arc<Changes>>> = LazyLock::new(RwLock::default);

fn changes() -> Arc<Changes> {
    Arc::clone(&CHANGES.read().unwrap_or_else(PoisonError::into_inner))
}

/// Changes the official holidays, for the whole process and at once, so an application can keep
/// them in its database and call this when they change:
///
/// ```
/// use laravel_jalali::{jalali, set_holidays};
///
/// set_holidays([
///     (jalali!(1406/2/5), "Company anniversary"), // a day off to add
///     (jalali!(1406/1/14), ""),                   // a holiday to remove
/// ]);
///
/// assert!(jalali!(1406/2/5).is_holiday());
/// assert!(!jalali!(1406/1/14).is_holiday());
/// ```
///
/// Days that aren't in `changes` stay as the package has them. Each call replaces the changes of
/// the one before and those of [`JalaliConfig`](crate::JalaliConfig), so an empty map brings the
/// official list back.
pub fn set_holidays<N: Into<String>>(changes: impl IntoIterator<Item = (JalaliDate, N)>) {
    let changes = changes.into_iter().map(|(date, name)| (date, name.into())).collect();

    *CHANGES.write().unwrap_or_else(PoisonError::into_inner) = Arc::new(changes);
}

/// Reads the changes in a JSON file, such as
/// `{"1406-02-05": "Company anniversary", "1406-01-14": null}`.
pub fn read(path: &str) -> Result<Changes, Error> {
    let text = fs::read_to_string(path).map_err(|error| {
        Error::new(format!(
            "JALALI_HOLIDAYS names a file that can't be read, `{path}`: {error}"
        ))
    })?;
    let changes: BTreeMap<JalaliDate, Option<String>> = serde_json::from_str(&text).map_err(|error| {
        Error::new(format!(
            "`{path}` must be a JSON object such as {{\"1406-02-05\": \"Company anniversary\"}}: {error}"
        ))
    })?;

    Ok(changes
        .into_iter()
        .map(|(date, name)| (date, name.unwrap_or_default()))
        .collect())
}

/// Returns whether the package, or a change of the application, has the year's lunar holidays, such
/// as Eid al-Fitr. Their days are official only once the year's calendar is published. In other
/// years, only the holidays on a fixed Jalali day, such as Nowruz, are known.
#[must_use]
pub fn holidays_known(year: i16) -> bool {
    OFFICIAL.by_date.keys().any(|date| date.year() == year)
        || changes()
            .iter()
            .any(|(date, name)| date.year() == year && !name.is_empty())
}

impl JalaliDate {
    /// Returns the name of the holiday on this date, or `None` on any other day. The name is in
    /// English when that is the default language, and in Persian otherwise.
    #[must_use]
    pub fn holiday(self) -> Option<String> {
        if let Some(name) = changes().get(&self) {
            return (!name.is_empty()).then(|| name.clone());
        }

        let english = config::settings().locale == Locale::ENGLISH;
        let names: Vec<_> = OFFICIAL
            .on(self)
            .map(|occasion| if english { &*occasion.en } else { &*occasion.fa })
            .collect();

        (!names.is_empty()).then(|| names.join(if english { ", " } else { "، " }))
    }

    /// Returns whether the date is an official holiday of Iran, or a day off that the application
    /// added. A weekend isn't a holiday by itself.
    #[must_use]
    pub fn is_holiday(self) -> bool {
        if let Some(name) = changes().get(&self) {
            return !name.is_empty();
        }

        OFFICIAL.on(self).next().is_some()
    }

    /// Returns whether the date is neither in the weekend nor a holiday.
    #[must_use]
    pub fn is_working_day(self) -> bool {
        !self.is_weekend() && !self.is_holiday()
    }

    /// Returns the date `n` working days later, or earlier when `n` is negative, such as the day
    /// that a payment clears. `add_working_days(1)` is the next working day, and
    /// `add_working_days(0)` is the date itself.
    #[must_use]
    pub fn add_working_days(self, n: i64) -> Self {
        // There is no working day to find when the whole week is the weekend.
        const DAYS_WITHOUT_WORK: u32 = 366;

        let (mut date, mut left, mut idle) = (self, n.unsigned_abs(), 0);
        while left > 0 && idle < DAYS_WITHOUT_WORK {
            let next = date.add_days(n.signum());
            if next == date {
                // The calendar ends here.
                break;
            }
            date = next;
            if date.is_working_day() {
                left -= 1;
                idle = 0;
            } else {
                idle += 1;
            }
        }

        date
    }
}

impl Period {
    /// Returns the holidays in the period, in order.
    #[must_use]
    pub fn holidays(self) -> Vec<Holiday> {
        self.dates()
            .filter_map(|date| date.holiday().map(|name| Holiday { date, name }))
            .collect()
    }

    /// Returns the number of days in the period that are neither in the weekend nor holidays.
    #[must_use]
    pub fn working_days(self) -> usize {
        self.dates().filter(|date| date.is_working_day()).count()
    }

    fn dates(self) -> impl Iterator<Item = JalaliDate> {
        (0..self.days()).map(move |day| self.from.add_days(day))
    }
}
