# Iran's public holidays and working days in Laravel

Know Iran's official holidays, count working days, and change the list when a year's calendar does.

## Ask about a day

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

A weekend isn't a holiday by itself. A working day is neither.

## Working days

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

## Which years

| Year | Holidays |
| --- | --- |
| 1403 | 27 |
| 1404 | 26 |
| 1405 | 26 |
| 1406 | 27 |

These are the days of each year's official calendar. Days off that the government announces during a year aren't in it. In any other year, only the holidays on a fixed Jalali day, such as Nowruz, are known, because the others follow the lunar calendar. `HolidaysKnown(1407)` (Go), `holidays_known(1407)` (Rust), `Jalali::holidaysKnown(1407)` (PHP) tells whether a year is complete.

## Change the list

Add a day off, or remove a holiday, without a new version of the package. Other days stay as they are.

Name a JSON file in `JALALI_HOLIDAYS`, such as `JALALI_HOLIDAYS=storage/holidays.json`. The application reads it when it starts:

```json
{
  "1406-02-05": "سالگرد شرکت",
  "1406-01-14": null
}
```

Or keep the days in your database, and pass them when the application starts and whenever they change:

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

Each call replaces the changes before it, and those of the file. The list belongs to the process, so when you run several servers, call it on each. In PHP, call it in the `boot` method of a service provider. It also takes a closure, which runs only when a date asks for a holiday.

