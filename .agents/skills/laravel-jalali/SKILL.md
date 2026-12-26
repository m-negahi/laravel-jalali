---
name: laravel-jalali
description: Use when a Laravel application, in Go, Rust, or PHP, reads, stores, validates, queries, or shows Jalali (Shamsi, Persian, Iranian) dates, or needs Iran's official holidays and working days.
---

# Jalali dates with laravel-jalali

The package has the same features in Go (`github.com/m-negahi/laravel-jalali`), Rust (`laravel-jalali`), and PHP (`m-negahi/laravel-jalali`, for Laravel 10 to 13). Use only the examples of your application's language.

## Rules

- Keep Gregorian `DATE` and `TIMESTAMP` columns. Never store a Jalali date as text, and never add a second column for it.
- Give the model's field a Jalali type. Don't write an accessor, a mutator, or a conversion in a handler.
- Never compute Jalali months, leap years, or month lengths by hand. Use the methods here.
- To read a Jalali month or year, use a period in the query. Don't load the records and filter them in code.
- In Laravel Go, `CreatedAt` and `UpdatedAt` stay `time.Time`, because Laravel fills in only that type. Convert them where they are shown.
- In PHP, pass a `JalaliDate` or `JalaliDateTime` to `where`, `firstOrCreate`, `upsert`, and `Rule::unique()->where()`, never Jalali text, because Laravel doesn't cast the values there. `(string) $date` is Gregorian: use `format()` or `toJalali()` for people.
- In PHP, use `JalaliRule` or the `jalali_*` rules. Laravel's own `date`, `after`, and `before` read a Jalali date as a Gregorian one.
- A day that doesn't exist, such as 1404/12/30, is an error. Handle it, or let validation refuse it.
- Only the holidays of 1403 to 1406 are complete. For another year, or for a day off that the government announced, change the list.

## Install

```sh
go get github.com/m-negahi/laravel-jalali
```

```sh
cargo add laravel-jalali
```

```sh
composer require m-negahi/laravel-jalali
```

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

```php
// Nothing to do: Laravel finds the package by itself.
// For a file with its settings: php artisan vendor:publish --tag=jalali-config
```

## Models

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

```go
func Register(ctx context.Context) error {
	birthday, err := jalali.ParseDate("۱۳۷۰/۰۵/۱۲")
	if err != nil {
		return err
	}
	user := User{Name: "Sara", Birthday: &birthday, PaidAt: jalali.Now(ctx)}
	if err := model.Create(ctx, &user); err != nil { // stores 1991-08-03
		return err
	}

	birthday = birthday.AddYears(1)
	return model.Save(ctx, &user) // stores 1992-08-03
}
```

```rust
use laravel::model::{create, update};
use laravel_jalali::{JalaliDate, JalaliDateTime};

async fn register() -> laravel::Result<()> {
    let birthday = JalaliDate::parse("۱۳۷۰/۰۵/۱۲")?;
    let mut user = create!(User {
        name: "Sara",
        birthday: birthday, // stores 1991-08-03
        paid_at: JalaliDateTime::now(),
    })
    .await?;

    update!(user { birthday: birthday.add_years(1) }).await?; // stores 1992-08-03

    Ok(())
}
```

```php
$user = User::create([
    'name' => 'Sara',
    'birthday' => '۱۳۷۰/۰۵/۱۲', // stores 1991-08-03
    'paid_at' => jalali(),      // now
]);

$user->birthday->format('j F Y'); // 12 مرداد 1370
$user->birthday->age();

$user->update(['birthday' => $user->birthday->addYears(1)]); // stores 1992-08-03
```

```go
paid := jalali.From(order.CreatedAt)       // from time.Time
day := jalali.FromDate(order.ShippedOn)    // from date.Date

paid.Time()     // back to time.Time
day.Gregorian() // back to date.Date
```

```rust
use laravel_jalali::ToJalali;

let paid = order.created_at.to_jalali();  // from Timestamp
let day = order.shipped_on.to_jalali();   // from civil::Date

paid.timestamp(); // back to Timestamp
day.gregorian();  // back to civil::Date
```

```php
$paid = jalali($order->created_at); // from Carbon

$paid->format('Y/m/d H:i');
$paid->toCarbon();                  // back to Carbon
$paid->date->toGregorian();         // 2026-12-26
```

## Validation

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

## Dates

```go
date := jalali.D(1405, 10, 5)                                // a date you know is real
date, err := jalali.NewDate(1405, 10, 5)                     // or an error
moment, err := jalali.NewDateTime(1405, 10, 5, 14, 30, 0)

jalali.Now(ctx)
jalali.Today(ctx)
date.At(14, 30, 0)
date.StartOfDay()
```

