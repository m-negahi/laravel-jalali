//! Random and hostile input. `JALALI_ROUNDS=100` runs a hundred times as many cases.

use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::HashSet;
use std::fmt::Debug;
use std::hash::Hash;
use std::panic::catch_unwind;
use std::process::Command;
use std::thread;

use laravel::Application;
use laravel::time::civil;
use laravel::time::tz::{Offset, TimeZone};
use laravel::time::{SignedDuration, Timestamp};
use laravel::validation::{Rule, Rules, ValidationError};
use laravel_jalali::{
    Holiday, JalaliDate, JalaliDateTime, JalaliServiceProvider, Locale, Period, Weekday, days_in_month, holidays_known,
    is_valid_date, jalali, jrule, number_to_words, register_locale, set_holidays, to_arabic_digits, to_gregorian,
    to_jalali, to_latin_digits, to_persian_digits,
};
use serde_json::json;

/// Fails an allocation that no test needs, so that a loop without an end stops before it takes the
/// machine's memory.
struct Limited;

const LARGEST: usize = 64 << 20;

// SAFETY: every call goes to the system's allocator, or returns null, which means that it failed.
unsafe impl GlobalAlloc for Limited {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if layout.size() > LARGEST {
            return std::ptr::null_mut();
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Limited = Limited;

/// SplitMix64, so that every run has the same cases.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ (mixed >> 31)
    }

    /// Returns a number from `first` to `last`.
    fn range(&mut self, first: i64, last: i64) -> i64 {
        first + (self.next() % (last - first + 1) as u64) as i64
    }

    fn pick<'a, T: ?Sized>(&mut self, from: &[&'a T]) -> &'a T {
        from[self.next() as usize % from.len()]
    }

    fn date(&mut self) -> JalaliDate {
        let last = JalaliDate::MIN.diff_in_days(JalaliDate::MAX);

        JalaliDate::MIN.add_days(self.range(0, last))
    }

    /// Returns a day of the years that text may hold.
    fn recent(&mut self) -> JalaliDate {
        let first = jalali!(1200 / 1 / 1);

        first.add_days(self.range(0, first.diff_in_days(jalali!(1499 / 12 / 29))))
    }

    /// Returns a number that is often at an end of its type.
    fn extreme(&mut self) -> i64 {
        let edge = self.pick(&[&0_i64, &1, &-1, &i64::MAX, &i64::MIN, &3_425_000, &-3_425_000]);
        match self.next() % 3 {
            0 => *edge,
            1 => edge.wrapping_add(self.range(-3, 3)),
            _ => self.next() as i64,
        }
    }

    fn text(&mut self, pieces: &[&str], most: i64) -> String {
        (0..self.range(0, most)).map(|_| self.pick(pieces)).collect()
    }
}

fn rounds(number: usize) -> usize {
    let times = std::env::var("JALALI_ROUNDS").map_or(1, |times| times.parse().unwrap());

    number * times
}

fn moment(time: Timestamp, zone: &TimeZone) -> JalaliDateTime {
    JalaliDateTime::from_zoned(time.to_zoned_datetime(zone.clone()))
}

fn at(text: &str) -> JalaliDateTime {
    text.parse().unwrap()
}

#[rustfmt::skip]
const PIECES: &[&str] = &[
    "1405", "۱۴۰۵", "١٤٠٥", "1٤۰5", "9377", "0000", "05", "10", "12", "30", "31", "5", "0", "99", "۵", "٣",
    "/", "-", ".", ":", " ", "  ", ",", "،", "T", "t", "Z", "+", "+03:30", "-0330", "+99", "14:30", "14:30:09", ".5",
    ".123456789", "دی", "دي", "مهر", "اسفند", "Dey", "ESFAND", "شنبه", "سه\u{200c}شنبه", "Saturday", "ق ظ", "pm", "م",
    "st", "چیله", "\0", "\n", "\t", "\u{200c}", "\u{200e}", "\u{200f}", "\u{202b}", "\u{2067}", "\u{feff}", "\u{64e}",
    "\u{301}", "ك", "ى", "İ", "ß", "ǅ", "👩\u{200d}👧", "𝟙", "１", "९", "\u{10ffff}", "%", "\\", "_", "a", "é",
];

