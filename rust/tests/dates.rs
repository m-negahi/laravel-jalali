use laravel::time::civil;
use laravel::time::tz::TimeZone;
use laravel::time::{Timestamp, ToSpan};
use laravel_jalali::{
    JalaliDate, JalaliDateTime, Locale, Period, ToJalali, as_jalali, number_to_words, register_locale,
    to_arabic_digits, to_gregorian, to_jalali, to_latin_digits, to_persian_digits,
};
use serde::{Deserialize, Serialize};

const fn date(year: i16, month: i8, day: i8) -> JalaliDate {
    JalaliDate::constant(year, month, day)
}

fn at(text: &str) -> JalaliDateTime {
    text.parse().unwrap()
}

fn utc(text: &str) -> Timestamp {
    text.parse().unwrap()
}

#[test]
fn dates_convert_between_the_calendars() {
    assert_eq!(date(1405, 10, 5).gregorian(), civil::date(2026, 12, 26));
    assert_eq!(civil::date(2025, 3, 20).to_jalali(), date(1403, 12, 30));
    assert_eq!(to_gregorian(1405, 10, 5).unwrap(), (2026, 12, 26));
    assert_eq!(to_jalali(2026, 12, 26).unwrap(), (1405, 10, 5));
    to_gregorian(1404, 12, 30).unwrap_err();
    to_jalali(2026, 2, 30).unwrap_err();
    JalaliDate::new(1404, 12, 30).unwrap_err();

    // 21:00 UTC is already the next day in Tehran.
    let evening = utc("2026-12-25T21:00:00Z");
    assert_eq!(evening.to_jalali().date(), date(1405, 10, 5));
    assert_eq!(
        JalaliDateTime::from_zoned(evening.to_zoned_datetime(TimeZone::UTC)).date(),
        date(1405, 10, 4)
    );
    assert_eq!(Some(evening).to_jalali().unwrap().to_string(), "1405-10-05 00:30:00");
}

#[test]
fn arithmetic_stops_at_the_calendars_ends() {
    assert_eq!(JalaliDate::MIN.add_days(-1), JalaliDate::MIN);
    assert_eq!(JalaliDate::MAX.add_days(i64::MAX), JalaliDate::MAX);
    assert_eq!(JalaliDate::MAX.add_months(1), JalaliDate::MAX);
    assert_eq!(JalaliDate::MIN.add_years(i64::MIN), JalaliDate::MIN);
    assert_eq!(JalaliDate::from(civil::Date::MIN), JalaliDate::MIN);
    assert_eq!(JalaliDate::from(civil::Date::MAX), JalaliDate::MAX);
    assert_eq!(Timestamp::MIN.to_jalali().date(), JalaliDate::MIN);
    assert_eq!(JalaliDate::MAX.end_of_day().date(), JalaliDate::MAX);
}

#[test]
fn months_and_years_stop_at_the_end_of_a_shorter_month() {
    assert_eq!(date(1405, 6, 31).add_months(1), date(1405, 7, 30));
    assert_eq!(date(1405, 6, 31).with_month(7), date(1405, 7, 30));
    assert_eq!(date(1403, 12, 30).add_years(1), date(1404, 12, 29));
    assert_eq!(date(1405, 1, 31).add_months(-1), date(1404, 12, 29));
    assert_eq!(date(1405, 1, 15).add_months(-25), date(1402, 12, 15));

    // The fraction of a second stays.
    let moment = utc("2026-01-01T10:00:00.123456Z").to_jalali();
    assert_eq!(moment.add_months(1).format("u"), "123456");
}

#[test]
fn midnights_that_the_clock_skips_or_repeats() {
    let skipped = date(1401, 1, 2);
    assert_eq!(skipped.start_of_day().format("Y-m-d H:i P"), "1401-01-02 01:00 +04:30");
    assert_eq!(
        skipped.add_days(-1).end_of_day().format("Y-m-d H:i:s P"),
        "1401-01-01 23:59:59 +03:30"
    );
    assert_eq!(at("1401-01-01 00:00").add_days(1).date(), skipped);
    assert_eq!(at("1401-01-01 12:00").diff_in_days(&at("1401-01-03 12:00")), 2);

    let repeated = date(1401, 6, 30);
    assert_eq!(repeated.at(23, 30, 0).unwrap().format("H:i P"), "23:30 +04:30");
    assert_eq!(
        repeated.end_of_day().format("Y-m-d H:i:s P"),
        "1401-06-30 23:59:59 +03:30"
    );
}

