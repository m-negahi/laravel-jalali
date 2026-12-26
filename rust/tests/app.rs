use laravel::Application;
use laravel::model::{create, model, update};
use laravel::prelude::*;
use laravel::testing::MakesHttpRequests;
use laravel::time::{Timestamp, civil};
use laravel::validation::{Rule, Rules, ValidationError};
use laravel::view::View;
use laravel_jalali::{JalaliDate, JalaliDateTime, JalaliServiceProvider, Locale, Period, count_by_month, jrule};
use serde_json::json;

laravel::db::migrations!(fn migrations = "tests/migrations");

#[model]
pub struct Booking {
    pub id: i64,
    pub starts_on: JalaliDate,
    pub ends_on: Option<JalaliDate>,
    pub paid_at: JalaliDateTime,
    pub sent_at: Option<JalaliDateTime>,
    #[serde(with = "laravel_jalali::as_jalali")]
    pub created_at: Timestamp,
    pub updated_at: JalaliDateTime,
}

/// The same rows with Laravel's own types.
#[model(table = "bookings")]
pub struct Raw {
    pub id: i64,
    pub starts_on: civil::Date,
    pub paid_at: Timestamp,
}

#[laravel::input(fills = Booking)]
#[validate(anyone)]
pub struct StoreBooking {
    #[validate(
        required,
        jrule::today_or_after(),
        invalid = "The :attribute field must be a valid Jalali date."
    )]
    starts_on: JalaliDate,
    #[validate(
        jrule::after_or_equal("starts_on"),
        invalid = "The :attribute field must be a valid Jalali date."
    )]
    ends_on: Option<JalaliDate>,
    #[validate(required, invalid = "The :attribute field must be a valid Jalali date and time.")]
    paid_at: JalaliDateTime,
}

async fn store(Valid(input): Valid<StoreBooking>) -> laravel::Result<Json<Booking>> {
    Ok(Json(create!(Booking { ..input }).await?))
}

async fn show(booking: Booking) -> View {
    view(
        "booking",
        data! {
            on => booking.starts_on,
            gregorian => booking.starts_on.gregorian(),
            ends_on => booking.ends_on,
            created_at => booking.created_at,
            zoned => booking.created_at.to_zoned_datetime(laravel::time::tz::TimeZone::UTC),
        },
    )
}

fn sqlite() -> Application {
    application("sqlite::memory:")
}

fn application(url: &str) -> Application {
    Application::configure()
        .for_testing(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/app"))
        .with_envs([("DATABASE_URL", url), ("APP_LOCALE", "fa")])
        .with_providers(|providers| {
            providers.add(JalaliServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.post("/bookings", store);
                route.get("/bookings/{booking}", show);
            });
        })
        .with_migrations(migrations())
        .refresh_database()
        .create()
}

fn date(year: i16, month: i8, day: i8) -> JalaliDate {
    JalaliDate::constant(year, month, day)
}

fn at(text: &str) -> JalaliDateTime {
    text.parse().unwrap()
}

/// Defines a test for SQLite, and for the databases in `JALALI_TEST_POSTGRES_URL` and
/// `JALALI_TEST_MYSQL_URL` when they are set.
macro_rules! each_database {
    ($name:ident) => {
        mod $name {
            use super::*;

            #[laravel::test(app = super::sqlite)]
            async fn sqlite(app: Application) -> laravel::Result<()> {
                super::$name(&app).await
            }

            #[test]
            fn postgres() {
                on("JALALI_TEST_POSTGRES_URL");
            }

            #[test]
            fn mysql() {
                on("JALALI_TEST_MYSQL_URL");
            }

            fn on(variable: &str) {
                let Ok(url) = std::env::var(variable) else {
                    eprintln!("skipped: {variable} isn't set");
                    return;
                };
                tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .unwrap()
                    .block_on(async {
                        let app = application(&url);
                        app.scope(async || super::$name(&app).await).await.unwrap();
                    });
            }
        }
    };
}

each_database!(models_keep_gregorian_columns);