#[rustfmt::skip]
const LAYOUTS: &[&str] = &[
    "Y", "y", "o", "m", "n", "F", "M", "d", "j", "S", "l", "D", "w", "N", "z", "W", "t", "L", "Q", "q", "H", "G", "h",
    "g", "i", "s", "v", "u", "A", "a", "B", "I", "e", "T", "P", "O", "Z", "c", "r", "U", "%", "\\", "/", "-", " ", ":",
    "،", "سال", "\0", "\u{200f}", "é", "👧", "%d", "%B", "%c", "%n", "%Q", "%%", "x", "1",
];

#[test]
fn any_text_is_a_date_or_an_error() {
    let mut random = Random(1);
    let locales = [Locale::PERSIAN, Locale::ENGLISH, Locale::ARABIC, Locale::KURDISH];
    let day = at("1405-10-05 14:30");
    let real = |date: JalaliDate| is_valid_date(date.year(), date.month(), date.day());

    for _ in 0..rounds(1500) {
        let text = random.text(PIECES, 9);
        let layout = random.text(LAYOUTS, 6);

        if let Ok(date) = text.parse::<JalaliDate>() {
            assert!(real(date) && date.year() < 1700, "{text:?}");
            assert_eq!(at(&text).date(), date, "{text:?}");
        }
        if let Ok(time) = text.parse::<JalaliDateTime>() {
            assert!(real(time.date()), "{text:?}");
        }
        if let Ok(time) = day.with_time_string(&text) {
            assert_eq!(time.date(), day.date(), "{text:?}");
        }
        for text in [&text, &day.format(&layout)] {
            if let Ok(time) = JalaliDateTime::parse_format(&layout, text) {
                assert!(real(time.date()), "{layout:?} {text:?}");
            }
        }

        let time = moment(
            Timestamp::from_second(random.range(-60_000_000_000, 250_000_000_000)).unwrap(),
            &TimeZone::UTC,
        );
        let locale = random.pick(&[&locales[0], &locales[1], &locales[2], &locales[3]]);
        let _ = (time.format_in(locale, &text), time.format_in(locale, &layout));
        let _ = time.format_word_in(locale, &layout);
        let _ = (time.format_gregorian(&text), time.date().format_gregorian(&layout));
        let _ = jrule::after(text.as_str()).layout([layout.as_str()]);
        assert_eq!(
            to_latin_digits(&to_arabic_digits(&to_persian_digits(&text))),
            to_latin_digits(&text)
        );
    }

    let long = "۱".repeat(200_000);
    JalaliDate::parse(&long).unwrap_err();
    JalaliDateTime::parse(&format!("1405-10-05 {}", " ".repeat(200_000))).unwrap();
    JalaliDateTime::parse_format(&"Y".repeat(200_000), &long).unwrap_err();
}

#[test]
fn any_number_is_a_date_or_an_error() {
    let mut random = Random(2);
    for _ in 0..rounds(20_000) {
        let (year, month, day) = (random.extreme() as i16, random.extreme() as i8, random.extreme() as i8);
        let date = JalaliDate::new(year, month, day);
        assert_eq!(date.is_ok(), is_valid_date(year, month, day));
        assert_eq!(to_gregorian(year, month, day).is_ok(), date.is_ok());
        let _ = (to_jalali(year, month, day), days_in_month(year, month));
        let _ = JalaliDateTime::new(year, month, day, month, day, month);

        let (date, number) = (random.date(), random.extreme());
        for moved in [
            date.add_days(number),
            date.add_weeks(number),
            date.add_months(number),
            date.add_years(number),
            date.with_year(year),
            date.with_month(month),
            date.with_day(day),
            Period::month(year, month).to,
            Period::quarter(year, month).to,
            Period::year(year).from,
        ] {
            assert!(
                is_valid_date(moved.year(), moved.month(), moved.day()),
                "{date:?} {number}"
            );
        }

        let time = date.at(23, 59, 59).unwrap();
        let _ = (
            time.add_seconds(number),
            time.add_minutes(number),
            time.add_hours(number),
        );
        let _ = (time.add_days(number), time.add_months(number), time.add_years(number));
        let _ = JalaliDateTime::from_unix(number);
        let _ = time.clone() + SignedDuration::new(number, 0) - SignedDuration::MIN;
        assert!(!number_to_words(number, &Locale::ENGLISH).is_empty());
    }
}

