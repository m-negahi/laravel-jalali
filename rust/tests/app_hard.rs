use laravel::Application;
use laravel::db;
use laravel::model::{BelongsTo, HasMany, create, model, update};
use laravel::prelude::*;
use laravel::routing::Params;
use laravel::testing::MakesHttpRequests;
use laravel::time::tz::TimeZone;
use laravel::time::{Timestamp, civil};
use laravel::validation::{Sometimes, Validate};
use laravel_jalali::{JalaliDate, JalaliDateTime, JalaliServiceProvider, Period, count_by_month, jrule};
use serde_json::json;

laravel::db::migrations!(fn migrations = "tests/app_hard/migrations");

/// A shop has a timestamp named day, and an invoice a DATE named day.
#[model]
pub struct Shop {
    pub id: i64,
    pub name: String,
    pub day: JalaliDateTime,
    #[has_many]
    pub invoices: HasMany<Invoice>,
}

#[model]
pub struct Invoice {
    pub id: i64,
    pub shop_id: Option<i64>,
    pub day: JalaliDate,
    pub until: Option<JalaliDate>,
    pub paid_at: JalaliDateTime,
    pub seen_at: Option<JalaliDateTime>,
    pub created_at: JalaliDateTime,
    pub updated_at: JalaliDateTime,
    #[belongs_to]
    pub shop: BelongsTo<Option<Shop>>,
}

#[model(table = "invoices")]
pub struct NativeInvoice {
    pub id: i64,
    pub day: civil::Date,
    pub paid_at: Timestamp,
    pub seen_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[laravel::input]
#[validate(anyone)]
pub struct TypedForm {
    #[validate(
        required,
        jrule::today_or_after(),
        invalid = "The :attribute field must be a valid Jalali date."
    )]
    day: JalaliDate,
    #[validate(
        jrule::after_or_equal("day"),
        invalid = "The :attribute field must be a valid Jalali date."
    )]
    end: Option<JalaliDate>,
    #[validate(required, invalid = "The :attribute field must be a valid Jalali date and time.")]
    at: JalaliDateTime,
    #[validate(
        jrule::past(),
        invalid = "The :attribute field must be a valid Jalali date and time."
    )]
    past: Option<JalaliDateTime>,
    #[validate(
        jrule::datetime(),
        invalid = "The :attribute field must be a valid Jalali date and time."
    )]
    strict: Option<JalaliDateTime>,
    #[validate(
        jrule::after_or_equal("at"),
        invalid = "The :attribute field must be a valid Jalali date and time."
    )]
    later: Option<JalaliDateTime>,
    #[validate(
        jrule::equal("1405/10/05 09:00"),
        invalid = "The :attribute field must be a valid Jalali date and time."
    )]
    fixed: Option<JalaliDateTime>,
}

#[laravel::input]
#[validate(anyone)]
pub struct TextForm {
    #[validate(jrule::date())]
    d: Option<String>,
    #[validate(jrule::datetime())]
    dt: Option<String>,
    #[validate(jrule::format(["d/m/Y"]), jrule::min_age(18).layout(["d/m/Y"]))]
    birth: Option<String>,
    #[validate(jrule::after("d"))]
    after: Option<String>,
    #[validate(jrule::not_equal("d"))]
    other: Option<String>,
    #[validate(jrule::between("1405/01/01", "1405/12/29"))]
    range: Option<String>,
}

#[laravel::input]
pub struct NestedItem {
    #[validate(required, invalid = "The :attribute field must be a valid Jalali date.")]
    from: JalaliDate,
    #[validate(
        jrule::after_or_equal("from"),
        invalid = "The :attribute field must be a valid Jalali date."
    )]
    to: Option<JalaliDate>,
}

#[laravel::input]
#[validate(anyone)]
pub struct NestedForm {
    items: Vec<NestedItem>,
    #[validate(each(required, jrule::today_or_after()))]
    days: Vec<JalaliDate>,
}

#[laravel::input]
#[validate(anyone)]
pub struct PatchForm {
    #[validate(
        required,
        jrule::today_or_after(),
        invalid = "The :attribute field must be a valid Jalali date."
    )]
    day: Sometimes<JalaliDate>,
}

#[laravel::input]
#[validate(anyone)]
pub struct UniqueForm {
    #[validate(unique(Invoice::day))]
    day: JalaliDate,
    #[validate(unique(Invoice::paid_at))]
    paid_at: JalaliDateTime,
    #[validate(exists(Invoice::day))]
    seen: Option<JalaliDate>,
}