#[test]
fn differences_count_whole_units() {
    let from = date(1405, 7, 30);
    assert_eq!(from.diff_in_months(date(1405, 8, 1)), 0);
    assert_eq!(from.diff_in_months(date(1405, 8, 30)), 1);
    assert_eq!(from.diff_in_months(date(1405, 7, 1)), 0);
    assert_eq!(from.diff_in_months(date(1405, 6, 30)), -1);
    assert_eq!(from.diff_in_years(date(1407, 7, 29)), 1);
    assert_eq!(from.diff_in_days(date(1405, 7, 28)), -2);
    assert_eq!(at("1405-10-05 14:00").diff_in_days(&at("1405-10-07 13:59")), 1);
    assert_eq!(at("1405-10-05 14:00").diff_in_months(&at("1405-11-05 13:59")), 0);
}

#[test]
fn layouts() {
    let moment = at("1405-10-05 14:30:09");
    for (layout, expected) in [
        ("Y/m/d H:i", "1405/10/05 14:30"),
        ("l j F Y", "شنبه 5 دی 1405"),
        (r"\Y Y", "Y 1405"),
        ("%d %B %Y", "05 دی 1405"),
        ("%H:%M %z 100%", "14:30 +0330 100%"),
        ("c", "1405-10-05T14:30:09+03:30"),
        ("r", "ش، 5 دی 1405 14:30:09 +03:30"),
        ("g:i a", "2:30 ب ظ"),
        ("j F سال Y، ساعت H:i", "5 دی سال 1405، ساعت 14:30"),
        ("e", "Asia/Tehran"),
    ] {
        assert_eq!(moment.format(layout), expected);
    }

    let english = &Locale::ENGLISH;
    assert_eq!(
        moment.format_in(english, "l jS F Y g:i a"),
        "Saturday 5th Dey 1405 2:30 pm"
    );
    assert_eq!(moment.format_in(english, "D, M j"), "Sat, Dey 5");
    assert_eq!(moment.format_in(&Locale::DARI, "j F"), "5 جدی");
    assert_eq!(moment.format_word("l jS F Y"), "شنبه پنجم دی یک هزار و چهارصد و پنج");
    assert_eq!(date(1405, 3, 3).format_word("jS F"), "سوم خرداد");
    assert_eq!(date(1405, 3, 30).format_word("jS F"), "سی‌ام خرداد");
    assert_eq!(moment.with_day(21).format_word_in(english, "jS F"), "twenty-first Dey");
    assert_eq!(moment.with_day(23).format_in(english, "jS"), "23rd");
    assert_eq!(moment.with_day(13).format_in(english, "jS"), "13th");
    assert_eq!(moment.format_gregorian("%Y-%m-%d %H:%M:%S"), "2026-12-26 14:30:09");
    assert_eq!(moment.weekday().to_string(), "شنبه");
}

#[test]
fn numbers_in_words() {
    assert_eq!(number_to_words(0, &Locale::PERSIAN), "صفر");
    assert_eq!(
        number_to_words(12_500_000, &Locale::PERSIAN),
        "دوازده میلیون و پانصد هزار"
    );
    assert_eq!(
        number_to_words(-1_000_021, &Locale::ENGLISH),
        "minus one million twenty-one"
    );
    assert!(number_to_words(i64::MIN, &Locale::ENGLISH).starts_with("minus nine quintillion"));
}

