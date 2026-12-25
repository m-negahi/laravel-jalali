# laravel-jalali

Jalali (Shamsi, Persian, Iranian) dates for **Laravel Go** and **Laravel Rust**: model fields, JSON, forms, validation rules, views, queries by Jalali month, and formatting in Persian. It does what [Verta](https://github.com/hekmatinasser/verta) does for Laravel PHP, with the same names and features in both languages.

پکیج تاریخ شمسی (جلالی) برای لاراول گو و لاراول راست، معادل ورتا در لاراول PHP.

| | Install | Guide |
| --- | --- | --- |
| [Laravel Go](https://github.com/laravel/go-framework) | `go get github.com/m-negahi/laravel-jalali` | This page |
| [Laravel Rust](https://github.com/laravel/rust-framework) | `cargo add laravel-jalali` | [rust/README.md](rust/README.md) |

## Installation

List the package in your application's options:

```go
import jalali "github.com/m-negahi/laravel-jalali"

laravel.Options{
	Packages: []laravel.Package{jalali.New()},
}
```

| Variable | Default | Sets |
| --- | --- | --- |
| `JALALI_TIMEZONE` | `Asia/Tehran` | The time zone that dates are shown and read in |
| `JALALI_LOCALE` | `fa` | The language: `fa`, `en`, `fa_AF`, `ar`, `az`, `haz`, `ku`, or `ps` |
| `JALALI_DATE_FORMAT` | `Y-m-d` | A date in JSON and `String` |
| `JALALI_DATETIME_FORMAT` | `Y-m-d H:i:s` | A date and time in JSON and `String` |

## Models: the accessor and the mutator

Give a field the type `jalali.Date` or `jalali.DateTime`. Reading the model converts the column to a Jalali date, and saving it converts it back, so you write no accessor and no mutator. The database keeps the Gregorian date, so its own date functions and indexes keep working.

```go
type User struct {
	model.Model

	ID        int64           `json:"id"`
	Name      string          `json:"name"`
	Birthday  *jalali.Date    `json:"birthday"`   // DATE
	PaidAt    jalali.DateTime `json:"paid_at"`    // TIMESTAMP
	CreatedAt time.Time       `json:"-"`
	UpdatedAt time.Time       `json:"-"`
}

user.PaidAt.Format("l j F Y") // شنبه 5 دی 1405
user.PaidAt.ForHumans(ctx)    // 3 دقیقه قبل
```

In JSON the user has `"birthday": "1370-05-12"`.

Keep `CreatedAt` and `UpdatedAt` as `time.Time`, because Laravel Go fills in only that type. `jalali.From(user.CreatedAt)` converts one, and `jalali.JSON` converts every `time.Time` and `date.Date` in a value:

```go
return web.JSON(jalali.JSON(user))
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
		rule.Field(&f.StartsOn, rule.Required, jrule.TodayOrAfter, jrule.WorkingDay).Invalid(jrule.InvalidDate),
		rule.Field(&f.EndsOn, jrule.AfterOrEqual(&f.StartsOn)).Invalid(jrule.InvalidDate),
		rule.Field(&f.Birthday, rule.Required, jrule.Format("d/m/Y"), jrule.MinAge(18).Layout("d/m/Y")),
	)
}
```

Laravel checks a field's type before any rule runs, and says only that the field is invalid when the text isn't a date. `Invalid(jrule.InvalidDate)` says more.

| Rule | Verta's | Requires |
| --- | --- | --- |
| `Date` | `jdate` | A real Jalali date |
| `DateTime` | `jdatetime` | A real Jalali date with a time |
| `Format("d/m/Y")` | `jdate:d/m/Y` | Text in one of the layouts |
| `After(x)`, `AfterOrEqual(x)` | `jdate_after` | A date after `x`, or from `x` |
| `Before(x)`, `BeforeOrEqual(x)` | `jdate_before` | A date before `x`, or up to `x` |
| `Equal(x)`, `NotEqual(x)` | `jdate_equal`, `jdate_not_equal` | The same date as `x`, or another |
| `Between(x, y)` | | A date from `x` to `y` |
| `AfterToday`, `TodayOrAfter`, `BeforeToday`, `TodayOrBefore` | `jdate_after` without a date | A date by today's |
| `Future`, `Past` | | A moment by now |
| `WorkingDay` | | A day that isn't in the weekend |
| `MinAge(18)`, `MaxAge(60)` | | A birthday |

`x` is another field (`&f.StartsOn`), a date as text (`"1405/01/01"`), or a date. The messages have Persian and Arabic translations, which show when the request's language is `fa` or `ar`. The rules accept Persian and Arabic digits, and refuse a Gregorian date such as `2026-12-26`.

## Dates

```go
date := jalali.MustDate(1405, 10, 5)
moment, err := jalali.Parse("5 دی 1405 14:30")

date.Gregorian()                                 // 2026-12-26
moment.Format("Y/m/d H:i")                       // 1405/10/05 14:30
moment.FormatIn(jalali.English, "l jS F Y")      // Saturday 5th Dey 1405
moment.FormatWord("jS F")                        // پنجم دی
date.AddMonths(-1).EndOfMonth()                  // 1405-09-30
date.DiffInDays(jalali.MustDate(1406, 1, 1))     // 85
date.WeekOfYear()                                // 41
jalali.Now(ctx).StartOfMonth()
```

A layout has PHP's letters (`Y`, `m`, `d`, `F`, `l`, `H`, `i`, and so on) and strftime's (`%Y`, `%B`). A backslash keeps a letter as it is.

Dates never change in place: `date.AddDays(1)` returns a new date.

## Queries by Jalali month

```go
orders, err := model.Query[Order]().
	Scope(jalali.Within[Order]("created_at", jalali.MonthPeriod(1405, 7))).
	Get(ctx)
```

There are also `DayPeriod`, `WeekPeriod`, `QuarterPeriod`, and `YearPeriod`, and `Months` splits a period for a monthly chart. Use `WithinDates` for a `DATE` column.

## Views

```html
{{jdate .CreatedAt}}                 <!-- 5 دی 1405 -->
{{jdate "Y/m/d H:i" .CreatedAt}}     <!-- 1405/10/05 14:30 -->
{{jago .CreatedAt}}                  <!-- 3 دقیقه قبل -->
{{jwords "l jS F Y" .CreatedAt}}     <!-- شنبه پنجم دی یک هزار و چهارصد و پنج -->
{{jdate .CreatedAt | jdigits}}       <!-- ۵ دی ۱۴۰۵ -->
```

## Coming from Verta

| Verta | Go | Rust |
| --- | --- | --- |
| `verta()` | `jalali.Now(ctx)` | `JalaliDateTime::now()` |
| `verta($user->created_at)` | `jalali.From(user.CreatedAt)` | `user.created_at.to_jalali()` |
| `Verta::parse('1405/10/05')` | `jalali.Parse("1405/10/05")` | `JalaliDateTime::parse("1405/10/05")` |
| `Verta::parseFormat($layout, $text)` | `jalali.ParseFormat(layout, text)` | `JalaliDateTime::parse_format(layout, text)` |
| `$v->format('Y/m/d')` | `v.Format("Y/m/d")` | `v.format("Y/m/d")` |
| `$v->formatWord('l')` | `v.FormatWord("l")` | `v.format_word("l")` |
| `$v->formatDifference()` | `v.ForHumans(ctx)` | `v.for_humans()` |
| `$v->addMonth()`, `$v->subMonth()` | `v.AddMonths(1)`, `v.AddMonths(-1)` | `v.add_months(1)`, `v.add_months(-1)` |
| `$v->startMonth()`, `$v->endMonth()` | `v.StartOfMonth()`, `v.EndOfMonth()` | `v.start_of_month()`, `v.end_of_month()` |
| `$v->diffDays($w)` | `v.DiffInDays(w)` | `v.diff_in_days(w)` |
| `$v->toCarbon()` | `v.Time()` | `v.timestamp()` |
| `Verta::isValidDate(1405, 1, 1)` | `jalali.IsValidDate(1405, 1, 1)` | `is_valid_date(1405, 1, 1)` |

The tests compare both packages with answers recorded from Verta. They differ where Verta 9.3's answer is wrong:

| | Verta | laravel-jalali |
| --- | --- | --- |
| A year after 1403-12-30 | 1405-01-01 | 1404-12-29 |
| 1405-06-31 with month 7 | 1405-08-01 | 1405-07-30 |
| 46 days ago | 2 ماه قبل | 1 ماه قبل |
| 25 years ago | 3 دهه قبل | 25 سال قبل |
| `2026-10-05` as a Jalali date | Accepted, as the year 2647 | Refused |
| Months from 30 Mehr to 1 Aban | 1 | 0 |
| Is 99 a valid hour | Yes | No |
| `5 دی 1405` read with the layout `j F Y` | An error | Read |

Also, the time zone and language are arguments (`In`, `FormatIn`) in place of `setLocale`, which changes every other request's dates.

## The calendar

Leap years follow the 33-year cycle, which gives the same dates as the Persian calendar of ICU from 1200 to 1501. Dates run from year 1 to 9377, and text with a year from 1700 is refused as Gregorian.

## Tests

```shell
go test ./...
cd rust && cargo test
```

They use SQLite. Set `JALALI_TEST_POSTGRES_URL` and `JALALI_TEST_MYSQL_URL` to an empty database to use those too.

## License

MIT. The names of months and weekdays come from Verta.
