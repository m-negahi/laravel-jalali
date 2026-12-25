//! Leap years and the years around them.

use laravel_jalali::{JalaliDate, JalaliDateTime, Period, Weekday, days_in_month, days_in_year, is_leap_year};
use laravel_jalali::{is_valid_date, to_gregorian, to_jalali, to_persian_digits};

/// The leap years from 1300 to 1450.
const LEAP_YEARS: [i16; 37] = [
    1300, 1304, 1309, 1313, 1317, 1321, 1325, 1329, 1333, 1337, 1342, 1346, 1350, 1354, 1358, 1362, 1366, 1370, 1375,
    1379, 1383, 1387, 1391, 1395, 1399, 1403, 1408, 1412, 1416, 1420, 1424, 1428, 1432, 1436, 1441, 1445, 1449,
];

fn date(year: i16, month: i8, day: i8) -> JalaliDate {
    JalaliDate::constant(year, month, day)
}

#[test]
fn leap_years() {
    for year in 1300..=1450 {
        let leap = LEAP_YEARS.contains(&year);
        let (days, last) = if leap { (366, 30) } else { (365, 29) };

        assert_eq!(is_leap_year(year), leap, "{year}");
        assert_eq!(days_in_year(year), days, "{year}");
        assert_eq!(days_in_month(year, 12), last, "{year}");
        assert_eq!(is_valid_date(year, 12, 30), leap, "{year}");
        assert_eq!(Period::year(year).days(), i64::from(days), "{year}");
        assert_eq!(Period::month(year, 12).days(), i64::from(last), "{year}");
        assert_eq!(Period::quarter(year, 4).days(), 60 + i64::from(last), "{year}");

        let end = date(year, 1, 1).end_of_year();
        assert_eq!(end, date(year, 12, last));
        assert_eq!(end.day_of_year(), days);
        assert_eq!(end.add_days(1), date(year + 1, 1, 1));
        assert_eq!(date(year + 1, 1, 1).add_days(-1), end);
        assert_eq!(end.format("L t z"), if leap { "1 30 366" } else { "0 29 365" });

        // Every way in accepts 30 Esfand in a leap year only.
        let text = format!("{year}-12-30");
        for (what, accepted) in [
            ("new", JalaliDate::new(year, 12, 30).is_ok()),
            ("to_gregorian", to_gregorian(year, 12, 30).is_ok()),
            ("date", JalaliDate::parse(&text).is_ok()),
            (
                "digits",
                JalaliDateTime::parse(&to_persian_digits(&text.replace('-', "/"))).is_ok(),
            ),
            ("parse_format", JalaliDateTime::parse_format("Y-m-d", &text).is_ok()),
            (
                "json",
                serde_json::from_value::<JalaliDate>(text.clone().into()).is_ok(),
            ),
        ] {
            assert_eq!(accepted, leap, "{what} {text}");
        }
    }
}

#[test]
fn years_match_icu() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../testdata/nowruz.csv");

    for line in std::fs::read_to_string(path).unwrap().lines() {
        let mut fields = line.split(',');
        let year = fields.next().unwrap().parse().unwrap();

        assert_eq!(date(year, 1, 1).gregorian().to_string(), fields.next().unwrap());
        assert_eq!(days_in_year(year).to_string(), fields.next().unwrap(), "{year}");
    }
}

