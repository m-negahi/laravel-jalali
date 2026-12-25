<p align="center">
  <a href="https://m-negahi.github.io/laravel-jalali/fa/"><img src="docs/images/banner.png" alt="laravel-jalali: تاریخ شمسی برای لاراول گو و لاراول راست. تصویر روزهای سال ۱۴۰۵ را نشان می‌دهد و هر ردیف یک ماه است." width="100%"></a>
</p>

<p align="center">
  <a href="https://m-negahi.github.io/laravel-jalali/fa/"><b>مستندات</b></a> &nbsp; <a href="README.md"><b>English</b></a>
</p>

<div dir="rtl">

تاریخ شمسی (جلالی) برای [لاراول گو](https://github.com/laravel/go-framework) و [لاراول راست](https://github.com/laravel/rust-framework). این پکیج همان کاری را می‌کند که [ورتا](https://github.com/hekmatinasser/verta) برای لاراول PHP می‌کند، با امکانات و نام‌های یکسان در هر دو زبان.

- **مدل:** نوع فیلد شمسی جای accessor و mutator را می‌گیرد.
- **اعتبارسنجی:** ۱۹ قانون با پیام فارسی و عربی.
- **کوئری:** فیلتر بر اساس روز، هفته، ماه، فصل یا سال شمسی، بدون از دست دادن ایندکس ستون.
- **خروجی JSON و نما:** «5 دی 1405»، «3 دقیقه قبل» یا هر قالبی با حروف تابع `date` در PHP.
- **هشت زبان**، رقم فارسی و عربی، و عدد به حروف.

## چطور کار می‌کند

</div>

<img src="docs/images/flow-fa.png" alt="فرم ۱۴۰۵/۱۰/۰۵ را می‌فرستد، مدل 1405-10-05 را نگه می‌دارد، پایگاه داده 2026-12-26 را ذخیره می‌کند و صفحه شنبه ۵ دی ۱۴۰۵ را نشان می‌دهد." width="100%">

<div dir="rtl">

## نصب

</div>

| | |
| --- | --- |
| **Go** | `go get github.com/m-negahi/laravel-jalali` |
| **Rust** | `cargo add laravel-jalali` |

<div dir="rtl">

سپس پکیج را به برنامه اضافه کنید.

</div>

**Go**

```go
import (
	laravel "go.laravel.com"

	jalali "github.com/m-negahi/laravel-jalali"
)

func Options() laravel.Options {
	return laravel.Options{
		Packages: []laravel.Package{jalali.New()},
	}
}
```

**Rust**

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

<div dir="rtl">

## مدل‌ها

نوع فیلد همان accessor و mutator است. در پایگاه داده یک ستون معمولی میلادی می‌ماند.

</div>

**Go**

```go
type User struct {
	model.Model

	ID        int64           `json:"id"`
	Name      string          `json:"name"`
	Birthday  *jalali.Date    `json:"birthday"` // DATE, may be NULL
	PaidAt    jalali.DateTime `json:"paid_at"`  // TIMESTAMP
	CreatedAt time.Time       `json:"-"`
	UpdatedAt time.Time       `json:"-"`
}
```

**Rust**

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

<div dir="rtl">

لاراول گو فیلدهای `CreatedAt` و `UpdatedAt` را فقط وقتی خودش پر می‌کند که از نوع `time.Time` باشند، پس همان نوع را نگه دارید. `jalali.From(user.CreatedAt)` یکی را تبدیل می‌کند و `jalali.JSON(user)` همه را در پاسخ.

## اعتبارسنجی

</div>

**Go**

```go
type StoreBooking struct {
	StartsOn jalali.Date  `json:"starts_on"`
	EndsOn   *jalali.Date `json:"ends_on"`
	Birthday string       `json:"birthday"`
}

func (f *StoreBooking) Rules() validation.Rules {
	return validation.For(f,
		rule.Field(&f.StartsOn, rule.Required, jrule.TodayOrAfter, jrule.WorkingDay).
			Invalid(jrule.InvalidDate),
		rule.Field(&f.EndsOn, jrule.AfterOrEqual(&f.StartsOn)).
			Invalid(jrule.InvalidDate),
		rule.Field(&f.Birthday, rule.Required,
			jrule.Format("d/m/Y"), jrule.MinAge(18).Layout("d/m/Y")),
	)
}
```

**Rust**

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

<div dir="rtl">

| Go | Rust | چه می‌خواهد |
| --- | --- | --- |
| `Date` `DateTime` `Format("d/m/Y")` | `date()` `datetime()` `format(["d/m/Y"])` | تاریخ شمسی واقعی، همراه با ساعت، یا به شکلی مشخص |
| `After(x)` `AfterOrEqual(x)` | `after(x)` `after_or_equal(x)` | تاریخی بعد از `x`، یا از خود `x` به بعد |
| `Before(x)` `BeforeOrEqual(x)` | `before(x)` `before_or_equal(x)` | تاریخی پیش از `x`، یا تا خود `x` |
| `Equal(x)` `NotEqual(x)` `Between(x, y)` | `equal(x)` `not_equal(x)` `between(x, y)` | مقایسه با تاریخی دیگر |
| `AfterToday` `TodayOrAfter` `BeforeToday` `TodayOrBefore` | `after_today()` `today_or_after()` `before_today()` `today_or_before()` | مقایسه با امروز |
| `Future` `Past` | `future()` `past()` | مقایسه با اکنون |
| `WorkingDay` | `working_day()` | روزی که آخر هفته نباشد |
| `MinAge(18)` `MaxAge(60)` | `min_age(18)` `max_age(60)` | تاریخ تولد |

`x` می‌تواند فیلدی دیگر، متن یک تاریخ یا خود تاریخ باشد.

## تاریخ‌ها

</div>

**Go**

```go
moment.Format("Y/m/d H:i")                    // 1405/10/05 14:30
moment.Format("l j F Y")                      // شنبه 5 دی 1405
moment.Format("%d %B %Y")                     // 05 دی 1405
moment.FormatWord("l jS F Y")                 // شنبه پنجم دی یک هزار و چهارصد و پنج
moment.FormatIn(jalali.English, "l jS F Y")   // Saturday 5th Dey 1405
jalali.ToPersianDigits(moment.Format("Y/m/d")) // ۱۴۰۵/۱۰/۰۵
jalali.NumberToWords(1250000, jalali.Persian) // یک میلیون و دویست و پنجاه هزار
```

**Rust**

```rust
use laravel_jalali::{Locale, number_to_words, to_persian_digits};

moment.format("Y/m/d H:i");                   // 1405/10/05 14:30
moment.format("l j F Y");                     // شنبه 5 دی 1405
moment.format("%d %B %Y");                    // 05 دی 1405
moment.format_word("l jS F Y");               // شنبه پنجم دی یک هزار و چهارصد و پنج
moment.format_in(&Locale::ENGLISH, "l jS F Y"); // Saturday 5th Dey 1405
to_persian_digits(&moment.format("Y/m/d"));   // ۱۴۰۵/۱۰/۰۵
number_to_words(1_250_000, &Locale::PERSIAN); // یک میلیون و دویست و پنجاه هزار
```

**Go**

```go
date.AddDays(30)          // 1405-11-05
date.AddMonths(-1)        // 1405-09-05
date.AddYears(1)          // 1406-10-05
date.WithDay(1)           // 1405-10-01
date.StartOfWeek()        // 1405-10-05
date.EndOfMonth()         // 1405-10-30
date.StartOfQuarter()     // 1405-10-01
date.EndOfYear()          // 1405-12-29

// A month or a year later stops at the end of a shorter month.
jalali.MustDate(1405, 6, 31).AddMonths(1)  // 1405-07-30
jalali.MustDate(1403, 12, 30).AddYears(1)  // 1404-12-29
```

**Rust**

```rust
date.add_days(30);        // 1405-11-05
date.add_months(-1);      // 1405-09-05
date.add_years(1);        // 1406-10-05
date.with_day(1);         // 1405-10-01
date.start_of_week();     // 1405-10-05
date.end_of_month();      // 1405-10-30
date.start_of_quarter();  // 1405-10-01
date.end_of_year();       // 1405-12-29

// A month or a year later stops at the end of a shorter month.
JalaliDate::constant(1405, 6, 31).add_months(1);  // 1405-07-30
JalaliDate::constant(1403, 12, 30).add_years(1);  // 1404-12-29
```

<div dir="rtl">

## کوئری بر اساس ماه شمسی

</div>

**Go**

```go
mehr := jalali.MonthPeriod(1405, 7)

// A TIMESTAMP column
orders, err := model.Query[Order]().
	Scope(jalali.Within[Order]("created_at", mehr)).
	Get(ctx)

// A DATE column
shipped, err := model.Query[Order]().
	Scope(jalali.WithinDates[Order]("shipped_on", mehr)).
	Get(ctx)
```

**Rust**

```rust
use laravel_jalali::Period;

let mehr = Period::month(1405, 7);

// A TIMESTAMP column
let orders = Order::query()
    .filter(mehr.within(Order::created_at))
    .get()
    .await?;

// A DATE column
let shipped = Order::query()
    .filter(mehr.within_dates(Order::shipped_on))
    .get()
    .await?;
```

<div dir="rtl">

## نماها

</div>

**Go**

```html
{{jdate .CreatedAt}}                 <!-- 5 دی 1405 -->
{{jdate "Y/m/d H:i" .CreatedAt}}     <!-- 1405/10/05 14:30 -->
{{jago .CreatedAt}}                  <!-- 3 دقیقه قبل -->
{{jwords "l jS F Y" .CreatedAt}}     <!-- شنبه پنجم دی یک هزار و چهارصد و پنج -->
{{jdate .CreatedAt | jdigits}}       <!-- ۵ دی ۱۴۰۵ -->
```

**Rust**

```html
{{ order.created_at|jdate }}                  <!-- 5 دی 1405 -->
{{ order.created_at|jdate("Y/m/d H:i") }}     <!-- 1405/10/05 14:30 -->
{{ order.created_at|jago }}                   <!-- 3 دقیقه قبل -->
{{ order.created_at|jwords("l jS F Y") }}     <!-- شنبه پنجم دی یک هزار و چهارصد و پنج -->
{{ order.created_at|jdate|jdigits }}          <!-- ۵ دی ۱۴۰۵ -->
```

<div dir="rtl">

## مستندات

</div>

<a href="https://m-negahi.github.io/laravel-jalali/fa/"><img src="docs/images/site-fa.png" alt="صفحهٔ مستندات با تقویم سال که یک روز را میان شمسی و میلادی تبدیل می‌کند" width="100%"></a>

<div dir="rtl">

[راهنمای کامل](https://m-negahi.github.io/laravel-jalali/fa/) خواندن از متن، مقایسه، زبان‌ها، تنظیمات، تست و مهاجرت از ورتا را برای Go و Rust توضیح می‌دهد. تقویم آن هر روزی را تبدیل می‌کند.

## بهتر از ورتا

هر دو پکیج با پاسخ‌های ثبت‌شده از ورتا 9.3 تست شده‌اند و فقط جایی فرق دارند که پاسخ ورتا اشتباه است:

| | ورتا | laravel-jalali |
| --- | --- | --- |
| یک سال بعد از 1403/12/30 | 1405/01/01 | 1404/12/29 |
| 1405/06/31 با ماه 7 | 1405/08/01 | 1405/07/30 |
| 46 روز پیش | 2 ماه قبل | 1 ماه قبل |
| 25 سال پیش | 3 دهه قبل | 25 سال قبل |
| ماه‌های میان 30 مهر و 1 آبان | 1 | 0 |
| `2026-10-05` به‌جای تاریخ شمسی | سال 2647 | رد می‌شود |

## تست

</div>

```shell
go test ./...
cd rust && cargo test
```

<div dir="rtl">

تست‌ها همهٔ سال‌های کبیسه از ۱۳۰۰ تا ۱۴۵۰، همهٔ ماه‌های سال ۱ تا ۹۳۷۶، و سال‌های ۱۲۰۰ تا ۱۵۰۱ را در برابر تقویم فارسی ICU بررسی می‌کنند.

## مجوز

MIT. نام ماه‌ها و روزها از ورتا آمده است. فونت‌های پوشهٔ `docs/fonts` مجوز SIL Open Font License دارند.

</div>
