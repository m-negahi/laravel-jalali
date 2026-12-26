# تعطیلات رسمی و روز کاری در لاراول

تعطیلات رسمی ایران را بشناسید، روزهای کاری را بشمارید و اگر تقویم سال عوض شد فهرست را تغییر دهید.

## بررسی یک روز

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

آخر هفته به‌خودی‌خود تعطیل رسمی نیست. روز کاری روزی است که هیچ‌کدام نباشد.

## روزهای کاری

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

## کدام سال‌ها

| سال | تعداد تعطیلات |
| --- | --- |
| 1403 | 27 |
| 1404 | 26 |
| 1405 | 26 |
| 1406 | 27 |

این روزها از تقویم رسمی هر سال هستند. تعطیلی‌هایی که دولت در طول سال اعلام می‌کند در آن نیست. در سال‌های دیگر فقط تعطیلاتی شناخته می‌شوند که روز شمسی ثابت دارند، مثل نوروز، چون بقیه تابع تقویم قمری هستند. `HolidaysKnown(1407)` (Go), `holidays_known(1407)` (Rust) می‌گوید فهرست یک سال کامل است یا نه.

## تغییر فهرست

بدون نسخهٔ تازهٔ پکیج، یک روز تعطیل اضافه کنید یا تعطیلی را بردارید. روزهای دیگر همان‌طور می‌مانند.

نام یک فایل JSON را در `JALALI_HOLIDAYS` بگذارید، مثلاً `JALALI_HOLIDAYS=storage/holidays.json`. برنامه هنگام شروع آن را می‌خواند:

```json
{
  "1406-02-05": "سالگرد شرکت",
  "1406-01-14": null
}
```

یا روزها را در پایگاه داده نگه دارید و هنگام شروع برنامه و هر بار که عوض شدند به پکیج بدهید:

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

هر بار فراخوانی جای تغییرهای قبلی و تغییرهای فایل را می‌گیرد. فهرست برای هر پردازه جداست، پس اگر چند سرور دارید روی هر کدام فراخوانی کنید.