```rust
use laravel_jalali::{JalaliDate, JalaliDateTime, jalali};

let date = jalali!(1405/10/5);                               // a date you know is real
let date = JalaliDate::new(1405, 10, 5)?;                    // or an error
let moment = JalaliDateTime::new(1405, 10, 5, 14, 30, 0)?;

JalaliDateTime::now();
JalaliDate::today();
date.at(14, 30, 0)?;
date.start_of_day();
```

```php
use Negahi\Jalali\JalaliDate;
use Negahi\Jalali\JalaliDateTime;

$date = JalaliDate::of(1405, 10, 5);                 // or an InvalidDateException
$moment = JalaliDateTime::of(1405, 10, 5, 14, 30);

JalaliDateTime::now();
JalaliDate::today();
$date->at(14, 30);
$date->startOfDay();
```

```go
jalali.Parse("1405/10/05 14:30")
jalali.Parse("۵ دی ۱۴۰۵")
jalali.Parse("1405-10-05T14:30:00+03:30")
jalali.ParseFormat("d/m/Y", "05/10/1405")

jalali.Parse("1404/12/30") // error: Esfand 1404 has 29 days
jalali.Parse("2026-12-26") // error: a Gregorian date
```

```rust
JalaliDateTime::parse("1405/10/05 14:30")?;
JalaliDateTime::parse("۵ دی ۱۴۰۵")?;
JalaliDateTime::parse("1405-10-05T14:30:00+03:30")?;
JalaliDateTime::parse_format("d/m/Y", "05/10/1405")?;

assert!(JalaliDateTime::parse("1404/12/30").is_err()); // Esfand 1404 has 29 days
assert!(JalaliDateTime::parse("2026-12-26").is_err()); // a Gregorian date
```

```php
JalaliDateTime::parse('1405/10/05 14:30');
JalaliDateTime::parse('۵ دی ۱۴۰۵');
JalaliDateTime::parse('1405-10-05T14:30:00+03:30');
JalaliDateTime::parseFormat('d/m/Y', '05/10/1405');

JalaliDateTime::tryParse('1404/12/30'); // null: Esfand 1404 has 29 days
JalaliDateTime::tryParse('2026-12-26'); // null: a Gregorian date
```

```go
date.AddDays(30)          // => 1405-11-05
date.AddMonths(-1)        // => 1405-09-05
date.AddYears(1)          // => 1406-10-05
date.WithDay(1)           // => 1405-10-01
date.StartOfWeek()        // => 1405-10-05
date.EndOfMonth()         // => 1405-10-30
date.StartOfQuarter()     // => 1405-10-01
date.EndOfYear()          // => 1405-12-29

// A month or a year later stops at the end of a shorter month.
jalali.D(1405, 6, 31).AddMonths(1)  // => 1405-07-30
jalali.D(1403, 12, 30).AddYears(1)  // => 1404-12-29
```

```rust
date.add_days(30);        // => 1405-11-05
date.add_months(-1);      // => 1405-09-05
date.add_years(1);        // => 1406-10-05
date.with_day(1);         // => 1405-10-01
date.start_of_week();     // => 1405-10-05
date.end_of_month();      // => 1405-10-30
date.start_of_quarter();  // => 1405-10-01
date.end_of_year();       // => 1405-12-29

// A month or a year later stops at the end of a shorter month.
jalali!(1405/6/31).add_months(1);  // => 1405-07-30
jalali!(1403/12/30).add_years(1);  // => 1404-12-29
```

```php
$date->addDays(30);        // => 1405-11-05
$date->addMonths(-1);      // => 1405-09-05
$date->addYears(1);        // => 1406-10-05
$date->withDay(1);         // => 1405-10-01
$date->startOfWeek();      // => 1405-10-05
$date->endOfMonth();       // => 1405-10-30
$date->startOfQuarter();   // => 1405-10-01
$date->endOfYear();        // => 1405-12-29

// A month or a year later stops at the end of a shorter month.
JalaliDate::of(1405, 6, 31)->addMonths(1);  // => 1405-07-30
JalaliDate::of(1403, 12, 30)->addYears(1);  // => 1404-12-29
```

```go
nowruz := jalali.D(1406, 1, 1)

date.Before(nowruz)                       // => true
date.Between(date.AddDays(-1), nowruz)    // => true
date.DiffInDays(nowruz)                   // => 85
date.DiffInWeeks(nowruz)                  // => 12
date.DiffInMonths(nowruz)                 // => 2
nowruz.DiffInDays(date)                   // => -85
date.StartOfDay().DiffForHumans(nowruz.StartOfDay()) // => 2 ماه قبل
```

