# تبدیل تاریخ میلادی به شمسی در PHP، Golang و Rust

تاریخ میلادی را به شمسی و تاریخ شمسی را به میلادی تبدیل کنید، با یک خط کد Go، Rust یا PHP.

## تبدیل میلادی به شمسی

```go
year, month, day, err := jalali.ToJalali(2026, 12, 26)   // 1405, 10, 5

jalali.DateOf(time.Now())                  // the Jalali date of any time.Time
jalali.From(time.Now()).Format("Y/m/d")    // or its text
```

```rust
use laravel_jalali::{ToJalali, to_jalali};

let (year, month, day) = to_jalali(2026, 12, 26)?;       // 1405, 10, 5

let moment = Timestamp::now().to_jalali();  // the Jalali date of any Timestamp
moment.format("Y/m/d");                     // or its text
```

```php
use Negahi\Jalali\Jalali;

[$year, $month, $day] = Jalali::toJalali(2026, 12, 26);  // 1405, 10, 5

jalali(now())->date;              // the Jalali date of any Carbon
jalali(now())->format('Y/m/d');   // or its text
```

## تبدیل شمسی به میلادی

```go
year, month, day, err := jalali.ToGregorian(1405, 10, 5) // 2026, 12, 26

date, err := jalali.ParseDate("۱۴۰۵/۱۰/۰۵")
date.Gregorian()                    // date.Date
date.StartOfDay().Time()            // time.Time, at midnight in Tehran
date.FormatGregorian("2006-01-02")  // or its text
```

```rust
use laravel_jalali::{JalaliDate, to_gregorian};

let (year, month, day) = to_gregorian(1405, 10, 5)?;     // 2026, 12, 26

let date = JalaliDate::parse("۱۴۰۵/۱۰/۰۵")?;
date.gregorian();                   // civil::Date
date.start_of_day().timestamp();    // Timestamp, at midnight in Tehran
date.format_gregorian("%Y-%m-%d");  // or its text
```

```php
use Negahi\Jalali\Jalali;
use Negahi\Jalali\JalaliDate;

[$year, $month, $day] = Jalali::toGregorian(1405, 10, 5); // 2026, 12, 26

$date = JalaliDate::parse('۱۴۰۵/۱۰/۰۵');
$date->toGregorian();             // => 2026-12-26
$date->startOfDay()->toCarbon();  // Carbon, at midnight in Tehran
$date->formatGregorian('d M Y');  // => 26 Dec 2026
```

روزی که در تقویم نیست، مثل 1404/12/30، خطا می‌دهد.

## تبدیل اعداد فارسی و انگلیسی

```go
jalali.ToPersianDigits("1405/10/05") // ۱۴۰۵/۱۰/۰۵
jalali.ToLatinDigits("۱۴۰۵/۱۰/۰۵")   // 1405/10/05
```

```rust
use laravel_jalali::{to_latin_digits, to_persian_digits};

to_persian_digits("1405/10/05"); // ۱۴۰۵/۱۰/۰۵
to_latin_digits("۱۴۰۵/۱۰/۰۵");   // 1405/10/05
```

```php
use Negahi\Jalali\Jalali;

Jalali::toPersianDigits('1405/10/05'); // => ۱۴۰۵/۱۰/۰۵
Jalali::toLatinDigits('۱۴۰۵/۱۰/۰۵');   // => 1405/10/05
```

خواندن تاریخ هر سه نوع رقم را می‌شناسد، پس متن فرم پیش از آن تغییری لازم ندارد.

## سال کبیسه و طول ماه

```go
jalali.IsLeapYear(1403)           // true
jalali.IsValidDate(1404, 12, 30)  // false
jalali.DaysInMonth(1403, 12)      // 30
```

```rust
use laravel_jalali::{days_in_month, is_leap_year, is_valid_date};

is_leap_year(1403);            // true
is_valid_date(1404, 12, 30);   // false
days_in_month(1403, 12);       // 30
```

```php
use Negahi\Jalali\Jalali;

Jalali::isLeapYear(1403);            // => true
Jalali::isValidDate(1404, 12, 30);   // => false
Jalali::daysInMonth(1403, 12);       // => 30
```

برای تبدیل دستی یک روز از [تقویم](../calendar/) استفاده کنید.