#[test]
fn the_ends_of_time_have_every_unit() {
    for offset in [-93_599, 0, 12_600, 93_599] {
        let zone = TimeZone::fixed(Offset::from_seconds(offset).unwrap());
        for time in [Timestamp::MIN, Timestamp::MAX] {
            let time = moment(time, &zone);
            let _ = (time.start_of_minute(), time.end_of_minute(), time.start_of_hour());
            let _ = (time.end_of_hour(), time.start_of_day(), time.end_of_day());
            let _ = (time.start_of_week(), time.end_of_week(), time.start_of_year());
            let _ = (time.end_of_year(), time.format("c r U B e"), time.unix());
        }
        // A timestamp ends before the last day does.
        for date in [JalaliDate::MIN, JalaliDate::MAX.add_days(-3)] {
            assert_eq!(date.at_in(0, 0, 0, &zone).unwrap().date(), date);
            assert_eq!(
                date.at_in(23, 59, 59, &zone).unwrap().end_of_year().date().year(),
                date.year()
            );
        }
    }
}

#[test]
fn days_months_and_differences_agree() {
    let mut random = Random(3);
    let middle = |random: &mut Random| jalali!(400 / 1 / 1).add_days(random.range(0, 3_000_000));
    for _ in 0..rounds(20_000) {
        let (a, b, days) = (
            middle(&mut random),
            middle(&mut random),
            random.range(-100_000, 100_000),
        );
        assert_eq!(a.add_days(days).add_days(-days), a);
        assert_eq!(a.diff_in_days(a.add_days(days)), days);
        assert_eq!(a.add_days(a.diff_in_days(b)), b);
        assert_eq!(a.cmp(&b), 0.cmp(&a.diff_in_days(b)));
        assert_eq!(a.cmp(&b), a.gregorian().cmp(&b.gregorian()));
        assert_eq!(JalaliDate::from(a.gregorian()), a);
        assert_eq!(Weekday::from(a.gregorian().weekday()), a.weekday());

        // The difference is the most whole units that fit.
        let step = if b < a { -1 } else { 1 };
        let fits = |date: JalaliDate| if b < a { date >= b } else { date <= b };
        let (months, years) = (a.diff_in_months(b), a.diff_in_years(b));
        assert!(
            fits(a.add_months(months)) && !fits(a.add_months(months + step)),
            "{a:?} {b:?}"
        );
        assert!(
            fits(a.add_years(years)) && !fits(a.add_years(years + step)),
            "{a:?} {b:?}"
        );

        assert!(a.start_of_week() <= a && a <= a.end_of_week());
        assert_eq!(a.start_of_week().weekday(), Weekday::Saturday);
        assert_eq!(a.start_of_week().diff_in_days(a.end_of_week()), 6);
        assert_eq!(a.end_of_month().add_days(1), a.start_of_month().add_months(1));
        assert_eq!(a.end_of_quarter().add_days(1), a.start_of_quarter().add_months(3));
        assert_eq!(a.end_of_year().add_days(1), a.start_of_year().add_years(1));
        assert_eq!(a.start_of_year().add_days(i64::from(a.day_of_year()) - 1), a);
        assert!((1..=54).contains(&a.week_of_year()));
        assert!(a.is_birthday(a.add_years(random.range(-300, 300))));
    }
}