async fn models_keep_gregorian_columns(app: &Application) -> laravel::Result<()> {
    app.travel_to(at("1405-10-02 09:00:00").timestamp());
    let booking = create!(Booking {
        starts_on: date(1405, 10, 5),
        ends_on: date(1405, 12, 29),
        paid_at: at("1405-10-05 00:30"),
        sent_at: at("1405-10-05 01:15:30"),
    })
    .await?;
    let second = create!(Booking {
        starts_on: date(1405, 11, 1),
        paid_at: at("1405-11-01 00:00"),
    })
    .await?;

    let raw = Raw::find_or_fail(booking.id).await?;
    assert_eq!(raw.starts_on, civil::date(2026, 12, 26));
    assert_eq!(raw.paid_at.to_string(), "2026-12-25T21:00:00Z");

    let mut read = Booking::find_or_fail(booking.id).await?;
    assert_eq!(read.starts_on, date(1405, 10, 5));
    assert_eq!(read.ends_on, Some(date(1405, 12, 29)));
    assert_eq!(read.paid_at.to_string(), "1405-10-05 00:30:00");
    assert_eq!(read.sent_at, Some(at("1405-10-05 01:15:30")));
    assert_eq!(read.starts_on.format("l j F Y"), "شنبه 5 دی 1405");
    // Laravel fills in the timestamps, whichever type they have.
    assert_eq!(read.updated_at.to_string(), "1405-10-02 09:00:00");
    assert_eq!(serde_json::to_value(&read)?["created_at"], "1405-10-02 09:00:00");

    let second = Booking::find_or_fail(second.id).await?;
    assert_eq!((second.ends_on, second.sent_at), (None, None));

    // Changing a date saves it.
    update!(read {
        starts_on: read.starts_on.add_months(1),
        ends_on: None,
    })
    .await?;
    let read = Booking::find_or_fail(booking.id).await?;
    assert_eq!((read.starts_on, read.ends_on), (date(1405, 11, 5), None));

    let (dey, bahman) = (Period::month(1405, 10), Period::month(1405, 11));
    for (condition, expected) in [
        (dey.within(Booking::paid_at), 1),
        (bahman.within(Booking::paid_at), 1),
        (dey.within(Booking::starts_on), 0),
        (bahman.within(Booking::starts_on), 2),
        (dey.within(Booking::created_at), 2),
        (Booking::starts_on.gt(date(1405, 11, 1)), 1),
        (Booking::ends_on.is_null(), 2),
        (Booking::paid_at.eq(at("1405-10-05 00:30")), 1),
        (Booking::paid_at.le(at("1405-10-05 00:29:59")), 0),
    ] {
        assert_eq!(Booking::query().filter(condition).get().await?.len(), expected);
    }

    Ok(())
}

each_database!(models_across_the_end_of_a_leap_year);

async fn models_across_the_end_of_a_leap_year(_: &Application) -> laravel::Result<()> {
    for moment in [
        "1402-12-29 23:59:59",
        "1403-01-01 00:00:00",
        "1403-12-29 12:00:00",
        "1403-12-30 00:00:00",
        "1403-12-30 23:59:59",
        "1404-01-01 00:00:00",
        "1404-12-29 23:59:59",
        "1405-01-01 00:00:00",
        "1408-12-30 12:00:00",
    ] {
        let booking = create!(Booking {
            starts_on: at(moment).date(),
            paid_at: at(moment),
        })
        .await?;
        let read = Booking::find_or_fail(booking.id).await?;
        assert_eq!(read.starts_on, at(moment).date());
        assert_eq!(read.paid_at.to_string(), moment);
    }

    for (period, rows) in [
        (Period::year(1402), 1),
        (Period::year(1403), 4),
        (Period::year(1404), 2),
        (Period::month(1403, 12), 3),
        (Period::quarter(1403, 4), 3),
        (Period::day(date(1403, 12, 30)), 2),
        (Period::month(1408, 12), 1),
    ] {
        for condition in [period.within(Booking::paid_at), period.within(Booking::starts_on)] {
            assert_eq!(
                Booking::query().filter(condition).get().await?.len(),
                rows,
                "{period:?}"
            );
        }
    }

    Ok(())
}

each_database!(models_count_by_month);

