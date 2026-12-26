# تاریخ شمسی در گولنگ (Golang) با لاراول گو

تاریخ شمسی (جلالی) در برنامه‌ای که با لاراول گو و زبان گولنگ (Golang) نوشته‌اید: نصب پکیج و استفاده از آن در مدل، فرم و کوئری.

## نصب

```sh
go get github.com/m-negahi/laravel-jalali
```

به Go 1.27 یا جدیدتر و Laravel Go 0.5 نیاز دارد. آن را به برنامه معرفی کنید تا آمادهٔ کار شود:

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

## تاریخ شمسی در مدل

`jalali.Date` و `jalali.DateTime` نوع فیلدهای مدل هستند. ستون‌های پایگاه داده همان تاریخ میلادی معمولی می‌مانند. [بیشتر دربارهٔ مدل‌ها](../models/)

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

## بررسی تاریخ در فرم

[همهٔ قانون‌ها](../validation/#rules) رقم‌های فارسی و لاتین را می‌خوانند.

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

## کوئری یک ماه شمسی

ماه به یک بازهٔ میلادی تبدیل می‌شود، پس ایندکس ستون استفاده می‌شود. [بیشتر دربارهٔ کوئری‌ها](../queries/)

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

## تبدیل و قالب‌بندی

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

تاریخ‌ها، تبدیل و قالب‌بندی در یک برنامهٔ Go بدون لاراول هم کار می‌کنند. [بیشتر دربارهٔ تبدیل تاریخ](../convert/)

با Rust کار می‌کنید؟ [تاریخ شمسی در لاراول راست](../rust/) را ببینید.

