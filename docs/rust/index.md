# Jalali dates in Rust with Laravel Rust

Jalali (Shamsi, Persian) dates in a Rust application made with Laravel Rust: install the package, then use it in a model, a form, and a query.

## Install it

```sh
cargo add laravel-jalali
```

It needs Rust 1.99 or newer and Laravel Rust 0.5. List it in your application, and it is ready:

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

## Give a model a Jalali date

`JalaliDate` and `JalaliDateTime` are types for a model's fields. The database keeps ordinary Gregorian columns. [More about models](../models/)

```rust
use laravel::model::model;
use laravel_jalali::{JalaliDate, JalaliDateTime};

#[model]
pub struct User {
    pub id: i64,
    pub name: String,
    pub birthday: Option<JalaliDate>, // DATE, may be NULL
    pub paid_at: JalaliDateTime,      // TIMESTAMP
    pub created_at: JalaliDateTime,   // Laravel still fills these in
    pub updated_at: JalaliDateTime,
}
```

## Check a date in a form

[All the rules](../validation/#rules) read Persian and Latin digits.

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

    #[validate(
        jrule::after_or_equal("starts_on"),
        invalid = "The :attribute field must be a valid Jalali date."
    )]
    ends_on: Option<JalaliDate>,

    #[validate(
        required,
        jrule::format(["d/m/Y"]),
        jrule::min_age(18).layout(["d/m/Y"])
    )]
    birthday: String,
}
```

## Query a Jalali month

A month becomes a range of Gregorian dates, so the column's index is used. [More about queries](../queries/)

```rust
use laravel_jalali::Period;

let mehr = Period::month(1405, 7);

let orders = Order::query()
    .filter(mehr.within(Order::created_at))
    .get()
    .await?;

// A DATE column works the same way
let shipped = Order::query()
    .filter(mehr.within(Order::shipped_on))
    .get()
    .await?;
```

## Convert and format

```rust
use laravel_jalali::{ToJalali, to_jalali};

let (year, month, day) = to_jalali(2026, 12, 26)?;       // 1405, 10, 5

let moment = Timestamp::now().to_jalali();  // the Jalali date of any Timestamp
moment.format("Y/m/d");                     // or its text
```

```rust
use laravel_jalali::{Locale, number_to_words, to_persian_digits};

moment.format("Y/m/d H:i");                   // => 1405/10/05 14:30
moment.format("l j F Y");                     // => شنبه 5 دی 1405
moment.format("%d %B %Y");                    // => 05 دی 1405
moment.format_word("l jS F Y");               // => شنبه پنجم دی یک هزار و چهارصد و پنج
moment.format_in(&Locale::ENGLISH, "l jS F Y"); // => Saturday 5th Dey 1405
to_persian_digits(&moment.format("Y/m/d"));   // => ۱۴۰۵/۱۰/۰۵
number_to_words(1_250_000, &Locale::PERSIAN); // => یک میلیون و دویست و پنجاه هزار
```

The dates, their conversion, and their formatting also work in a Rust program that isn't a Laravel application. There, add the package with one database feature, which Laravel needs to compile: `cargo add laravel-jalali --features database-sqlite`. [More about converting dates](../convert/)

Do you write Go? See [Jalali dates in Golang](../go/).

