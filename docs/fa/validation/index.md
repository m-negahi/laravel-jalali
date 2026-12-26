# اعتبارسنجی تاریخ شمسی در لاراول

روزی را که وجود ندارد رد کنید، تاریخ را با فیلدی دیگر بسنجید، یا روز کاری و سن بخواهید.

## یک فرم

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

لاراول نوع فیلد را پیش از قانون‌ها بررسی می‌کند و اگر متن تاریخ نباشد، فقط می‌گوید فیلد نامعتبر است. در Go، `jrule.Field` می‌گوید فیلد باید یک تاریخ شمسی معتبر باشد. در Rust پیام `invalid` همین کار را می‌کند. همهٔ پیام‌ها ترجمهٔ فارسی و عربی دارند.

## قانون‌ها

| قانون | چه می‌خواهد |
| --- | --- |
| `Date` (Go), `date()` (Rust) | یک تاریخ شمسی واقعی |
| `DateTime` (Go), `datetime()` (Rust) | یک تاریخ شمسی واقعی همراه با ساعت |
| `Format("d/m/Y")` (Go), `format(["d/m/Y"])` (Rust) | متنی به یکی از این شکل‌ها |
| `After(x)` (Go), `after(x)` (Rust) `AfterOrEqual(x)` (Go), `after_or_equal(x)` (Rust) | تاریخی بعد از `x`، یا از خود `x` به بعد |
| `Before(x)` (Go), `before(x)` (Rust) `BeforeOrEqual(x)` (Go), `before_or_equal(x)` (Rust) | تاریخی پیش از `x`، یا تا خود `x` |
| `Equal(x)` (Go), `equal(x)` (Rust) `NotEqual(x)` (Go), `not_equal(x)` (Rust) | همان تاریخ `x`، یا تاریخی دیگر |
| `Between(x, y)` (Go), `between(x, y)` (Rust) | تاریخی از `x` تا `y` |
| `AfterToday` (Go), `after_today()` (Rust) `TodayOrAfter` (Go), `today_or_after()` (Rust) | بعد از امروز، یا از امروز به بعد |
| `BeforeToday` (Go), `before_today()` (Rust) `TodayOrBefore` (Go), `today_or_before()` (Rust) | پیش از امروز، یا تا امروز |
| `Future` (Go), `future()` (Rust) `Past` (Go), `past()` (Rust) | لحظه‌ای بعد یا پیش از اکنون |
| `WorkingDay` (Go), `working_day()` (Rust) | روزی که آخر هفته یا [تعطیل رسمی](../holidays/) نباشد |
| `MinAge(18)` (Go), `min_age(18)` (Rust) `MaxAge(60)` (Go), `max_age(60)` (Rust) | تاریخ تولد کسی با این سن |

## مقدار مقایسه

`x` می‌تواند فیلدی دیگر (`&f.StartsOn` (Go), `"starts_on"` (Rust))، متن یک تاریخ (`"1405/01/01"`) یا خود تاریخ باشد. قانون‌ها رقم فارسی و عربی را می‌خوانند و تاریخ میلادی مثل `2026-12-26` را نمی‌پذیرند.

تاریخ با لحظه از روی روزش مقایسه می‌شود. اگر برای فیلد تاریخ و ساعت فقط تاریخ فرستاده شود، نیمه‌شب همان روز است و با همان مقایسه می‌شود. در Go قانون `DateTime` را روی فیلد `string` بگذارید، چون `jalali.DateTime` همیشه ساعت دارد.