#[test]
fn text_that_parses() {
    for (text, expected) in [
        ("1405-10-05", "1405-10-05 00:00:00"),
        ("1405/10/5 9:05", "1405-10-05 09:05:00"),
        ("۱۴۰۵/۱۰/۰۵ ۱۴:۳۰:۰۹", "1405-10-05 14:30:09"),
        ("١٤٠٥.١٠.٠٥", "1405-10-05 00:00:00"),
        ("1405-10-05T14:30:00+03:30", "1405-10-05 14:30:00"),
        ("1405-10-05T11:00:00Z", "1405-10-05 14:30:00"),
        ("5 دی 1405", "1405-10-05 00:00:00"),
        ("شنبه، ۵ دي ۱۴۰۵ - ۱۴:۳۰", "1405-10-05 14:30:00"),
        ("یکشنبه 6 دی 1405", "1405-10-06 00:00:00"),
        ("سه‌شنبه 8 دی 1405", "1405-10-08 00:00:00"),
        ("1405 دی 5", "1405-10-05 00:00:00"),
        ("5 Dey 1405", "1405-10-05 00:00:00"),
        ("5 جدی 1405", "1405-10-05 00:00:00"),
    ] {
        assert_eq!(at(text).to_string(), expected, "{text}");
    }
}

#[test]
fn text_that_does_not_parse() {
    for text in [
        "",
        "abc",
        "1405",
        "1405-10",
        "1405-13-01",
        "1404-12-30",
        "1405-07-31",
        "1405/10-05",
        "1405-10-05 25:00",
        "1405-10-05 14",
        "1405-10-05 14:3",
        "1405-10-05x",
        "1405-10-0514:30",
        "05-10-1405",
        // A Gregorian date, as a browser's date input sends.
        "2026-12-26",
    ] {
        assert!(JalaliDateTime::parse(text).is_err(), "{text}");
    }
}

#[test]
fn text_in_a_layout() {
    for (layout, text, expected) in [
        ("d/m/Y", "05/10/1405", Some("1405-10-05 00:00:00")),
        ("y/m/d", "05/10/05", Some("1405-10-05 00:00:00")),
        ("y/m/d", "70/05/12", Some("1370-05-12 00:00:00")),
        ("Y/m", "1405/10", Some("1405-10-01 00:00:00")),
        ("Ymd", "14051005", Some("1405-10-05 00:00:00")),
        ("l j F Y", "شنبه ۵ دی ۱۴۰۵", Some("1405-10-05 00:00:00")),
        ("j M Y", "5 مهر 1405", Some("1405-07-05 00:00:00")),
        ("g:i a Y/m/d", "12:05 ق ظ 1405/10/05", Some("1405-10-05 00:05:00")),
        (
            "Y/m/d h:i A",
            "1405/10/05 02:05 بعد از ظهر",
            Some("1405-10-05 14:05:00"),
        ),
        ("%Y-%m-%d", "1405-10-05", Some("1405-10-05 00:00:00")),
        ("c", "1405-10-05T14:30:00+03:30", None),
        ("H:i", "14:30", None),
        ("Y/m/d g:i", "1405/10/05 2:30", None),
        ("Y/m/d g:i a", "1405/10/05 14:30 pm", None),
        ("Y-m-d", "2026-12-26", None),
    ] {
        let parsed = JalaliDateTime::parse_format(layout, text).ok();
        assert_eq!(parsed.map(|time| time.to_string()).as_deref(), expected, "{text}");
    }
}

#[test]
fn a_time_of_day_as_text() {
    let moment = at("1405-10-05 14:30");
    assert_eq!(
        moment.with_time_string("۹:۰۵").unwrap().to_string(),
        "1405-10-05 09:05:00"
    );
    for text in ["", "25", "9:60", "1:2:3:4", "x"] {
        assert!(moment.with_time_string(text).is_err(), "{text}");
    }
}

#[test]
fn digits() {
    assert_eq!(to_persian_digits("1405/١٠"), "۱۴۰۵/۱۰");
    assert_eq!(to_arabic_digits("1405"), "١٤٠٥");
    assert_eq!(to_latin_digits("۱۴۰۵/١٠/5"), "1405/10/5");
}