async fn models_count_by_month(_: &Application) -> laravel::Result<()> {
    for moment in [
        "1402-12-29 23:59:59",
        "1403-01-01 00:00:00",
        "1403-01-31 23:59:59",
        "1403-02-01 00:00:00",
        "1403-07-30 23:59:59",
        "1403-12-30 23:59:59",
        "1404-01-01 00:00:00",
    ] {
        create!(Booking {
            starts_on: at(moment).date(),
            ends_on: Some(at(moment).date()),
            paid_at: at(moment),
        })
        .await?;
    }

    let counts = [2, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
    let query = || Booking::query().latest(Booking::id);
    assert_eq!(count_by_month(query(), Booking::paid_at, 1403).await?, counts);
    assert_eq!(count_by_month(query(), Booking::starts_on, 1403).await?, counts);
    assert_eq!(count_by_month(query(), Booking::ends_on, 1403).await?, counts);
    assert_eq!(count_by_month(Raw::query(), Raw::starts_on, 1403).await?, counts);
    let few = Booking::query().filter(Booking::paid_at.lt(at("1403-02-01 00:00")));
    assert_eq!(count_by_month(few, Booking::paid_at, 1403).await?[..2], [2, 0]);
    assert_eq!(count_by_month(query(), Booking::paid_at, 1410).await?, [0; 12]);

    let by_name = Period::month(1403, 1).within(laravel::db::col("bookings.paid_at"));
    assert_eq!(Booking::query().filter(by_name).get().await?.len(), 2);

    Ok(())
}

each_database!(a_request_stores_and_shows_jalali_dates);

async fn a_request_stores_and_shows_jalali_dates(app: &Application) -> laravel::Result<()> {
    app.travel_to(at("1405-10-01 12:00").timestamp());

    let response = app
        .post("/api/bookings")
        .form([
            ("starts_on", "۱۴۰۵/۱۰/۰۵"),
            ("ends_on", ""),
            ("paid_at", "1405/10/01 14:30"),
        ])
        .await;
    response.assert_successful();
    let booking = response.json();
    assert_eq!(booking["starts_on"], "1405-10-05");
    assert_eq!(booking["ends_on"], json!(null));
    assert_eq!(booking["paid_at"], "1405-10-01 14:30:00");
    assert_eq!(booking["updated_at"], "1405-10-01 12:00:00");

    app.post("/api/bookings")
        .json(json!({"starts_on": "1404-12-30", "paid_at": "2026-12-26 10:00"}))
        .await
        .assert_json_path("errors.starts_on.0", "starts on یک تاریخ شمسی معتبر نیست.")
        .assert_json_path("errors.paid_at.0", "paid at یک تاریخ و زمان شمسی معتبر نیست.");
    app.post("/api/bookings")
        .json(json!({"starts_on": "1405-09-30", "ends_on": "1405-09-29", "paid_at": "1405-10-01 10:00"}))
        .await
        .assert_json_path("errors.starts_on.0", "starts on باید امروز یا بعد از آن باشد.")
        .assert_json_path("errors.ends_on.0", "ends on باید برابر با starts on یا بعد از آن باشد.");
    assert_eq!(Booking::query().count().await?, 1);

    app.travel_to(at("1405-10-01 15:10").timestamp());
    app.get(format!("/api/bookings/{}", booking["id"]))
        .await
        .assert_see("5 دی 1405|1405/10/05|1405/10/01 12:00|1405/10/01 12:00|3 ساعت قبل|4 روز بعد|پنجم دی||۵ دی ۱۴۰۵");

    Ok(())
}

#[laravel::test(app = sqlite)]
async fn the_clock_follows_time_travel(app: Application) {
    app.travel_to(at("1405-01-01 00:10").timestamp());

    assert_eq!(JalaliDateTime::now().to_string(), "1405-01-01 00:10:00");
    assert_eq!(JalaliDate::today(), date(1405, 1, 1));
    assert!(date(1404, 12, 29).is_yesterday());
    assert!(!date(1404, 1, 1).is_current_month());
    assert!(!date(1406, 1, 8).is_next_week());
    assert_eq!(date(1370, 1, 2).age(), 34);
    assert_eq!(date(1370, 1, 1).age(), 35);
    assert!(date(1370, 1, 1).is_birthday(JalaliDate::today()));
    assert_eq!(date(1404, 12, 28).for_humans(), "2 روز قبل");
    assert_eq!(date(1405, 1, 1).for_humans(), "امروز");
    assert_eq!(at("1405-01-01 00:15").for_humans(), "5 دقیقه بعد");

    laravel::lang::set_locale("en-GB");
    assert_eq!(at("1404-12-29 23:10").for_humans_in(&Locale::current()), "1 hour ago");
    laravel::lang::set_locale("de");
    assert_eq!(Locale::current(), Locale::PERSIAN);
}

/// Returns the first message for a field named `on`, or nothing when it passes.
async fn message(rule: jrule::Check, input: serde_json::Value) -> Option<String> {
    let serde_json::Value::Object(input) = input else {
        unreachable!()
    };
    match Rules::new().field("on", [Rule::custom(rule)]).validate(&input).await {
        Ok(()) => None,
        Err(ValidationError::Invalid(invalid)) => Some(invalid.errors()["on"][0].clone()),
        Err(ValidationError::Failed(error)) => panic!("the check didn't run: {error}"),
    }
}

#[laravel::test(app = sqlite)]
async fn rules_pass_and_fail(app: Application) {
    app.travel_to(at("1405-10-05 14:00").timestamp());
    let new_year = date(1405, 1, 1);
    let moment = new_year.at(9, 0, 0).unwrap();

    let cases: &[(jrule::Check, &[&str], &[&str])] = &[
        (
            jrule::date(),
            &["1405/10/05", "۱۴۰۳-۱۲-۳۰", "5 دی 1405", ""],
            &["1404-12-30", "1405-10-05 14:30", "2026-12-26", "x"],
        ),
        (
            jrule::datetime(),
            &["1405/10/05 14:30", "1405-10-05T14:30:00Z"],
            &["1405/10/05", "1405/10/05 25:00"],
        ),
        (
            jrule::format(["d/m/Y", "Y/m"]),
            &["05/10/1405", "1405/10"],
            &["1405-10-05", "31/07/1405"],
        ),
        (
            jrule::after(new_year),
            &["1405/01/02"],
            &["1405/01/01", "1404/12/29", "x"],
        ),
        // A date and a moment on that day are the same day.
        (
            jrule::after(moment),
            &["1405/01/01 09:01", "1405/01/02"],
            &["1405/01/01 09:00", "1405/01/01"],
        ),
        (
            jrule::after_or_equal("1405/01/01"),
            &["1405/01/01", "1405/01/01 00:00"],
            &["1404/12/29"],
        ),
        (
            jrule::before(civil::date(2026, 3, 21)),
            &["1404/12/29"],
            &["1405/01/01"],
        ),
        (jrule::before_or_equal(new_year), &["1405/01/01"], &["1405/01/02"]),
        (jrule::equal(new_year), &["1405/1/1", "۱ فروردین ۱۴۰۵"], &["1405/01/02"]),
        (jrule::not_equal(new_year), &["1405/01/02"], &["1405/01/01"]),
        (
            jrule::between(new_year, "1405/01/13"),
            &["1405/01/01", "1405/01/13 23:59"],
            &["1404/12/29", "1405/01/14"],
        ),
        (
            jrule::after_today(),
            &["1405/10/06"],
            &["1405/10/05", "1405/10/05 23:00"],
        ),
        (
            jrule::today_or_after(),
            &["1405/10/05", "1405/10/05 01:00"],
            &["1405/10/04"],
        ),
        (jrule::before_today(), &["1405/10/04"], &["1405/10/05"]),
        (jrule::today_or_before(), &["1405/10/05"], &["1405/10/06"]),
        (
            jrule::future(),
            &["1405/10/05 14:01", "1405/10/06"],
            &["1405/10/05 13:59", "1405/10/05"],
        ),
        (
            jrule::past(),
            &["1405/10/05 13:59", "1405/10/04"],
            &["1405/10/05 14:01", "1405/10/05"],
        ),
        (
            jrule::working_day(),
            &["1405/10/05", "1405/10/09"],
            &["1405/10/10", "1405/10/11"],
        ),
        (jrule::min_age(18), &["1387/10/05"], &["1387/10/06"]),
        (
            jrule::max_age(18),
            &["1386/10/06", "1405/10/05"],
            &["1386/10/05", "1405/10/06"],
        ),
        (
            jrule::after("1405/01/01").layout(["d/m/Y"]),
            &["02/01/1405"],
            &["01/01/1405", "1405/01/02"],
        ),
    ];
    for (rule, passing, failing) in cases {
        for text in *passing {
            assert_eq!(
                message(rule.clone(), json!({"on": text})).await,
                None,
                "{rule:?} {text}"
            );
        }
        for text in *failing {
            let failed = message(rule.clone(), json!({"on": text})).await;
            assert!(failed.is_some(), "{rule:?} {text}");
        }
    }
}

#[laravel::test(app = sqlite)]
async fn rules_on_leap_days(app: Application) {
    let cases: &[(JalaliDate, jrule::Check, &[&str], &[&str])] = &[
        (
            date(1403, 12, 30),
            jrule::today_or_after(),
            &["1403/12/30", "1404/01/01"],
            &["1403/12/29", "1404/12/30"],
        ),
        (
            date(1403, 12, 30),
            jrule::after_today(),
            &["1404/01/01", "1408/12/30"],
            &["1403/12/30", "1407/12/30"],
        ),
        (
            date(1404, 1, 1),
            jrule::before_today(),
            &["1403/12/30", "1399/12/30"],
            &["1404/01/01", "1402/12/30"],
        ),
        (
            date(1404, 1, 1),
            jrule::between("1403/12/30", "1404/12/29"),
            &["1403/12/30", "1404/12/29"],
            &["1403/12/29", "1404/12/30", "1405/01/01"],
        ),
        (
            date(1404, 1, 1),
            jrule::format(["d/m/Y"]),
            &["30/12/1403", "۳۰/۱۲/۱۳۹۹"],
            &["30/12/1404", "31/12/1403"],
        ),
        // Someone born on 30 Esfand turns 18 on 29 Esfand of a year without that day.
        (
            date(1405, 12, 28),
            jrule::min_age(18),
            &["1387/12/28"],
            &["1387/12/29", "1387/12/30"],
        ),
        (
            date(1405, 12, 29),
            jrule::min_age(18),
            &["1387/12/29", "1387/12/30"],
            &["1388/01/01"],
        ),
        (date(1403, 12, 29), jrule::min_age(4), &["1399/12/29"], &["1399/12/30"]),
        (date(1403, 12, 30), jrule::min_age(4), &["1399/12/30"], &["1400/01/01"]),
    ];
    for (today, rule, passing, failing) in cases {
        app.travel_to(today.at(14, 0, 0).unwrap().timestamp());
        for (texts, passes) in [(passing, true), (failing, false)] {
            for text in *texts {
                let failed = message(rule.clone(), json!({"on": text})).await;
                assert_eq!(failed.is_none(), passes, "{today} {rule:?} {text}: {failed:?}");
            }
        }
    }
}

#[laravel::test(app = sqlite)]
async fn rules_compare_fields_and_word_their_messages(app: Application) {
    app.travel_to(at("1405-10-05 14:00").timestamp());
    let input = json!({"on": "1405/01/01", "other": "1405/02/01"});

    for (rule, english, persian) in [
        (jrule::before("other"), None, None),
        (
            jrule::datetime(),
            Some("The on field must be a valid Jalali date and time."),
            Some("on یک تاریخ و زمان شمسی معتبر نیست."),
        ),
        (
            jrule::after("1405/02/01"),
            Some("The on field must be a date after 1405/02/01."),
            Some("on باید بعد از ۱۴۰۵/۰۲/۰۱ باشد."),
        ),
        (
            jrule::after("other"),
            Some("The on field must be a date after other."),
            Some("on باید بعد از other باشد."),
        ),
        // A field that isn't there can't be compared with.
        (
            jrule::before("missing"),
            Some("The on field must be a date before missing."),
            Some("on باید قبل از missing باشد."),
        ),
        (
            jrule::between("other", "1405/03/01"),
            Some("The on field must be a date from other to 1405/03/01."),
            Some("on باید بین other و ۱۴۰۵/۰۳/۰۱ باشد."),
        ),
        (
            jrule::min_age(18),
            Some("The on field must be the birthday of someone at least 18 years old."),
            Some("با توجه به on، سن باید حداقل ۱۸ سال باشد."),
        ),
        (
            jrule::format(["d/m/Y"]),
            Some("The on field must be a Jalali date written as 25/10/1405."),
            Some("on باید یک تاریخ شمسی مانند ۲۵/۱۰/۱۴۰۵ باشد."),
        ),
    ] {
        laravel::lang::set_locale("en");
        assert_eq!(message(rule.clone(), input.clone()).await.as_deref(), english);
        laravel::lang::set_locale("fa");
        assert_eq!(message(rule, input.clone()).await.as_deref(), persian);
    }
}

#[laravel::test(app = sqlite)]
async fn a_mistake_in_a_rule_is_an_error(_app: Application) {
    let input = json!({"on": "1405/01/01"});
    let error = Rules::new()
        .field("on", [Rule::custom(jrule::after("1404-12-30"))])
        .validate(input.as_object().unwrap())
        .await
        .unwrap_err();

    assert!(error.to_string().contains("1404-12-30"), "{error}");
}

#[test]
fn every_message_has_a_translation() {
    let read = |path: &str| -> std::collections::BTreeMap<String, String> {
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    };
    let (persian, arabic) = (read("lang/fa.json"), read("lang/ar.json"));
    assert!(persian.keys().eq(arabic.keys()));

    let rules = std::fs::read_to_string("src/jrule.rs").unwrap();
    let messages: std::collections::BTreeSet<_> = rules
        .split('"')
        .filter(|text| text.starts_with("The :attribute field"))
        .collect();
    assert_eq!(messages.len(), 19);
    for message in messages {
        assert!(persian.contains_key(message), "{message}");
    }
}
