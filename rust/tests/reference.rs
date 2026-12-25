//! Compares the package with what a PHP implementation answers, which tools/reference/record.php of
//! the repository wrote to testdata/reference.json.

use laravel_jalali::{JalaliDate, JalaliDateTime, is_leap_year};
use serde::Deserialize;

#[derive(Deserialize)]
struct Reference {
    layout: String,
    years: Vec<(i16, String, bool)>,
    samples: Vec<Sample>,
    parse: Vec<(String, String, Option<String>)>,
}

#[derive(Deserialize)]
struct Sample {
    timestamp: i64,
    format: String,
    word: String,
    add_months: (i64, String),
    add_days: (i64, String),
    start_of: [String; 7],
    end_of: [String; 7],
    other: i64,
    diff: [i64; 5],
    weekend: bool,
}

fn recorded() -> Reference {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../testdata/reference.json");

    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn show(time: &JalaliDateTime) -> String {
    time.format("Y-m-d H:i:s")
}

#[test]
fn years_match_the_reference() {
    for (year, first_day, leap) in recorded().years {
        let first = JalaliDate::constant(year, 1, 1).gregorian();

        assert_eq!(format!("{}-{}-{}", first.year(), first.month(), first.day()), first_day);
        assert_eq!(is_leap_year(year), leap, "{year}");
    }
}

#[test]
fn samples_match_the_reference() {
    let recorded = recorded();

    for sample in recorded.samples {
        let at = JalaliDateTime::from_unix(sample.timestamp).unwrap();
        let name = sample.timestamp;

        assert_eq!(at.format(&recorded.layout), sample.format, "{name}");
        assert_eq!(at.format_word("l j F Y"), sample.word, "{name}");
        assert_eq!(show(&at.add_months(sample.add_months.0)), sample.add_months.1, "{name}");
        assert_eq!(show(&at.add_days(sample.add_days.0)), sample.add_days.1, "{name}");
        assert_eq!(
            [
                at.start_of_minute(),
                at.start_of_hour(),
                at.start_of_day(),
                at.start_of_week(),
                at.start_of_month(),
                at.start_of_quarter(),
                at.start_of_year(),
            ]
            .each_ref()
            .map(show),
            sample.start_of,
            "{name}"
        );
        assert_eq!(
            [
                at.end_of_minute(),
                at.end_of_hour(),
                at.end_of_day(),
                at.end_of_week(),
                at.end_of_month(),
                at.end_of_quarter(),
                at.end_of_year(),
            ]
            .each_ref()
            .map(show),
            sample.end_of,
            "{name}"
        );

        let other = JalaliDateTime::from_unix(sample.other).unwrap();
        assert_eq!(
            [
                at.diff_in_days(&other),
                at.diff_in_weeks(&other),
                at.diff_in_hours(&other),
                at.diff_in_minutes(&other),
                at.diff_in_seconds(&other),
            ]
            .map(i64::abs),
            sample.diff,
            "{name}"
        );
        assert_eq!(at.is_weekend(), sample.weekend, "{name}");
    }
}

#[test]
fn parse_format_matches_the_reference() {
    for (layout, text, expected) in recorded().parse {
        // The reference can't read a month's name with F.
        let expected = if text == "5 دی 1405" {
            Some("1405-10-05 00:00:00".to_owned())
        } else {
            expected
        };
        let parsed = JalaliDateTime::parse_format(&layout, &text).ok();

        assert_eq!(parsed.as_ref().map(show), expected, "{layout} {text}");
    }
}

#[test]
fn every_day_converts_both_ways() {
    let mut date = JalaliDate::MIN;
    let mut gregorian = date.gregorian();
    while date < JalaliDate::MAX {
        let next = date.add_days(1);
        assert!(next.day() == 1 || next.day() == date.day() + 1, "{next:?}");
        assert!(next > date && date.diff_in_days(next) == 1, "{next:?}");
        gregorian = gregorian.tomorrow().unwrap();
        assert_eq!(JalaliDate::from(gregorian), next);
        assert_eq!(next.gregorian(), gregorian);
        date = next;
    }
}
