# Jalali dates in Golang with Laravel Go

Jalali (Shamsi, Persian) dates in a Golang application made with Laravel Go: install the package, then use it in a model, a form, and a query.

## Install it

```sh
go get github.com/m-negahi/laravel-jalali
```

It needs Go 1.27 or newer and Laravel Go 0.5. List it in your application, and it is ready:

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

## Give a model a Jalali date

`jalali.Date` and `jalali.DateTime` are types for a model's fields. The database keeps ordinary Gregorian columns. [More about models](../models/)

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

## Check a date in a form

[All the rules](../validation/#rules) read Persian and Latin digits.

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

## Query a Jalali month

A month becomes a range of Gregorian dates, so the column's index is used. [More about queries](../queries/)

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

## Convert and format

```go
year, month, day, err := jalali.ToJalali(2026, 12, 26)   // 1405, 10, 5

jalali.DateOf(time.Now())                  // the Jalali date of any time.Time
jalali.From(time.Now()).Format("Y/m/d")    // or its text
```

```go
moment.Format("Y/m/d H:i")                    // => 1405/10/05 14:30
moment.Format("l j F Y")                      // => شنبه 5 دی 1405
moment.Format("%d %B %Y")                     // => 05 دی 1405
moment.FormatWord("l jS F Y")                 // => شنبه پنجم دی یک هزار و چهارصد و پنج
moment.FormatIn(jalali.English, "l jS F Y")   // => Saturday 5th Dey 1405
jalali.ToPersianDigits(moment.Format("Y/m/d")) // => ۱۴۰۵/۱۰/۰۵
jalali.NumberToWords(1250000, jalali.Persian) // => یک میلیون و دویست و پنجاه هزار
```

The dates, their conversion, and their formatting also work in a Go program that isn't a Laravel application. [More about converting dates](../convert/)

Do you write Rust? See [Jalali dates in Rust](../rust/).