#[laravel::input]
#[validate(anyone)]
pub struct BirthForm {
    #[validate(jrule::min_age(18))]
    at_least: Option<JalaliDate>,
    #[validate(jrule::max_age(18))]
    at_most: Option<JalaliDate>,
}

#[laravel::query]
pub struct ListQuery {
    #[default = JalaliDate::constant(1405, 12, 1)]
    #[validate(jrule::today_or_after())]
    until: JalaliDate,
}

fn application(url: &str, env: &[(&str, &str)]) -> Application {
    Application::configure()
        .for_testing(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/app_hard"))
        .with_envs([("DATABASE_URL", url)])
        .with_envs(env.iter().copied())
        .with_providers(|providers| {
            providers.add(JalaliServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.post("/typed", async |Valid(_): Valid<TypedForm>| Json(json!({})));
                route.post("/text", async |Valid(_): Valid<TextForm>| Json(json!({})));
                route.post("/nested", async |Valid(_): Valid<NestedForm>| Json(json!({})));
                route.post("/patch", async |Valid(_): Valid<PatchForm>| Json(json!({})));
                route.post("/unique", async |Valid(_): Valid<UniqueForm>| Json(json!({})));
                route.post("/birth", async |Valid(_): Valid<BirthForm>| Json(json!({})));
                route.get("/list", async |Query(query): Query<ListQuery>| {
                    Json(json!({"until": query.until}))
                });
                route.get("/cursor/{by}", async |Params(by): Params<String>| {
                    let query = Invoice::query();
                    let query = if by == "day" {
                        query.order_by(Invoice::day)
                    } else {
                        query.order_by(Invoice::paid_at)
                    };
                    query.order_by(Invoice::id).cursor_paginate(2).await.map(Json)
                });
                route.get("/view/{number}", async |Params(number): Params<i32>| {
                    let moment = at("1405-10-05 14:30:15");
                    view(
                        "date",
                        match number {
                            0 => data! { value => moment },
                            1 => data! { value => moment.timestamp() },
                            2 => data! { value => moment.timestamp().to_zoned_datetime(TimeZone::UTC) },
                            3 => data! { value => moment.date() },
                            4 => data! { value => moment.date().gregorian() },
                            _ => data! { value => None::<JalaliDate> },
                        },
                    )
                });
            });
        })
        .with_migrations(migrations())
        .refresh_database()
        .create()
}

fn sqlite() -> Application {
    application("sqlite::memory:", &[])
}

fn date(year: i16, month: i8, day: i8) -> JalaliDate {
    JalaliDate::constant(year, month, day)
}

fn at(text: &str) -> JalaliDateTime {
    text.parse().unwrap()
}

fn run(url: &str, env: &[(&str, &str)], test: impl AsyncFnOnce(&Application) -> laravel::Result<()>) {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let app = application(url, env);
            app.scope(async || test(&app).await).await.unwrap();
        });
}

/// Defines a test for SQLite, and for the databases in `JALALI_TEST_POSTGRES_URL` and
/// `JALALI_TEST_MYSQL_URL` when they are set.
macro_rules! each_database {
    ($name:ident) => {
        each_database!($name, &[]);
    };
    ($name:ident, $env:expr) => {
        mod $name {
            #[test]
            fn sqlite() {
                super::run("sqlite::memory:", $env, super::$name);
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
                match std::env::var(variable) {
                    Ok(url) => super::run(&url, $env, super::$name),
                    Err(_) => eprintln!("skipped: {variable} isn't set"),
                }
            }
        }
    };
}

/// The first and last moments of months of 1405, and one on each side of the year.
const EDGES: [&str; 6] = [
    "1404-12-29 23:59:59.999999",
    "1405-01-01 00:00",
    "1405-01-31 23:59:59.999999",
    "1405-02-01 00:00",
    "1405-12-29 23:59:59.999999",
    "1406-01-01 00:00",
];

/// Stores one invoice for each moment, all of one shop, whose own day is 01:00 on
/// 1 Farvardin 1405, and returns their IDs.
async fn create_invoices(moments: &[&str]) -> laravel::Result<Vec<i64>> {
    let shop = create!(Shop {
        name: "a",
        day: at("1405-01-01 01:00"),
    })
    .await?;
    let mut ids = Vec::new();
    for moment in moments {
        let invoice = create!(Invoice {
            shop_id: shop.id,
            day: at(moment).date(),
            until: date(1405, 2, 1),
            paid_at: at(moment),
            seen_at: at(moment),
        })
        .await?;
        ids.push(invoice.id);
    }

    Ok(ids)
}