#[test]
fn the_last_day_of_a_leap_year() {
    for year in LEAP_YEARS {
        let last = date(year, 12, 30);

        assert_eq!(last.add_years(1), date(year + 1, 12, 29));
        assert_eq!(last.add_years(-1), date(year - 1, 12, 29));
        assert_eq!(last.add_months(12), date(year + 1, 12, 29));
        assert_eq!(last.add_months(1), date(year + 1, 1, 30));
        assert_eq!(last.add_months(-6), date(year, 6, 30));
        assert_eq!(last.with_year(year + 1), date(year + 1, 12, 29));
        assert_eq!(last.diff_in_years(date(year + 1, 12, 28)), 0);
        assert_eq!(last.diff_in_years(date(year + 1, 12, 29)), 1);
        assert_eq!(last.diff_in_days(date(year + 1, 12, 29)), 365);
        assert_eq!(date(year, 1, 1).diff_in_days(date(year + 1, 1, 1)), 366);
        assert_eq!(
            last.at(23, 59, 59).unwrap().add_seconds(1),
            date(year + 1, 1, 1).start_of_day()
        );
        assert_eq!(
            last.at(12, 30, 0).unwrap().add_years(1).format("Y-m-d H:i"),
            format!("{}-12-29 12:30", year + 1)
        );
    }

    // The next leap year is 5 years later once in each cycle.
    assert_eq!(date(1399, 12, 30).add_years(4), date(1403, 12, 30));
    assert_eq!(date(1403, 12, 30).add_years(4), date(1407, 12, 29));
    assert_eq!(date(1403, 12, 30).add_years(5), date(1408, 12, 30));
}

#[test]
fn every_month_of_every_year() {
    for year in 1..=9376 {
        let mut total = 0;
        for month in 1..=12 {
            let days = days_in_month(year, month);
            total += i16::from(days);
            let first = date(year, month, 1);
            let last = first.end_of_month();

            assert_eq!(last, date(year, month, days));
            assert_eq!(last.add_days(1), first.add_months(1));
            assert_eq!(last.start_of_month(), first);
            assert!(!is_valid_date(year, month, days + 1) && !is_valid_date(year, month, 0));
            let gregorian = last.gregorian();
            assert_eq!(
                to_jalali(gregorian.year(), gregorian.month(), gregorian.day()).unwrap(),
                (year, month, days)
            );
        }
        assert_eq!(total, days_in_year(year));
    }
}

/// Counting one day or month at a time gives what the arithmetic gives.
#[test]
fn arithmetic_across_a_cycle() {
    let mut day = date(1396, 1, 1);
    let mut week = 1;
    while day.year() < 1430 {
        if day.day_of_year() == 1 {
            week = 1;
        } else if day.weekday() == Weekday::Saturday {
            week += 1;
        }
        assert_eq!(day.week_of_year(), week, "{day}");

        let saturday = day.start_of_week();
        assert_eq!(saturday.weekday(), Weekday::Saturday, "{day}");
        assert!((0..7).contains(&saturday.diff_in_days(day)), "{day}");
        assert_eq!(saturday.add_days(6), day.end_of_week(), "{day}");
        assert_eq!(
            i64::from(day.gregorian().weekday().to_sunday_zero_offset() + 1) % 7,
            saturday.diff_in_days(day),
            "{day}"
        );

        let (mut year, mut month) = (day.year(), day.month());
        for months in 0..=60 {
            let later = day.add_months(months);
            assert_eq!(later, date(year, month, day.day().min(days_in_month(year, month))));
            assert_eq!(day.diff_in_months(later), months, "{day} {later}");
            assert_eq!(day.diff_in_years(later), months / 12, "{day} {later}");
            if months > 0 {
                assert_eq!(day.diff_in_months(later.add_days(-1)), months - 1, "{day} {later}");
            }
            month += 1;
            if month > 12 {
                (year, month) = (year + 1, 1);
            }
        }
        day = day.add_days(1);
    }
}

#[test]
fn every_hour_of_a_leap_year_and_the_next() {
    let first = date(1403, 1, 1);
    let mut moment = first.start_of_day();
    for hour in 0..(366 + 365) * 24 {
        assert_eq!(moment.date(), first.add_days(hour / 24));
        assert_eq!(i64::from(moment.hour()), hour % 24);
        assert_eq!(JalaliDateTime::parse(&moment.to_string()).unwrap(), moment);
        moment = moment.add_hours(1);
    }
    assert_eq!(moment.to_string(), "1405-01-01 00:00:00");
}
