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

لاراول نوع فیلد را پیش از قانون‌ها بررسی می‌کند و اگر متن تاریخ نباشد، فقط می‌گوید فیلد نامعتبر است. در Go، `jrule.Field` می‌گوید فیلد باید یک تاریخ شمسی معتبر باشد. در Rust پیام `invalid` همین کار را می‌کند. در PHP، `JalaliRule::date()` این کار را می‌کند. آنجا قانون‌های مقایسه تاریخ همراه با ساعت را هم می‌پذیرند، پس برای روز تنها `date()` را هم بنویسید. همهٔ پیام‌ها ترجمهٔ فارسی و عربی دارند.

## قانون‌ها

| قانون | چه می‌خواهد |
| --- | --- |
| `Date` (Go), `date()` (Rust), `date()` (PHP) | یک تاریخ شمسی واقعی |
| `DateTime` (Go), `datetime()` (Rust), `dateTime()` (PHP) | یک تاریخ شمسی واقعی همراه با ساعت |
| `Format("d/m/Y")` (Go), `format(["d/m/Y"])` (Rust), `format('d/m/Y')` (PHP) | متنی به یکی از این شکل‌ها |
| `After(x)` (Go), `after(x)` (Rust), `after(x)` (PHP) `AfterOrEqual(x)` (Go), `after_or_equal(x)` (Rust), `afterOrEqual(x)` (PHP) | تاریخی بعد از `x`، یا از خود `x` به بعد |
| `Before(x)` (Go), `before(x)` (Rust), `before(x)` (PHP) `BeforeOrEqual(x)` (Go), `before_or_equal(x)` (Rust), `beforeOrEqual(x)` (PHP) | تاریخی پیش از `x`، یا تا خود `x` |
| `Equal(x)` (Go), `equal(x)` (Rust), `equal(x)` (PHP) `NotEqual(x)` (Go), `not_equal(x)` (Rust), `notEqual(x)` (PHP) | همان تاریخ `x`، یا تاریخی دیگر |
| `Between(x, y)` (Go), `between(x, y)` (Rust), `between(x, y)` (PHP) | تاریخی از `x` تا `y` |
| `AfterToday` (Go), `after_today()` (Rust), `afterToday()` (PHP) `TodayOrAfter` (Go), `today_or_after()` (Rust), `todayOrAfter()` (PHP) | بعد از امروز، یا از امروز به بعد |
| `BeforeToday` (Go), `before_today()` (Rust), `beforeToday()` (PHP) `TodayOrBefore` (Go), `today_or_before()` (Rust), `todayOrBefore()` (PHP) | پیش از امروز، یا تا امروز |
| `Future` (Go), `future()` (Rust), `future()` (PHP) `Past` (Go), `past()` (Rust), `past()` (PHP) | لحظه‌ای بعد یا پیش از اکنون |
| `WorkingDay` (Go), `working_day()` (Rust), `workingDay()` (PHP) | روزی که آخر هفته یا [تعطیل رسمی](../holidays/) نباشد |
| `MinAge(18)` (Go), `min_age(18)` (Rust), `minAge(18)` (PHP) `MaxAge(60)` (Go), `max_age(60)` (Rust), `maxAge(60)` (PHP) | تاریخ تولد کسی با این سن |

در PHP، هر قانون یک متد `JalaliRule` است و برای قانون‌هایی که به‌صورت متن می‌نویسید نام هم دارد: `jalali_after_or_equal:starts_on` به‌جای `JalaliRule::afterOrEqual('starts_on')`.

## مقدار مقایسه

`x` می‌تواند فیلدی دیگر (`&f.StartsOn` (Go), `"starts_on"` (Rust), `'starts_on'` (PHP))، متن یک تاریخ (`"1405/01/01"`) یا خود تاریخ باشد. قانون‌ها رقم فارسی و عربی را می‌خوانند و تاریخ میلادی مثل `2026-12-26` را نمی‌پذیرند.

تاریخ با لحظه از روی روزش مقایسه می‌شود. اگر برای فیلد تاریخ و ساعت فقط تاریخ فرستاده شود، نیمه‌شب همان روز است و با همان مقایسه می‌شود. در Go قانون `DateTime` را روی فیلد `string` بگذارید، چون `jalali.DateTime` همیشه ساعت دارد.