each_database!(queries_at_the_edges_of_a_period);

async fn queries_at_the_edges_of_a_period(_: &Application) -> laravel::Result<()> {
    let ids = create_invoices(&EDGES).await?;
    for (id, moment) in ids.iter().zip(EDGES) {
        let read = Invoice::find_or_fail(*id).await?;
        assert_eq!((read.day, read.paid_at), (at(moment).date(), at(moment)));
        assert_eq!(read.seen_at, Some(at(moment)));
    }

    let farvardin = Period::month(1405, 1);
    let ends = || Invoice::id.eq(ids[0]) | Invoice::id.eq(ids[5]);
    for (name, condition, rows) in [
        ("timestamp", farvardin.within(Invoice::paid_at), 2),
        ("timestamptz", farvardin.within(Invoice::seen_at), 2),
        ("date", farvardin.within(Invoice::day), 2),
        ("last day", Period::day(date(1405, 1, 31)).within(Invoice::paid_at), 1),
        ("empty", Period::year(1410).within(Invoice::paid_at), 0),
        ("not", !farvardin.within(Invoice::paid_at), 4),
        ("and", ends() & farvardin.within(Invoice::paid_at), 0),
        ("or", farvardin.within(Invoice::paid_at) | Invoice::id.eq(ids[5]), 3),
    ] {
        assert_eq!(Invoice::query().filter(condition).get().await?.len(), rows, "{name}");
    }

    let joined = || Invoice::query().join("shops", db::col("shops.id").eq(Invoice::shop_id));
    for (name, condition, rows) in [
        ("the model's day", farvardin.within(Invoice::day), 2),
        ("the shop's day", farvardin.within(Shop::day), 6),
        ("the shop's day by name", farvardin.within(db::col("shops.day")), 6),
    ] {
        assert_eq!(joined().filter(condition).get().await?.len(), rows, "{name}");
    }

    let counts = [2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];
    assert_eq!(count_by_month(joined(), Invoice::day, 1405).await?, counts);
    let loaded = Invoice::query().with(Invoice::shop).order_by(Invoice::day);
    assert_eq!(count_by_month(loaded, Invoice::paid_at, 1405).await?, counts);
    let united = db::union([
        Invoice::query().filter(Invoice::id.eq(ids[5])),
        Invoice::query().filter(Invoice::id.lt(ids[5])),
    ]);
    assert_eq!(count_by_month(united, Invoice::paid_at, 1405).await?, counts);

    Ok(())
}

each_database!(count_by_month_counts_the_querys_rows);

async fn count_by_month_counts_the_querys_rows(_: &Application) -> laravel::Result<()> {
    create_invoices(&EDGES).await?;
    let distinct = || Invoice::query().distinct();
    assert_eq!(distinct().count().await?, 6);
    assert_eq!(count_by_month(distinct(), Invoice::until, 1405).await?[..3], [0, 6, 0]);

    Ok(())
}

each_database!(aggregates_and_pages);

async fn aggregates_and_pages(app: &Application) -> laravel::Result<()> {
    let ids = create_invoices(&["1405-10-05 10:00", "1405-10-06 00:00", "1405-10-06 00:00:00.5"]).await?;
    let last: Option<JalaliDateTime> = Invoice::query().max(Invoice::paid_at).await?;
    assert_eq!(last, Some(at("1405-10-06 00:00:00.5")));
    let none: Option<JalaliDate> = Invoice::query().filter(Invoice::id.eq(0)).max(Invoice::day).await?;
    assert_eq!(none, None);
    let days = Invoice::query().latest(Invoice::day).pluck(Invoice::day).await?;
    assert_eq!(days, [date(1405, 10, 6), date(1405, 10, 6), date(1405, 10, 5)]);

    for by in ["day", "paid_at"] {
        let first = app.get(format!("/api/cursor/{by}")).await.json();
        assert_eq!(first["data"].as_array().unwrap().len(), 2);
        let second = app.get(first["next_page_url"].as_str().unwrap()).await.json();
        assert_eq!(second["data"].as_array().unwrap().len(), 1, "{by}");
        assert_eq!(second["data"][0]["id"], ids[2], "{by}");
    }

    let taken = json!({"day": "1405-10-05", "paid_at": "1405-10-05 10:00", "seen": "1405-10-07"});
    assert_eq!(rejected(app, "unique", taken).await, "day paid_at seen");
    let free = json!({"day": "1405-10-07", "paid_at": "1405-10-05 10:01", "seen": "1405-10-05"});
    assert_eq!(rejected(app, "unique", free).await, "");

    Ok(())
}

