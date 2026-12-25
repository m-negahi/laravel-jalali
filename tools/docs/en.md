## Install {#install}

{{install}}

List the package in your application:

{{register}}

These environment variables change its settings. None of them is required.

| Variable | Default | Sets |
| --- | --- | --- |
| `JALALI_TIMEZONE` | `Asia/Tehran` | The time zone that dates are shown and read in |
| `JALALI_LOCALE` | `fa` | The language of month names and phrases |
| `JALALI_DATE_FORMAT` | `Y-m-d` | How a date looks in JSON and as text |
| `JALALI_DATETIME_FORMAT` | `Y-m-d H:i:s` | How a date and time looks in JSON and as text |

The weekend is Thursday and Friday. Set other days in code:

{{weekend}}

## Models {#models}

In Laravel PHP you write an accessor and a mutator for each date. Here the field's type does both: it turns the column into a Jalali date when the model is read, and back when it is saved.

{{model}}

The database keeps ordinary Gregorian `DATE` and `TIMESTAMP` columns, so indexes, sorting, and the database's own date functions keep working.

{{model-use}}

<div class="note go">

Keep `CreatedAt` and `UpdatedAt` as `time.Time`. Laravel Go fills in only that type.

</div>

### Dates that keep Laravel's type {#convert}

Convert a value where you show it:

{{convert}}

### JSON {#json}

A Jalali field is written as `"1405-10-05"` or `"1405-10-05 14:30:00"`, and read back from any form that parsing accepts. For fields with Laravel's own types:

{{json}}

## Validation {#validation}

{{form}}

Laravel checks a field's type before its rules, and says only that the field is invalid when the text isn't a date. The `invalid` message above says more. All messages come with Persian and Arabic translations.

| Rule | Verta's | Requires |
| --- | --- | --- |
| [[Date / date()]] | `jdate` | A real Jalali date |
| [[DateTime / datetime()]] | `jdatetime` | A real Jalali date with a time |
| [[Format("d/m/Y") / format(["d/m/Y"])]] | `jdate:d/m/Y` | Text in one of the layouts |
| [[After(x) / after(x)]] [[AfterOrEqual(x) / after_or_equal(x)]] | `jdate_after` | A date after `x`, or from `x` |
| [[Before(x) / before(x)]] [[BeforeOrEqual(x) / before_or_equal(x)]] | `jdate_before` | A date before `x`, or up to `x` |
| [[Equal(x) / equal(x)]] [[NotEqual(x) / not_equal(x)]] | `jdate_equal` | The same date as `x`, or another |
| [[Between(x, y) / between(x, y)]] | none | A date from `x` to `y` |
| [[AfterToday / after_today()]] [[TodayOrAfter / today_or_after()]] | `jdate_after` | A date after today, or from today |
| [[BeforeToday / before_today()]] [[TodayOrBefore / today_or_before()]] | `jdate_before` | A date before today, or up to today |
| [[Future / future()]] [[Past / past()]] | none | A moment after or before now |
| [[WorkingDay / working_day()]] | none | A day outside the weekend |
| [[MinAge(18) / min_age(18)]] [[MaxAge(60) / max_age(60)]] | none | The birthday of someone of that age |

`x` is another field ([[&f.StartsOn / "starts_on"]]), a date as text (`"1405/01/01"`), or a date. The rules read Persian and Arabic digits, and refuse a Gregorian date such as `2026-12-26`.

## Dates {#dates}

There are two types: a date, and a date with a time. Neither changes in place, so every method returns a new value.

{{create}}

### Read text {#parse}

{{parse}}

Text with a year from 1700 is refused, because it is a Gregorian date in the wrong field.

### Read the parts {#read}

{{read}}

### Change {#change}

{{change}}

### Compare {#compare}

A difference counts whole units, and is negative when the other date is earlier.

{{compare}}

### Now and today {#clock}

These follow the application's clock, so time travel in tests works.

{{clock}}

## Formatting {#formatting}

{{format}}

A layout has the letters of PHP's `date`:

| Letters | Show |
| --- | --- |
| `Y` `y` | Year: 1405, 05 |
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

### Languages {#languages}

Persian, English, Dari, Arabic, Azerbaijani, Hazaragi, Kurdish, and Pashto are included. Dates use the package's language unless you name another, such as the request's:

{{request-language}}

[[RegisterLocale / register_locale]] adds a language of your own.

## Queries {#queries}

A period is a Jalali day, week, month, quarter, or year. It becomes a range of Gregorian dates in the query, so the column's index is used.

{{query}}

A monthly report for a year:

{{chart}}

## Views {#views}

{{view}}

An empty date shows nothing.

## Tests {#testing}

{{testing}}

## Coming from Verta {#verta}

| Verta | Here |
| --- | --- |
| `verta()` | [[jalali.Now(ctx) / JalaliDateTime::now()]] |
| `verta($user->created_at)` | [[jalali.From(user.CreatedAt) / user.created_at.to_jalali()]] |
| `Verta::parse($text)` | [[jalali.Parse(text) / JalaliDateTime::parse(text)]] |
| `Verta::parseFormat($layout, $text)` | [[jalali.ParseFormat(layout, text) / JalaliDateTime::parse_format(layout, text)]] |
| `$v->format('Y/m/d')` | [[v.Format("Y/m/d") / v.format("Y/m/d")]] |
| `$v->formatWord('l')` | [[v.FormatWord("l") / v.format_word("l")]] |
| `$v->formatDifference()` | [[v.ForHumans(ctx) / v.for_humans()]] |
| `$v->addMonth()` | [[v.AddMonths(1) / v.add_months(1)]] |
| `$v->subMonth()` | [[v.AddMonths(-1) / v.add_months(-1)]] |
| `$v->startMonth()` | [[v.StartOfMonth() / v.start_of_month()]] |
| `$v->diffDays($w)` | [[v.DiffInDays(w) / v.diff_in_days(&w)]] |
| `$v->toCarbon()` | [[v.Time() / v.timestamp()]] |

Both packages are tested against answers recorded from Verta 9.3. They differ on purpose here:

| | Verta | laravel-jalali |
| --- | --- | --- |
| A year after 1403/12/30 | 1405/01/01 | 1404/12/29 |
| 1405/06/31 with month 7 | 1405/08/01 | 1405/07/30 |
| 46 days ago | ‏2 ماه قبل | ‏1 ماه قبل |
| 25 years ago | ‏3 دهه قبل | ‏25 سال قبل |
| Months from 30 Mehr to 1 Aban | 1 | 0 |
| `2026-10-05` as a Jalali date | The year 2647 | Refused |
| Is 99 a valid hour | Yes | No |

The time zone and the language are arguments, because Verta's `setLocale` changes the dates of every other request too.

## The calendar {#calendar}

Leap years follow the 33-year cycle: 1399, 1403, then 1408, five years later. The dates are the same as ICU's Persian calendar from 1200 to 1501, which the tests check. After that, ICU makes 1503 a leap year and this package makes it 1502.

Dates run from year 1 to 9377.