#[test]
fn periods_split_into_whole_months() {
    let mut random = Random(4);
    for _ in 0..rounds(200) {
        let from = random.recent();
        let period = Period::new(from, from.add_days(random.range(0, 900)));
        let months = period.months();
        assert_eq!(months.iter().map(|month| month.days()).sum::<i64>(), period.days());
        assert_eq!((months[0].from, months[months.len() - 1].to), (period.from, period.to));
        assert!(
            months
                .windows(2)
                .all(|pair| pair[0].to.add_days(1) == pair[1].from && pair[1].from.day() == 1)
        );
        assert!(Period::new(period.to.add_days(1), period.from).months().is_empty());
    }
}

/// A loop without an end would stop this process, so another one runs it.
#[test]
fn the_last_year_has_twelve_months() {
    if std::env::var_os("JALALI_LAST_YEAR").is_some() {
        assert_eq!(Period::year(9376).months().len(), 12);
        assert_eq!(Period::day(JalaliDate::MAX).months(), [Period::day(JalaliDate::MAX)]);
        assert_eq!(Period::year(9377).months().len(), 12);
        return;
    }

    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "the_last_year_has_twelve_months"])
        .env("JALALI_LAST_YEAR", "1")
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

#[test]
fn working_days_count_and_return() {
    let mut random = Random(5);
    for _ in 0..rounds(150) {
        let from = random.recent();
        let days = random.range(1, 30);
        let to = from.add_working_days(days);
        assert!(to.is_working_day() && to > from);
        assert_eq!(Period::new(from.add_days(1), to).working_days() as i64, days);
        if from.is_working_day() {
            assert_eq!(to.add_working_days(-days), from);
        }
    }
}

#[test]
fn text_in_a_lossless_layout_returns() {
    let mut random = Random(6);
    let zones = ["Asia/Tehran", "Asia/Kabul", "America/New_York", "UTC"].map(|name| TimeZone::get(name).unwrap());
    let locales = ["fa", "en", "fa_AF", "ar", "az", "haz", "ku", "ps"].map(Locale::new);
    for _ in 0..rounds(400) {
        let zone = &zones[random.next() as usize % zones.len()];
        // The offsets have whole minutes after 1330.
        let time = Timestamp::from_microsecond(random.range(-500_000_000_000_000, 4_000_000_000_000_000)).unwrap();
        let time = moment(time, zone);

        let mut parts = [
            "Y",
            random.pick(&["m", "n", "F", "%m", "%B"]),
            random.pick(&["d", "j", "%d", "l j"]),
            random.pick(&["H", "G", "A h", "g a"]),
            "i",
            "s",
            "u",
            random.pick(&["P", "O"]),
        ];
        for last in (1..parts.len()).rev() {
            parts.swap(last, random.next() as usize % (last + 1));
        }
        let mut layout = String::new();
        for part in parts {
            layout += part;
            layout += random.pick(&["/", " - ", " ", "، ", ".", "|", " سال ", "\\T", "_"]);
        }
        layout += ".";

        let locale = &locales[random.next() as usize % locales.len()];
        let text = time.format_in(locale, &layout);
        for text in [to_persian_digits(&text), to_arabic_digits(&text), text] {
            assert_eq!(
                JalaliDateTime::parse_format_in(&layout, &text, zone).as_ref(),
                Ok(&time),
                "{layout:?} {text:?}"
            );
        }

        let date = time.date();
        for text in [date.format_in(locale, "l، j F Y"), date.format_in(locale, "Y F d")] {
            assert_eq!(JalaliDate::parse(&text), Ok(date), "{text:?}");
        }
    }
}

