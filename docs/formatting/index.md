# Format Jalali dates in PHP, Golang, and Rust

Show a date in the layout, the digits, and the language that your readers expect.

## Show a date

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

## Layout letters

A layout has the letters of PHP's `date`:

| Letters | Show |
| --- | --- |
| `Y` `y` | Year: 1405, 05. `Y` has four digits, as in 0999 |
| `m` `n` `F` `M` | Month: 01, 1, فروردین, فرو |
| `d` `j` `S` | Day: 05, 5, and its ordinal suffix |
| `l` `D` `w` `N` | Weekday: شنبه, ش, 0 to 6, 1 to 7 |
| `z` `W` `t` `L` | Day of the year from 1, week of the year, days in the month, 1 in a leap year |
| `Q` `q` | Season's name and number |
| `H` `G` `h` `g` `i` `s` | Hour, minute, and second |
| `A` `a` | قبل از ظهر, ق ظ |
| `v` `u` | Milliseconds and microseconds |
| `e` `T` `P` `O` `Z` | Time zone and its offset |
| `c` `r` `U` | ISO 8601, a full date with its offset, and Unix time |

A backslash keeps a letter as it is, and strftime's `%Y` and `%B` work too.

## Languages

Persian, English, Dari, Arabic, Azerbaijani, Hazaragi, Kurdish, and Pashto are included. Dates use the package's language unless you name another, such as the request's:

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

`RegisterLocale` (Go), `register_locale` (Rust), `Jalali::registerLocale()` (PHP) adds a language of your own.

