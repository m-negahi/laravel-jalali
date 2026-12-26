# Laravel Jalali: Jalali (Shamsi) dates for Laravel Rust

Jalali (Shamsi, Persian) dates for [Laravel Rust](https://github.com/laravel/rust-framework): model fields, JSON, forms, validation rules, view filters, and formatting. [The same package for Laravel Go](https://github.com/m-negahi/laravel-jalali) has the same name and features.

تاریخ شمسی (جلالی) برای لاراول راست. [راهنمای فارسی](https://m-negahi.github.io/laravel-jalali/fa/rust/)

The [guide for Rust](https://m-negahi.github.io/laravel-jalali/rust/) has every method, and a calendar that converts a day.

## Installation

```shell
cargo add laravel-jalali
```

Register the provider in `src/app.rs`:

```rust
use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel_jalali::JalaliServiceProvider;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_providers(|providers| {
        providers.add(JalaliServiceProvider);
    })
}
```

| Variable | Default | Sets |
| --- | --- | --- |
| `JALALI_TIMEZONE` | `Asia/Tehran` | The time zone that dates are shown and read in |
| `JALALI_LOCALE` | `fa` | The language: `fa`, `en`, `fa_AF`, `ar`, `az`, `haz`, `ku`, or `ps` |
| `JALALI_DATE_FORMAT` | `Y-m-d` | A date in JSON and `to_string` |
| `JALALI_DATETIME_FORMAT` | `Y-m-d H:i:s` | A date and time in JSON and `to_string` |
| `JALALI_HOLIDAYS` | | A JSON file that [changes the holidays](https://m-negahi.github.io/laravel-jalali/holidays/#change) |

## Models: the accessor and the mutator

Give a field the type `JalaliDate` or `JalaliDateTime`. Reading the model converts the column to a Jalali date, and saving it converts it back, so you write no accessor and no mutator. The database keeps the Gregorian date, so its own date functions and indexes keep working.

```rust
use laravel::model::{create, model};
use laravel_jalali::{JalaliDate, JalaliDateTime};

#[model]
pub struct User {
    pub id: i64,
    pub name: String,
    pub birthday: Option<JalaliDate>,     // DATE
    pub created_at: JalaliDateTime,       // TIMESTAMP, which Laravel still fills in
    pub updated_at: JalaliDateTime,
}

async fn example() -> laravel::Result<()> {
    let user = create!(User {
        name: "Sara",
        birthday: JalaliDate::parse("۱۳۷۰/۰۵/۱۲")?,
    })
    .await?;

    user.created_at.format("l j F Y"); // شنبه 5 دی 1405
    user.created_at.for_humans();      // 3 دقیقه قبل

    Ok(())
}
```

In JSON the user has `"birthday": "1370-05-12"`.

To keep Laravel's own `Timestamp` or `civil::Date` on a field, convert it where you show it:

```rust
use laravel::time::Timestamp;
use laravel_jalali::ToJalali;

#[derive(serde::Serialize)]
struct OrderResource {
    #[serde(with = "laravel_jalali::as_jalali")]
    shipped_at: Option<Timestamp>,
}

fn title(paid_at: Timestamp) -> String {
    paid_at.to_jalali().format("j F Y")
}
```

## Validation

```rust
use laravel_jalali::{JalaliDate, jrule};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreBooking {
    #[validate(
        required,
        jrule::today_or_after(),
        jrule::working_day(),
        invalid = "The :attribute field must be a valid Jalali date."
    )]
    starts_on: JalaliDate,

    #[validate(required, jrule::after_or_equal("starts_on"))]
    ends_on: JalaliDate,

    #[validate(required, jrule::format(["d/m/Y"]), jrule::min_age(18).layout(["d/m/Y"]))]
    birthday: String,
}
```

| Rule | Requires |
| --- | --- |
| `date()` | A real Jalali date |
| `datetime()` | A real Jalali date with a time |
| `format(["d/m/Y"])` | Text in one of the layouts |
| `after(x)`, `after_or_equal(x)` | A date after `x`, or from `x` |
| `before(x)`, `before_or_equal(x)` | A date before `x`, or up to `x` |
| `equal(x)`, `not_equal(x)` | The same date as `x`, or another |
| `between(x, y)` | A date from `x` to `y` |
| `after_today()`, `today_or_after()`, `before_today()`, `today_or_before()` | A date by today's |
| `future()`, `past()` | A moment by now |
| `working_day()` | A day that is neither in the weekend nor a holiday |
| `min_age(18)`, `max_age(60)` | A birthday |

`x` is another field's name (`"starts_on"`), a date as text (`"1405/01/01"`), or a date. The messages have Persian and Arabic translations, which show when the request's language is `fa` or `ar`. The rules accept Persian and Arabic digits, and refuse a Gregorian date such as `2026-12-26`. Laravel's own `date`, `after`, and `before` read the text as a Gregorian date, so use these rules in their place.

## Dates

```rust
use laravel_jalali::{JalaliDate, JalaliDateTime, Locale};

# fn main() -> Result<(), laravel_jalali::Error> {
let date = JalaliDate::new(1405, 10, 5)?;
let time = JalaliDateTime::parse("5 دی 1405 14:30")?;

assert_eq!(date.gregorian().to_string(), "2026-12-26");
assert_eq!(time.format("Y/m/d H:i"), "1405/10/05 14:30");
assert_eq!(time.format_in(&Locale::ENGLISH, "l jS F Y"), "Saturday 5th Dey 1405");
assert_eq!(time.format_word("jS F"), "پنجم دی");

assert_eq!(date.add_months(-1).end_of_month().to_string(), "1405-09-30");
assert_eq!(date.diff_in_days(JalaliDate::new(1406, 1, 1)?), 85);
assert_eq!(date.week_of_year(), 41);
assert!(date.start_of_week() == date);
# Ok(())
# }
```

[`JalaliDateTime::format`](https://docs.rs/laravel-jalali/latest/laravel_jalali/struct.JalaliDateTime.html#method.format) lists the layout's letters, which are PHP's.

## Queries by Jalali month

```rust
use laravel::model::model;
use laravel::time::Timestamp;
use laravel_jalali::Period;

#[model]
pub struct Order {
    pub id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

async fn sold_in_mehr() -> laravel::Result<Vec<Order>> {
    Order::query()
        .filter(Period::month(1405, 7).within(Order::created_at))
        .get()
        .await
}
```

`Period` also has `day`, `week`, `quarter`, `year`, and `months()`, which splits a period for a monthly chart. `within` takes a `DATE` or a timestamp column of the model. `count_by_month(Order::query(), Order::created_at, 1405)` counts a year's records by month in one query.

## Official holidays and working days

```rust
use laravel_jalali::{Period, jalali, set_holidays};

assert!(jalali!(1405/10/16).is_holiday());
assert!(!jalali!(1405/10/16).is_working_day());
assert_eq!(jalali!(1405/10/15).add_working_days(1), jalali!(1405/10/19));
assert_eq!(Period::month(1405, 10).working_days(), 20);

// The package has the years 1403 to 1406. Change a day without a new version.
set_holidays([
    (jalali!(1406/2/5), "Company anniversary"), // a day off to add
    (jalali!(1406/1/14), ""),                   // a holiday to remove
]);
```

## Views

```html
{{ order.created_at|jdate }}                  <!-- 5 دی 1405 -->
{{ order.created_at|jdate("Y/m/d H:i") }}     <!-- 1405/10/05 14:30 -->
{{ order.created_at|jago }}                   <!-- 3 دقیقه قبل -->
{{ order.created_at|jwords("l jS F Y") }}     <!-- شنبه پنجم دی یک هزار و چهارصد و پنج -->
{{ order.created_at|jdate|jdigits }}          <!-- ۵ دی ۱۴۰۵ -->
```

## License

MIT