#[test]
fn a_unit_has_its_moment_around_a_clock_change() {
    let from: Timestamp = "1946-01-01T00:00:00Z".parse().unwrap();
    let until: Timestamp = "2030-01-01T00:00:00Z".parse().unwrap();
    for name in ["Asia/Tehran", "America/New_York"] {
        let zone = TimeZone::get(name).unwrap();
        for change in zone.following(from).map(|change| change.timestamp()) {
            if change >= until {
                break;
            }
            for minutes in (-90..=90).step_by(15) {
                let time = moment(change + SignedDuration::new(minutes * 60 + 7, 5), &zone);
                for (start, end) in [
                    (time.start_of_minute(), time.end_of_minute()),
                    (time.start_of_hour(), time.end_of_hour()),
                    (time.start_of_day(), time.end_of_day()),
                    (time.start_of_week(), time.end_of_week()),
                    (time.start_of_month(), time.end_of_month()),
                ] {
                    assert!(start <= time && time <= end, "{time:?} {start:?} {end:?}");
                }
                for days in [-31, -1, 1, 365] {
                    assert_eq!(time.diff_in_days(&time.add_days(days)), days, "{time:?}");
                    assert_eq!(time.add_hours(days).add_hours(-days), time);
                }
            }
        }
    }
}

#[test]
fn an_hour_starts_on_its_own_hour() {
    // The clock moved by 30 minutes, or by 4 minutes and 16 seconds.
    for (name, time) in [
        ("Australia/Lord_Howe", "2026-10-03T15:45:00Z"),
        ("Asia/Tehran", "1935-06-12T20:38:16Z"),
    ] {
        let time = moment(time.parse().unwrap(), &TimeZone::get(name).unwrap());
        let start = time.start_of_hour();
        assert_eq!((start.date(), start.hour()), (time.date(), time.hour()), "{time:?}");
    }
}

#[test]
fn a_move_by_nothing_stays_in_a_repeated_hour() {
    // The second 23:30 of the night that the clock moved back.
    let time = at("1401-06-30 23:30:00+03:30");
    assert_eq!(time.format("H:i P"), "23:30 +03:30");
    assert_eq!(time.add_days(0), time);
    assert_eq!(time.add_months(0), time);
    assert_eq!(time.with_day(30), time);
}

#[test]
fn the_first_week_ends_on_friday() {
    assert_eq!(JalaliDate::MIN.weekday(), Weekday::Thursday);
    assert_eq!(JalaliDate::MIN.end_of_week(), jalali!(1 / 1 / 2));
}

#[test]
fn english_ordinals_return() {
    let first = jalali!(1405 / 1 / 1);
    for date in (0..31).map(|day| first.add_days(day)) {
        let text = date.format_in(&Locale::ENGLISH, "jS F Y");
        assert_eq!(JalaliDate::parse_format("jS F Y", &text), Ok(date), "{text}");
    }
}

#[test]
fn a_short_month_is_never_another_month() {
    let date = jalali!(1405 / 10 / 5);
    let text = date.format_in(&Locale::AZERBAIJANI, "j M Y");
    // An error is right too: another language has the same three letters for another month.
    if let Ok(read) = JalaliDate::parse_format("j M Y", &text) {
        assert_eq!(read, date, "{text}");
    }
}

#[test]
fn early_years_return_from_json() {
    for date in [JalaliDate::MIN, jalali!(999 / 12 / 29)] {
        let text = serde_json::to_string(&date).unwrap();
        assert_eq!(serde_json::from_str::<JalaliDate>(&text).ok(), Some(date), "{text}");
    }
}

#[test]
fn an_offset_with_seconds_returns() {
    // Tehran's local mean time, until 1314.
    let time = jalali!(1300 / 1 / 1).at(1, 0, 0).unwrap();
    assert_eq!(JalaliDateTime::parse(&time.format("c")), Ok(time));
}

#[test]
fn a_time_of_day_has_no_sign() {
    for text in ["+9:05", "-0:05", "9:+5"] {
        assert!(at("1405-10-05").with_time_string(text).is_err(), "{text}");
    }
}

