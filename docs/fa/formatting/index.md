# قالب‌بندی تاریخ شمسی در PHP، Golang و Rust

تاریخ را با قالب، رقم و زبانی که خواننده انتظار دارد نشان دهید.

## نمایش تاریخ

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

## حروف قالب

حروف قالب همان حروف تابع `date` در PHP است:

| حروف | نمایش |
| --- | --- |
| `Y` `y` | سال: 1405، 05. `Y` چهار رقم دارد، مثل 0999 |
| `m` `n` `F` `M` | ماه: 01، 1، فروردین، فرو |
| `d` `j` `S` | روز: 05، 5 و پسوند ترتیبی آن |
| `l` `D` `w` `N` | روز هفته: شنبه، ش، 0 تا 6، 1 تا 7 |
| `z` `W` `t` `L` | روز سال از 1، هفتهٔ سال، تعداد روزهای ماه، 1 در سال کبیسه |
| `Q` `q` | نام و شمارهٔ فصل |
| `H` `G` `h` `g` `i` `s` | ساعت، دقیقه و ثانیه |
| `A` `a` | قبل از ظهر، ق ظ |
| `v` `u` | میلی‌ثانیه و میکروثانیه |
| `e` `T` `P` `O` `Z` | منطقهٔ زمانی و اختلاف آن |
| `c` `r` `U` | ISO 8601، تاریخ کامل با اختلاف زمانی و زمان یونیکس |

بک‌اسلش پیش از یک حرف، خود حرف را نگه می‌دارد. حروف strftime مثل `%Y` و `%B` هم کار می‌کنند.

## زبان‌ها

فارسی، انگلیسی، دری، عربی، ترکی آذربایجانی، هزارگی، کردی و پشتو آماده‌اند. تاریخ‌ها به زبان پکیج نوشته می‌شوند، مگر اینکه زبان دیگری بدهید، مثلاً زبان درخواست:

```go
order.PaidAt.FormatIn(jalali.LocaleOf(ctx), "l j F Y")
order.PaidAt.ForHumansIn(ctx, jalali.LocaleOf(ctx))
```

```rust
use laravel_jalali::Locale;

order.paid_at.format_in(&Locale::current(), "l j F Y");
order.paid_at.for_humans_in(&Locale::current());
```

```php
use Negahi\Jalali\Jalali;

$user->paid_at->format('l j F Y', Jalali::currentLocale());
$user->paid_at->forHumans(Jalali::currentLocale());
```

با `RegisterLocale` (Go), `register_locale` (Rust), `Jalali::registerLocale()` (PHP) زبان خودتان را اضافه کنید.