#[test]
fn json_holds_jalali_dates() {
    #[derive(Debug, Serialize, Deserialize)]
    struct Form {
        on: Option<JalaliDate>,
        at: JalaliDateTime,
        #[serde(with = "as_jalali")]
        sent_at: Option<Timestamp>,
        #[serde(with = "as_jalali")]
        due_on: civil::Date,
    }

    let form: Form = serde_json::from_str(
        r#"{"on": "۱۳۷۰/۰۵/۱۲", "at": "1405/10/05 14:30", "sent_at": "1405/10/05", "due_on": "1405/01/01"}"#,
    )
    .unwrap();
    assert_eq!(form.on, Some(date(1370, 5, 12)));
    assert_eq!(form.sent_at, Some(utc("2026-12-25T20:30:00Z")));
    assert_eq!(form.due_on, civil::date(2026, 3, 21));
    assert_eq!(
        serde_json::to_string(&form).unwrap(),
        r#"{"on":"1370-05-12","at":"1405-10-05 14:30:00","sent_at":"1405-10-05 00:00:00","due_on":"1405-01-01"}"#
    );

    serde_json::from_str::<JalaliDate>(r#""1404-12-30""#).unwrap_err();
    // The text's escapes aren't borrowed from the input.
    assert_eq!(
        serde_json::from_str::<JalaliDate>(r#""1405\/01\/01""#).unwrap(),
        date(1405, 1, 1)
    );
}

#[test]
fn periods() {
    let mehr = Period::month(1405, 7);
    assert_eq!(mehr.start(), utc("2026-09-22T20:30:00Z"));
    assert_eq!(mehr.until(), utc("2026-10-22T20:30:00Z"));
    assert_eq!(mehr.days(), 30);
    assert_eq!(Period::month(1405, 13).from, date(1406, 1, 1));
    assert_eq!(Period::quarter(1403, 4).to, date(1403, 12, 30));
    assert_eq!(Period::week(date(1405, 10, 7)).from, date(1405, 10, 5));
    assert_eq!(Period::year(1405).months().len(), 12);
    assert_eq!(
        Period::new(date(1405, 6, 20), date(1405, 7, 5)).months(),
        [
            Period::new(date(1405, 6, 20), date(1405, 6, 31)),
            Period::new(date(1405, 7, 1), date(1405, 7, 5)),
        ]
    );
}

#[test]
fn differences_for_humans() {
    let now = at("1405-10-05 14:00");
    for (text, expected) in [
        ("1405-10-05 14:00:00", "الان"),
        ("1405-10-05 13:59:30", "30 ثانیه قبل"),
        ("1405-10-05 12:20", "1 ساعت قبل"),
        ("1405-10-06 14:00", "1 روز بعد"),
        ("1405-08-20 14:00", "1 ماه قبل"),
        ("1380-10-05 14:00", "25 سال قبل"),
    ] {
        assert_eq!(at(text).diff_for_humans(&now), expected);
    }

    let (past, future) = (at("1405-10-02 14:00"), at("1405-11-05 14:00"));
    assert_eq!(past.diff_for_humans_in(&Locale::ENGLISH, &now), "3 days ago");
    assert_eq!(future.diff_for_humans_in(&Locale::ENGLISH, &now), "in 1 month");
    assert_eq!(past.diff_for_humans_in(&Locale::ARABIC, &now), "قبل 3 يوم");
}

#[test]
fn moments_compare_by_their_instant() {
    let moment = at("1405-10-05 14:30");
    assert_eq!(moment, moment.with_time_zone(TimeZone::UTC));
    assert_eq!(moment.with_time_zone(TimeZone::UTC).format("H:i"), "11:00");
    assert!(moment > utc("2026-12-26T10:59:59Z"));
    let (before, after) = (moment.add_hours(-1), moment.add_minutes(90));
    assert_eq!(moment.closest(&after, &before), &before);
    assert_eq!(moment.farthest(&after, &before), &after);
    assert!(moment.is_between(&after, &before));
    assert!(moment.is_same_as("Y-m", &at("1405-10-30")));
    assert_eq!(moment.timestamp(), utc("2026-12-26T11:00:00Z"));
    assert_eq!(moment.gregorian() - 1.hour(), before.gregorian().clone());
}

#[test]
fn an_application_adds_a_language() {
    let gilaki = Locale::new("glk");
    let mut messages = (*Locale::PERSIAN.messages()).clone();
    messages.months[9] = "تیر ما".to_owned();
    register_locale(&gilaki, messages);

    assert_eq!(date(1405, 10, 5).format_in(&gilaki, "j F"), "5 تیر ما");
    assert_eq!(date(1405, 10, 5).format_in(&Locale::new("xx"), "j F"), "5 دی");
}
