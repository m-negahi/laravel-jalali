# Convert Gregorian to Jalali dates in Golang and Rust

Turn a Gregorian date into a Jalali one, or the other way round, in one line of Go or Rust.

## Gregorian to Jalali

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

## Jalali to Gregorian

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

A day that isn't in the calendar, such as 1404/12/30, gives an error.

## Digits

```go
jalali.ToPersianDigits("1405/10/05") // ۱۴۰۵/۱۰/۰۵
jalali.ToLatinDigits("۱۴۰۵/۱۰/۰۵")   // 1405/10/05
```

```rust
use laravel_jalali::{to_latin_digits, to_persian_digits};

to_persian_digits("1405/10/05"); // ۱۴۰۵/۱۰/۰۵
to_latin_digits("۱۴۰۵/۱۰/۰۵");   // 1405/10/05
```

Parsing reads all three kinds of digits, so text from a form needs no change before it.

## Leap years and month lengths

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

To convert a day by hand, use [the calendar](../calendar/).