#[test]
fn marks_that_set_the_direction_are_not_text() {
    for text in [
        "\u{200f}1405/10/05",
        "\u{202b}1405/10/05\u{202c}",
        "\u{2067}1405/10/05\u{2069}",
        "\u{61c}1405/10/05",
    ] {
        assert_eq!(JalaliDate::parse(text).ok(), Some(jalali!(1405 / 10 / 5)), "{text:?}");
    }
}

#[test]
fn threads_change_and_read_the_settings() {
    // Days that no other test reads.
    let (first, second) = (jalali!(1600 / 2 / 1), jalali!(1600 / 2 / 2));
    let locale = Locale::new("threads");
    thread::scope(|scope| {
        for number in 0..2 {
            let locale = &locale;
            scope.spawn(move || {
                for round in 0..rounds(300) {
                    // The iterator reads the holidays that the call replaces.
                    set_holidays([first, second].into_iter().map(|date| {
                        let _ = date.is_holiday();
                        (date, format!("{number} {round}"))
                    }));
                    let mut messages = (*Locale::PERSIAN.messages()).clone();
                    messages.months[1] = format!("ماه{number}");
                    register_locale(locale, messages);
                }
            });
            scope.spawn(move || {
                for _ in 0..rounds(300) {
                    let _ = (first.holiday(), holidays_known(1600), first.add_working_days(2));
                    let month = first.format_in(locale, "F");
                    assert!(["ماه0", "ماه1", "اردیبهشت"].contains(&&*month), "{month}");
                    JalaliDate::parse("5 دی 1405").unwrap();
                }
            });
        }
    });

    let panicked = catch_unwind(|| {
        set_holidays((0..2).map(|number| {
            assert!(number < 1, "the application's own mistake");
            (jalali!(1600 / 2 / 1), "")
        }));
    });
    assert!(panicked.is_err());
    assert!(first.is_holiday(), "the changes of before should stay");
    set_holidays::<String>([]);
    assert!(!first.is_holiday());
}

#[test]
fn types_have_the_traits_that_applications_need() {
    fn shared<T: Send + Sync + Unpin + Clone + Debug + 'static>() {}
    fn key<T: Copy + Hash + Eq>() {}
    shared::<JalaliDate>();
    shared::<JalaliDateTime>();
    shared::<Period>();
    shared::<Locale>();
    shared::<Weekday>();
    shared::<Holiday>();
    shared::<laravel_jalali::Error>();
    shared::<jrule::Check>();
    key::<JalaliDate>();
    key::<Weekday>();
    key::<Period>();

    // Equal moments have equal hashes in any time zone.
    let time = at("1405-10-05 14:30");
    let set = HashSet::from([time.clone(), time.with_time_zone(TimeZone::UTC)]);
    assert_eq!(set.len(), 1);
}

fn application() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(JalaliServiceProvider);
        })
        .create()
}

async fn passes(rule: jrule::Check, on: &serde_json::Value, other: &str) -> bool {
    let input = json!({"on": on, "other": other});
    match Rules::new()
        .field("on", [Rule::custom(rule)])
        .validate(input.as_object().unwrap())
        .await
    {
        Ok(()) => true,
        Err(ValidationError::Invalid(_)) => false,
        Err(ValidationError::Failed(error)) => panic!("the check didn't run: {error}"),
    }
}