each_database!(the_same_moment_is_no_change);

async fn the_same_moment_is_no_change(app: &Application) -> laravel::Result<()> {
    app.travel_to(at("1405-10-05 14:00").timestamp());
    let ids = create_invoices(&["1405-10-05 01:30"]).await?;
    app.travel_to(at("1405-10-05 15:00").timestamp());
    let mut invoice = Invoice::find_or_fail(ids[0]).await?;
    update!(invoice {
        paid_at: at("1405-10-05 01:30").with_time_zone(TimeZone::UTC)
    })
    .await?;
    assert_eq!(invoice.updated_at, at("1405-10-05 14:00"));

    Ok(())
}

each_database!(moments_keep_the_connections_precision, &[("DB_TIME_PRECISION", "0")]);

async fn moments_keep_the_connections_precision(_: &Application) -> laravel::Result<()> {
    let ids = create_invoices(&["1405-01-31 23:59:59.7"]).await?;
    let read = NativeInvoice::find_or_fail(ids[0]).await?;
    assert_eq!(read.paid_at.to_string(), "2026-04-20T20:29:59Z");

    Ok(())
}

/// Returns the fields that a request has errors for, sorted.
async fn rejected(app: &Application, path: &str, body: serde_json::Value) -> String {
    let answer = app.post(format!("/api/{path}")).json(body).await.json();
    let mut fields: Vec<_> = answer["errors"]
        .as_object()
        .map(|errors| errors.keys().cloned().collect())
        .unwrap_or_default();
    fields.sort();

    fields.join(" ")
}