```rust
let nowruz = jalali!(1406/1/1);

date < nowruz;                            // => true
date.is_between(date.add_days(-1), nowruz); // => true
date.diff_in_days(nowruz);                // => 85
date.diff_in_weeks(nowruz);               // => 12
date.diff_in_months(nowruz);              // => 2
nowruz.diff_in_days(date);                // => -85
date.start_of_day().diff_for_humans(&nowruz.start_of_day()); // => 2 ماه قبل
```

```php
$nowruz = JalaliDate::of(1406, 1, 1);

$date < $nowruz;                             // => true
$date->isBetween($date->addDays(-1), $nowruz); // => true
$date->diffInDays($nowruz);                  // => 85
$date->diffInWeeks($nowruz);                 // => 12
$date->diffInMonths($nowruz);                // => 2
$nowruz->diffInDays($date);                  // => -85
$date->startOfDay()->forHumans(other: $nowruz->startOfDay()); // => 2 ماه قبل
```

```go
order.PaidAt.ForHumans(ctx)   // 3 دقیقه قبل
order.PaidAt.IsToday(ctx)
order.PaidAt.IsPast(ctx)
user.Birthday.Age(ctx)
user.Birthday.IsBirthday(jalali.Today(ctx))
due.IsCurrentWeek(ctx)
due.IsNextMonth(ctx)
```

```rust
order.paid_at.for_humans();   // 3 دقیقه قبل
order.paid_at.is_today();
order.paid_at.is_past();
birthday.age();
birthday.is_birthday(JalaliDate::today());
due.is_current_week();
due.is_next_month();
```

```php
$user->paid_at->forHumans();   // 3 دقیقه قبل
$user->paid_at->isToday();
$user->paid_at->isPast();
$user->birthday->age();
$user->birthday->isBirthday(JalaliDate::today());
$due->isCurrentWeek();
$due->isNextMonth();
```

## Formatting

The letters are those of PHP's `date`.

```go
moment.Format("Y/m/d H:i")                    // => 1405/10/05 14:30
moment.Format("l j F Y")                      // => شنبه 5 دی 1405
moment.Format("%d %B %Y")                     // => 05 دی 1405
moment.FormatWord("l jS F Y")                 // => شنبه پنجم دی یک هزار و چهارصد و پنج
moment.FormatIn(jalali.English, "l jS F Y")   // => Saturday 5th Dey 1405
jalali.ToPersianDigits(moment.Format("Y/m/d")) // => ۱۴۰۵/۱۰/۰۵
jalali.NumberToWords(1250000, jalali.Persian) // => یک میلیون و دویست و پنجاه هزار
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

```php
use Negahi\Jalali\Jalali;

$moment->format('Y/m/d H:i');              // => 1405/10/05 14:30
$moment->format('l j F Y');                // => شنبه 5 دی 1405
$moment->format('%d %B %Y');               // => 05 دی 1405
$moment->formatWord('l jS F Y');           // => شنبه پنجم دی یک هزار و چهارصد و پنج
$moment->format('l jS F Y', 'en');         // => Saturday 5th Dey 1405
jdigits($moment->format('Y/m/d'));         // => ۱۴۰۵/۱۰/۰۵
Jalali::numberToWords(1250000);            // => یک میلیون و دویست و پنجاه هزار
```

## Queries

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

```php
use Negahi\Jalali\Period;

$mehr = Period::month(1405, 7);

$orders = Order::query()->tap($mehr->within('created_at'))->get();

// A column with a date cast works the same way
$shipped = Order::query()->tap($mehr->within('shipped_on'))->get();
```

```go
sales, err := jalali.CountByMonth(ctx, model.Query[Order](), "created_at", 1405)

sales[0]  // the orders of Farvardin
sales[11] // the orders of Esfand
```

```rust
use laravel_jalali::count_by_month;

let sales = count_by_month(Order::query(), Order::created_at, 1405).await?;

sales[0];  // the orders of Farvardin
sales[11]; // the orders of Esfand
```

```php
use Negahi\Jalali\Period;

$sales = Period::countByMonth(Order::query(), 'created_at', 1405);

$sales[1];  // the orders of Farvardin
$sales[12]; // the orders of Esfand
```

## Holidays and working days

```go
jalali.D(1405, 10, 16).IsHoliday()    // => true
jalali.D(1405, 10, 16).Holiday()      // => مبعث پیامبر اکرم (ص)
jalali.D(1405, 10, 16).IsWorkingDay() // => false
```

```rust
jalali!(1405/10/16).is_holiday();     // => true
jalali!(1405/10/16).is_working_day(); // => false
jalali!(1405/10/16).holiday();        // Some("مبعث پیامبر اکرم (ص)")
```

```php
JalaliDate::of(1405, 10, 16)->isHoliday();    // => true
JalaliDate::of(1405, 10, 16)->holiday();      // => مبعث پیامبر اکرم (ص)
JalaliDate::of(1405, 10, 16)->isWorkingDay(); // => false
```

```go
// 16 Dey is a holiday, and 17 and 18 Dey are the weekend.
jalali.D(1405, 10, 15).AddWorkingDays(1)  // => 1405-10-19
jalali.D(1405, 10, 19).AddWorkingDays(-1) // => 1405-10-15