#[laravel::test(app = application)]
async fn rules_agree_with_the_dates(_app: Application) {
    let mut random = Random(7);
    for _ in 0..rounds(60) {
        let (a, b) = (random.recent(), random.recent());
        let b = if random.next().is_multiple_of(4) { a } else { b };
        let on = json!(to_persian_digits(&a.format("Y/m/d")));
        let other = b.format("j F Y");
        for (rule, expected) in [
            (jrule::after("other"), a > b),
            (jrule::after_or_equal("other"), a >= b),
            (jrule::before(b), a < b),
            (jrule::before_or_equal(b.gregorian()), a <= b),
            (jrule::equal("other"), a == b),
            (jrule::not_equal(b.start_of_day()), a != b),
            (jrule::between(b, b.add_days(9000)), a >= b && a <= b.add_days(9000)),
            (jrule::working_day(), a.is_working_day()),
            (jrule::min_age(20), a.age() >= 20),
            (jrule::max_age(20), !a.is_future() && a.age() <= 20),
            (jrule::date(), true),
            (jrule::datetime(), false),
        ] {
            assert_eq!(passes(rule.clone(), &on, &other).await, expected, "{a} {b} {rule:?}");
        }
    }

    for _ in 0..rounds(150) {
        let (text, other) = (random.text(PIECES, 6), random.text(PIECES, 6));
        // Laravel skips the rules of a blank field, such as one with only a NUL.
        if !text.contains(char::is_alphanumeric) {
            continue;
        }
        let on = json!(text);
        let is_date = text.parse::<JalaliDate>().is_ok();
        assert_eq!(passes(jrule::date(), &on, &other).await, is_date, "{text:?}");
        assert_eq!(
            passes(jrule::equal("other"), &on, &text).await,
            text.parse::<JalaliDateTime>().is_ok(),
            "{text:?}"
        );
        passes(jrule::between("other", civil::date(2026, 3, 21)), &on, &other).await;
    }
    for value in [json!(14_051_005), json!(true), json!(["1405/10/05"]), json!({"a": 1})] {
        assert!(!passes(jrule::date(), &value, "").await, "{value}");
    }
}

#[test]
fn people_write_dates_in_many_ways() {
    let date = jalali!(1405 / 8 / 10);
    for text in [
        "10 ابان 1405",
        "10 آبان ماه 1405",
        "۱۰ آبان‌ماه ۱۴۰۵",
        "1405 آبان 10",
        "يك شنبه 10 آبان 1405",
    ] {
        assert_eq!(JalaliDate::parse(text), Ok(date), "{text}");
    }
    for text in ["پنجشنبه 10 دی 1405", "پنج‌شنبه 10 دی 1405", "پنج شنبه، 10 دی 1405"] {
        assert_eq!(JalaliDate::parse(text), Ok(jalali!(1405 / 10 / 10)), "{text}");
    }
}

#[test]
fn an_offset_ends_with_a_digit() {
    for text in [
        "1405-10-05 14:30:00+03:30:",
        "1405-10-05 14:30:00+0330:",
        "1405-10-05 14:30:00+03:",
    ] {
        assert!(JalaliDateTime::parse(text).is_err(), "{text}");
    }
    assert_eq!(
        JalaliDateTime::parse_format("Y-m-d P: H:i", "1405-10-05 +03:30: 14:30"),
        JalaliDateTime::parse("1405-10-05 14:30:00+03:30")
    );
}

#[test]
fn a_date_without_a_time_is_at_midnight() {
    // The clock skipped midnight, so the day started at what was 24:00 of the day before.
    let date = jalali!(1401 / 1 / 2);
    assert_eq!(date.format("H:i P"), "00:00 +03:30");
    assert_eq!(JalaliDateTime::parse(&date.format("c")), Ok(date.start_of_day()));
}

#[test]
fn the_calendar_ends_with_the_gregorian_year_9999() {
    let last = JalaliDate::from(civil::Date::MAX);
    assert_eq!((last, last.gregorian()), (JalaliDate::MAX, civil::Date::MAX));
    assert_eq!(last.format("Y-m-d"), "9378-10-10");
    assert_eq!(last.start_of_month().end_of_month(), last);
    assert_eq!(last.start_of_year().end_of_year(), last);
    assert_eq!(last.with_day(31), last);
    assert!(!is_valid_date(9378, 10, 11) && !is_valid_date(9378, 11, 1));
    assert!(to_jalali(622, 3, 20).is_err());
    assert_eq!(to_jalali(622, 3, 21), Ok((1, 1, 1)));
}