/// The requests are those of `app_hard_test.go`, which has the same answers.
#[laravel::test(app = sqlite)]
async fn requests(app: Application) {
    app.travel_to(at("1405-10-05 14:00").timestamp());
    for (path, body, fields) in [
        ("typed", r#"{}"#, "at day"),
        ("typed", r#"{"day":null,"at":"  "}"#, "at day"),
        ("typed", r#"{"day":14051005,"at":{"a":1}}"#, "at day"),
        ("typed", r#"{"day":["1405-10-05"],"at":false}"#, "at day"),
        ("typed", r#"{"day":" ۱۴۰۵/۱۰/۰۵ ","at":"٠٥ دي ١٤٠٥ ١٤:٣٠"}"#, ""),
        ("typed", r#"{"day":"1404-12-30","at":"1405-10-05 24:00"}"#, "at day"),
        ("typed", r#"{"day":"2026-12-26","at":"2026-12-26T10:00:00Z"}"#, "at day"),
        ("typed", r#"{"day":"1405-10-05 10:00","at":"1405-10-05"}"#, "day"),
        ("typed", r#"{"day":"1405-10-05","at":"1405-10-05 10:00","end":""}"#, ""),
        (
            "typed",
            r#"{"day":"1405-10-05","at":"1405-10-05 10:00","end":"1405-10-05"}"#,
            "",
        ),
        (
            "typed",
            r#"{"day":"1405-10-05","at":"1405-10-05 10:00","end":"1405-10-04"}"#,
            "end",
        ),
        (
            "typed",
            r#"{"day":"bad","at":"1405-10-05 10:00","end":"1405-10-06"}"#,
            "day end",
        ),
        (
            "typed",
            r#"{"day":"1405-10-05","at":"1405-10-04T22:00:00Z","later":"1405-10-05 01:30:00.5"}"#,
            "",
        ),
        (
            "typed",
            r#"{"day":"1405-10-05","at":"1405-10-05 10:00","later":"1405-10-05 09:59:59"}"#,
            "later",
        ),
        ("text", r#"{}"#, ""),
        (
            "text",
            r#"{"d":"1405/10/05 10:00","dt":"1405/10/05","birth":"06/10/1387"}"#,
            "birth d dt",
        ),
        (
            "text",
            r#"{"d":"1405/10/05","dt":"1405/10/05 10:00","birth":"۰۵/۱۰/۱۳۸۷"}"#,
            "",
        ),
        ("text", r#"{"d":123,"dt":["x"],"birth":"1387/10/05"}"#, "birth d dt"),
        ("text", r#"{"d":"1405/10/05","after":"1405/10/05"}"#, "after"),
        ("text", r#"{"d":"1405/10/05","after":"1405/10/06"}"#, ""),
        ("text", r#"{"range":"1405/12/29 23:59"}"#, ""),
        ("text", r#"{"range":"1406/01/01"}"#, "range"),
        (
            "nested",
            r#"{"items":[{"from":"1405-10-05","to":"1405-10-04"},{"from":"1405-10-05","to":"1405-10-05"},{"from":"1404-12-30"}],"days":["1405-10-05","1405-10-04","x",null]}"#,
            "days.1 days.2 days.3 items.0.to items.2.from",
        ),
        ("patch", r#"{}"#, ""),
        ("patch", r#"{"day":null}"#, "day"),
        ("patch", r#"{"day":"1405-10-04"}"#, "day"),
        ("patch", r#"{"day":"1405-10-05"}"#, ""),
    ] {
        let input = serde_json::from_str(body).unwrap();
        assert_eq!(rejected(&app, path, input).await, fields, "{path} {body}");
    }
}

#[laravel::test(app = sqlite)]
async fn ages_of_someone_born_on_a_leap_day(app: Application) {
    for (today, fields) in [
        ("1405-12-28", "at_least"),
        ("1405-12-29", ""),
        ("1406-12-28", ""),
        ("1406-12-29", "at_most"),
    ] {
        app.travel_to(at(today).timestamp());
        let birthdays = json!({"at_least": "1387-12-30", "at_most": "1387-12-30"});
        assert_eq!(rejected(&app, "birth", birthdays).await, fields, "{today}");
    }
}

/// A date without a time in a `JalaliDateTime` field is stored as midnight, so the rules must
/// judge midnight.
#[laravel::test(app = sqlite)]
async fn rules_judge_the_moment_that_the_form_holds(app: Application) {
    app.travel_to(at("1405-10-05 14:00").timestamp());
    for (field, fields) in [("later", "later"), ("fixed", "fixed"), ("past", "")] {
        let input = json!({"day": "1405-10-05", "at": "1405-10-05 10:00", field: "1405-10-05"});
        assert_eq!(rejected(&app, "typed", input).await, fields, "{field}");
    }
}

#[laravel::test(app = sqlite)]
async fn a_form_validates_without_a_request(app: Application) {
    app.travel_to(at("1405-10-05 14:00").timestamp());
    let form = TypedForm {
        day: date(1405, 10, 5),
        end: Some(date(1405, 10, 6)),
        at: at("1405-10-05 10:00"),
        past: Some(at("1405-10-05 13:00")),
        strict: None,
        later: None,
        fixed: Some(at("1405-10-05 09:00")),
    };
    let result = form.validate().await;
    assert!(result.is_ok(), "{result:?}");
}

#[laravel::test(app = sqlite)]
async fn queries_fall_back_to_their_defaults(app: Application) {
    app.travel_to(at("1405-10-05 14:00").timestamp());
    for (query, until) in [
        ("?until=1405-11-01", "1405-11-01"),
        ("", "1405-12-01"),
        ("?until=", "1405-12-01"),
        ("?until=x", "1405-12-01"),
        ("?until=1405-01-01", "1405-12-01"),
    ] {
        let answer = app.get(format!("/api/list{query}")).await.json();
        assert_eq!(answer["until"], until, "{query} {answer}");
    }
}

async fn views_show(app: &Application) -> laravel::Result<()> {
    app.travel_to(at("1405-10-05 14:30:45").timestamp());
    for (number, shown) in [
        (1, "1405/10/05 14:30:15|30 ثانیه قبل"),
        (2, "1405/10/05 14:30:15|30 ثانیه قبل"),
        (3, "1405/10/05 00:00:00|امروز"),
        (4, "1405/10/05 00:00:00|امروز"),
        (5, "|"),
        (0, "1405/10/05 14:30:15|30 ثانیه قبل"),
    ] {
        assert_eq!(app.get(format!("/api/view/{number}")).await.text(), shown, "{number}");
    }

    Ok(())
}

#[test]
fn views() {
    run("sqlite::memory:", &[], views_show);
}