jalali.MonthPeriod(1405, 10).WorkingDays() // => 20
jalali.MonthPeriod(1405, 10).Holidays()    // the date and the name of each
```

```rust
// 16 Dey is a holiday, and 17 and 18 Dey are the weekend.
jalali!(1405/10/15).add_working_days(1);  // => 1405-10-19
jalali!(1405/10/19).add_working_days(-1); // => 1405-10-15

Period::month(1405, 10).working_days(); // => 20
Period::month(1405, 10).holidays();     // the date and the name of each
```

```php
// 16 Dey is a holiday, and 17 and 18 Dey are the weekend.
JalaliDate::of(1405, 10, 15)->addWorkingDays(1);  // => 1405-10-19
JalaliDate::of(1405, 10, 19)->addWorkingDays(-1); // => 1405-10-15

Period::month(1405, 10)->workingDays(); // => 20
Period::month(1405, 10)->holidays();    // the date and the name of each
```

```go
err := jalali.SetHolidays(map[jalali.Date]string{
	jalali.D(1406, 2, 5):  "سالگرد شرکت", // a day off to add
	jalali.D(1406, 1, 14): "",            // a holiday to remove
})
```

```rust
use laravel_jalali::{jalali, set_holidays};

set_holidays([
    (jalali!(1406/2/5), "سالگرد شرکت"), // a day off to add
    (jalali!(1406/1/14), ""),           // a holiday to remove
]);
```

```php
use Negahi\Jalali\Jalali;

Jalali::setHolidays([
    '1406-02-05' => 'سالگرد شرکت', // a day off to add
    '1406-01-14' => null,          // a holiday to remove
]);
```

## Views

```go
{{jdate .CreatedAt}}                 <!-- 5 دی 1405 -->
{{jdate "Y/m/d H:i" .CreatedAt}}     <!-- 1405/10/05 14:30 -->
{{jago .CreatedAt}}                  <!-- 3 دقیقه قبل -->
{{jwords "l jS F Y" .CreatedAt}}     <!-- شنبه پنجم دی یک هزار و چهارصد و پنج -->
{{jdate .CreatedAt | jdigits}}       <!-- ۵ دی ۱۴۰۵ -->
```

```rust
{{ order.created_at|jdate }}                  <!-- 5 دی 1405 -->
{{ order.created_at|jdate("Y/m/d H:i") }}     <!-- 1405/10/05 14:30 -->
{{ order.created_at|jago }}                   <!-- 3 دقیقه قبل -->
{{ order.created_at|jwords("l jS F Y") }}     <!-- شنبه پنجم دی یک هزار و چهارصد و پنج -->
{{ order.created_at|jdate|jdigits }}          <!-- ۵ دی ۱۴۰۵ -->
```

```php
{{ jdate($order->created_at) }}                  <!-- 5 دی 1405 -->
{{ jdate($order->created_at, 'Y/m/d H:i') }}     <!-- 1405/10/05 14:30 -->
{{ jago($order->created_at) }}                   <!-- 3 دقیقه قبل -->
{{ jwords($order->created_at) }}                 <!-- شنبه پنجم دی یک هزار و چهارصد و پنج -->
{{ jdigits(jdate($order->created_at)) }}         <!-- ۵ دی ۱۴۰۵ -->
```

## Tests

```go
func TestNewYear(t *testing.T) {
	client := laraveltest.New(t, Options())
	client.TravelTo(jalali.D(1405, 1, 1).At(9, 0, 0).Time())

	if today := jalali.Today(client.Context()); today != jalali.D(1405, 1, 1) {
		t.Errorf("today is %v", today)
	}
}
```

```rust
use laravel::Application;
use laravel_jalali::{JalaliDate, jalali};

#[laravel::test]
async fn new_year(app: Application) -> laravel::Result<()> {
    app.travel_to(jalali!(1405/1/1).at(9, 0, 0)?.timestamp());

    assert_eq!(JalaliDate::today().to_string(), "1405-01-01");

    Ok(())
}
```

```php
use Negahi\Jalali\JalaliDate;
use Tests\TestCase;

class NewYearTest extends TestCase
{
    public function test_new_year(): void
    {
        $this->travelTo(JalaliDate::of(1405, 1, 1)->at(9)->toCarbon());

        $this->assertSame('1405-01-01', JalaliDate::today()->toJalali());
    }
}
```

## More

Every page of the guide as one Markdown file: https://m-negahi.github.io/laravel-jalali/llms-full.txt
