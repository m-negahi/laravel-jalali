<p align="center">
  <a href="https://m-negahi.github.io/laravel-jalali/"><img src="docs/images/banner.jpg" alt="laravel-jalali: Jalali dates for Laravel in Go, Rust, and PHP. The picture shows the days of 1405, one row for each month." width="100%"></a>
</p>

<p align="center">
  <a href="https://m-negahi.github.io/laravel-jalali/"><b>Documentation</b></a> &nbsp; <a href="https://m-negahi.github.io/laravel-jalali/go/"><b>Laravel Go</b></a> &nbsp; <a href="https://m-negahi.github.io/laravel-jalali/rust/"><b>Laravel Rust</b></a> &nbsp; <a href="https://m-negahi.github.io/laravel-jalali/php/"><b>Laravel PHP</b></a> &nbsp; <a href="README.fa.md"><b>فارسی</b></a> &nbsp; <a href="rust/README.md"><b>Rust crate</b></a>
</p>

# Laravel Jalali Date: Shamsi (Persian) calendar for PHP, Golang, and Rust

A Jalali (Shamsi, Persian, Iranian) date package for [Laravel Go](https://github.com/laravel/go-framework) (Golang), [Laravel Rust](https://github.com/laravel/rust-framework), and [Laravel for PHP](https://github.com/laravel/framework), versions 10 to 13. The same features and the same names in every language, built for production systems.

- **Models:** a Jalali field type replaces the accessor and the mutator.
- **Validation:** 19 rules, with Persian and Arabic messages.
- **Queries:** filter or count by a Jalali day, week, month, quarter, or year, and keep using the column's index.
- **Holidays:** Iran's official holidays of 1403 to 1406, working days, and a list that you can change without a new version.
- **Views and JSON:** <span dir="rtl">5 دی 1405</span>, <span dir="rtl">3 دقیقه قبل</span>, or any layout with PHP's date letters.
- **Eight languages**, Persian and Arabic digits, and numbers in words.

## How it works

<img src="docs/images/flow-en.png" alt="A form sends ۱۴۰۵/۱۰/۰۵, the model holds 1405-10-05, the database stores 2026-12-26, and the page shows شنبه ۵ دی ۱۴۰۵." width="100%">

## Install

| | |
| --- | --- |
| **Go** | `go get github.com/m-negahi/laravel-jalali` |
| **Rust** | `cargo add laravel-jalali` |
| **PHP** | `composer require m-negahi/laravel-jalali` |

Then list the package in your application. Laravel for PHP finds it by itself.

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

**PHP**

```php
// Nothing to do: Laravel finds the package by itself.
// For a file with its settings: php artisan vendor:publish --tag=jalali-config
```

## Models

The field's type is the accessor and the mutator. The database keeps an ordinary Gregorian column.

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

**PHP**

```php
use Illuminate\Database\Eloquent\Model;
use Negahi\Jalali\JalaliDate;
use Negahi\Jalali\JalaliDateTime;

class User extends Model
{
    protected $fillable = ['name', 'birthday', 'paid_at'];

    protected $casts = [
        'birthday' => JalaliDate::class,    // DATE, may be NULL
        'paid_at' => JalaliDateTime::class, // TIMESTAMP
    ];
}
```

Laravel Go fills in `CreatedAt` and `UpdatedAt` only when they are `time.Time`, so keep that type there. In PHP, the `SerializesJalaliDates` trait makes `created_at` and every date cast Jalali in JSON. `jalali.From(user.CreatedAt)` converts one, and `jalali.JSON(user)` converts them all in a response.

## Validation

**Go**

```go
type StoreBooking struct {
	StartsOn jalali.Date  `json:"starts_on"`
	EndsOn   *jalali.Date `json:"ends_on"`
	Birthday string       `json:"birthday"`
}

func (f *StoreBooking) Rules() validation.Rules {
	return validation.For(f,
		jrule.Field(&f.StartsOn, rule.Required, jrule.TodayOrAfter, jrule.WorkingDay),
		jrule.Field(&f.EndsOn, jrule.AfterOrEqual(&f.StartsOn)),
		jrule.Field(&f.Birthday, rule.Required,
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

**PHP**

```php
use Illuminate\Foundation\Http\FormRequest;
use Negahi\Jalali\JalaliRule;

class StoreBooking extends FormRequest
{
    public function rules(): array
    {
        return [
            'starts_on' => ['required', JalaliRule::date(), JalaliRule::todayOrAfter(), JalaliRule::workingDay()],
            'ends_on' => ['nullable', JalaliRule::date(), JalaliRule::afterOrEqual('starts_on')],
            'birthday' => ['required', JalaliRule::format('d/m/Y'), JalaliRule::minAge(18)->layout('d/m/Y')],

            // Each rule has a name too.
            'paid_at' => 'nullable|jalali_datetime|jalali_past',
        ];
    }
}
```

| Go | Rust | PHP: `JalaliRule::` | Requires |
| --- | --- | --- | --- |
| `Date`, `DateTime`, `Format("d/m/Y")` | `date()`, `datetime()`, `format(["d/m/Y"])` | `date()`, `dateTime()`, `format('d/m/Y')` | A real Jalali date, with a time, or in a layout |
| `After(x)`, `AfterOrEqual(x)` | `after(x)`, `after_or_equal(x)` | `after(x)`, `afterOrEqual(x)` | A date after `x`, or from `x` |
| `Before(x)`, `BeforeOrEqual(x)` | `before(x)`, `before_or_equal(x)` | `before(x)`, `beforeOrEqual(x)` | A date before `x`, or up to `x` |
| `Equal(x)`, `NotEqual(x)`, `Between(x, y)` | `equal(x)`, `not_equal(x)`, `between(x, y)` | `equal(x)`, `notEqual(x)`, `between(x, y)` | A date by another one |
| `AfterToday`, `TodayOrAfter`, `BeforeToday`, `TodayOrBefore` | `after_today()`, `today_or_after()`, `before_today()`, `today_or_before()` | `afterToday()`, `todayOrAfter()`, `beforeToday()`, `todayOrBefore()` | A date by today's |
| `Future`, `Past` | `future()`, `past()` | `future()`, `past()` | A moment by now |
| `WorkingDay` | `working_day()` | `workingDay()` | A day that is neither in the weekend nor a holiday |
| `MinAge(18)`, `MaxAge(60)` | `min_age(18)`, `max_age(60)` | `minAge(18)`, `maxAge(60)` | A birthday |

`x` is another field, a date as text, or a date.

## Dates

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

**PHP**

```php
use Negahi\Jalali\Jalali;

$moment->format('Y/m/d H:i');              // 1405/10/05 14:30
$moment->format('l j F Y');                // شنبه 5 دی 1405
$moment->format('%d %B %Y');               // 05 دی 1405
$moment->formatWord('l jS F Y');           // شنبه پنجم دی یک هزار و چهارصد و پنج
$moment->format('l jS F Y', 'en');         // Saturday 5th Dey 1405
jdigits($moment->format('Y/m/d'));         // ۱۴۰۵/۱۰/۰۵
Jalali::numberToWords(1250000);            // یک میلیون و دویست و پنجاه هزار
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
jalali.D(1405, 6, 31).AddMonths(1)  // 1405-07-30
jalali.D(1403, 12, 30).AddYears(1)  // 1404-12-29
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
jalali!(1405/6/31).add_months(1);  // 1405-07-30
jalali!(1403/12/30).add_years(1);  // 1404-12-29
```

**PHP**

```php
$date->addDays(30);        // 1405-11-05
$date->addMonths(-1);      // 1405-09-05
$date->addYears(1);        // 1406-10-05
$date->withDay(1);         // 1405-10-01
$date->startOfWeek();      // 1405-10-05
$date->endOfMonth();       // 1405-10-30
$date->startOfQuarter();   // 1405-10-01
$date->endOfYear();        // 1405-12-29

// A month or a year later stops at the end of a shorter month.
JalaliDate::of(1405, 6, 31)->addMonths(1);  // 1405-07-30
JalaliDate::of(1403, 12, 30)->addYears(1);  // 1404-12-29
```

## Queries by Jalali month

**Go**

```go
mehr := jalali.MonthPeriod(1405, 7)

orders, err := model.Query[Order]().
	Scope(jalali.Within[Order]("created_at", mehr)).
	Get(ctx)

// A DATE column works the same way
shipped, err := model.Query[Order]().
	Scope(jalali.Within[Order]("shipped_on", mehr)).
	Get(ctx)
```

**Rust**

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

**PHP**

```php
use Negahi\Jalali\Period;

$mehr = Period::month(1405, 7);

$orders = Order::query()->tap($mehr->within('created_at'))->get();

// A column with a date cast works the same way
$shipped = Order::query()->tap($mehr->within('shipped_on'))->get();
```

Count a year's records by month, in one query:

**Go**

```go
sales, err := jalali.CountByMonth(ctx, model.Query[Order](), "created_at", 1405)

sales[0]  // the orders of Farvardin
sales[11] // the orders of Esfand
```

**Rust**

```rust
use laravel_jalali::count_by_month;

let sales = count_by_month(Order::query(), Order::created_at, 1405).await?;

sales[0];  // the orders of Farvardin
sales[11]; // the orders of Esfand
```

**PHP**

```php
use Negahi\Jalali\Period;

$sales = Period::countByMonth(Order::query(), 'created_at', 1405);

$sales[1];  // the orders of Farvardin
$sales[12]; // the orders of Esfand
```

## Official holidays and working days

**Go**

```go
jalali.D(1405, 10, 16).IsHoliday()    // true
jalali.D(1405, 10, 16).Holiday()      // مبعث پیامبر اکرم (ص)
jalali.D(1405, 10, 16).IsWorkingDay() // false
```

**Rust**

```rust
jalali!(1405/10/16).is_holiday();     // true
jalali!(1405/10/16).is_working_day(); // false
jalali!(1405/10/16).holiday();        // Some("مبعث پیامبر اکرم (ص)")
```

**PHP**

```php
JalaliDate::of(1405, 10, 16)->isHoliday();    // true
JalaliDate::of(1405, 10, 16)->holiday();      // مبعث پیامبر اکرم (ص)
JalaliDate::of(1405, 10, 16)->isWorkingDay(); // false
```

**Go**

```go
// 16 Dey is a holiday, and 17 and 18 Dey are the weekend.
jalali.D(1405, 10, 15).AddWorkingDays(1)  // 1405-10-19
jalali.D(1405, 10, 19).AddWorkingDays(-1) // 1405-10-15

jalali.MonthPeriod(1405, 10).WorkingDays() // 20
jalali.MonthPeriod(1405, 10).Holidays()    // the date and the name of each
```

**Rust**

```rust
// 16 Dey is a holiday, and 17 and 18 Dey are the weekend.
jalali!(1405/10/15).add_working_days(1);  // 1405-10-19
jalali!(1405/10/19).add_working_days(-1); // 1405-10-15

Period::month(1405, 10).working_days(); // 20
Period::month(1405, 10).holidays();     // the date and the name of each
```

**PHP**

```php
// 16 Dey is a holiday, and 17 and 18 Dey are the weekend.
JalaliDate::of(1405, 10, 15)->addWorkingDays(1);  // 1405-10-19
JalaliDate::of(1405, 10, 19)->addWorkingDays(-1); // 1405-10-15

Period::month(1405, 10)->workingDays(); // 20
Period::month(1405, 10)->holidays();    // the date and the name of each
```

A year's holidays can change. Add or remove a day in a JSON file that `JALALI_HOLIDAYS` names, or in code. [More about holidays](https://m-negahi.github.io/laravel-jalali/holidays/)

**Go**

```go
err := jalali.SetHolidays(map[jalali.Date]string{
	jalali.D(1406, 2, 5):  "سالگرد شرکت", // a day off to add
	jalali.D(1406, 1, 14): "",            // a holiday to remove
})
```

**Rust**

```rust
use laravel_jalali::{jalali, set_holidays};

set_holidays([
    (jalali!(1406/2/5), "سالگرد شرکت"), // a day off to add
    (jalali!(1406/1/14), ""),           // a holiday to remove
]);
```

**PHP**

```php
use Negahi\Jalali\Jalali;

Jalali::setHolidays([
    '1406-02-05' => 'سالگرد شرکت', // a day off to add
    '1406-01-14' => null,          // a holiday to remove
]);
```

## Views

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

**PHP**

```html
{{ jdate($order->created_at) }}                  <!-- 5 دی 1405 -->
{{ jdate($order->created_at, 'Y/m/d H:i') }}     <!-- 1405/10/05 14:30 -->
{{ jago($order->created_at) }}                   <!-- 3 دقیقه قبل -->
{{ jwords($order->created_at) }}                 <!-- شنبه پنجم دی یک هزار و چهارصد و پنج -->
{{ jdigits(jdate($order->created_at)) }}         <!-- ۵ دی ۱۴۰۵ -->
```

## Documentation

<a href="https://m-negahi.github.io/laravel-jalali/"><img src="docs/images/site-en.png" alt="The first page of the documentation, with a calendar that shows a day in both calendars, its code, and its text" width="100%"></a>

The [full guide](https://m-negahi.github.io/laravel-jalali/) covers parsing, comparing, languages, settings, and tests, for Go, Rust, and PHP, in English and [Persian](https://m-negahi.github.io/laravel-jalali/fa/). Its calendar converts any day.

## Reliability

What a production system can count on:

- **No hidden state.** Dates never change in place, and a request's time zone and language are arguments. One request can't change the dates of another.
- **No silent surprises.** Creating or reading a day that isn't in the calendar is an error, never a neighbouring day. A Gregorian date in a Jalali field is refused.
- **Your data stays standard.** Columns are Gregorian `DATE` and `TIMESTAMP`, so reports, replicas, and other services read them without this package.
- **Checked in the open.** The tests run on SQLite, PostgreSQL, and MySQL, in Go, Rust, and PHP, for every push.

The edges of the calendar have one answer, the same in every language:

| | Result |
| --- | --- |
| A year after 1403/12/30 | 1404/12/29 |
| A month after 1405/06/31 | 1405/07/30 |
| Whole months from 30 Mehr to 1 Aban | 0 |
| Whole years from 1403/12/30 to 1404/12/29 | 1 |
| `1404/12/30` | An error: 1404 isn't a leap year |
| `2026-10-05` as a Jalali date | An error |
| A birthday on 30 Esfand, in a common year | 29 Esfand |

## Tests

```shell
go test ./...
cd rust && cargo test
composer install && composer test
```

They check every leap year from 1300 to 1450, every month of the years 1 to 9376, and the years 1200 to 1501 against ICU's Persian calendar. They use SQLite. Set `JALALI_TEST_POSTGRES_URL` and `JALALI_TEST_MYSQL_URL` to an empty database to use those too, and `JALALI_TEST_DATABASE_URL` for PHP.

To change the documentation, edit the Markdown files in `tools/docs`. Then run `npm install`, `npm run check` to test the code in them, and `npm run build`.

## Contributing

Bugs, ideas, and pull requests are welcome, in English or Persian: see [CONTRIBUTING.md](CONTRIBUTING.md). A coding agent finds the rules of this repository in [AGENTS.md](AGENTS.md), and a [skill](.agents/skills/laravel-jalali/SKILL.md) teaches it to use the package in [your application](https://m-negahi.github.io/laravel-jalali/ai/).

## License

Made by [Morteza Negahi](https://github.com/m-negahi). MIT. [LICENSE](LICENSE) has the notices of the data it includes. The fonts in `docs/fonts` have the SIL Open Font License.
