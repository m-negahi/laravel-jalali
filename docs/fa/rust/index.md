# تاریخ شمسی در راست (Rust) با لاراول راست

تاریخ شمسی (جلالی) در برنامه‌ای که با لاراول راست و زبان راست (Rust) نوشته‌اید: نصب پکیج و استفاده از آن در مدل، فرم و کوئری.

## نصب

```sh
cargo add laravel-jalali
```

به Rust 1.99 یا جدیدتر و Laravel Rust 0.5 نیاز دارد. آن را به برنامه معرفی کنید تا آمادهٔ کار شود:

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

## تاریخ شمسی در مدل

`JalaliDate` و `JalaliDateTime` نوع فیلدهای مدل هستند. ستون‌های پایگاه داده همان تاریخ میلادی معمولی می‌مانند. [بیشتر دربارهٔ مدل‌ها](../models/)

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

## بررسی تاریخ در فرم

[همهٔ قانون‌ها](../validation/#rules) رقم‌های فارسی و لاتین را می‌خوانند.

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

## کوئری یک ماه شمسی

ماه به یک بازهٔ میلادی تبدیل می‌شود، پس ایندکس ستون استفاده می‌شود. [بیشتر دربارهٔ کوئری‌ها](../queries/)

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

## تبدیل و قالب‌بندی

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

تاریخ‌ها، تبدیل و قالب‌بندی در یک برنامهٔ Rust بدون لاراول هم کار می‌کنند. آنجا پکیج را با یک قابلیت پایگاه داده اضافه کنید که لاراول برای کامپایل لازم دارد: `cargo add laravel-jalali --features database-sqlite`. [بیشتر دربارهٔ تبدیل تاریخ](../convert/)

با Go کار می‌کنید؟ [تاریخ شمسی در لاراول گو](../go/) را ببینید.

