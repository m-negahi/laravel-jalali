## Install {#install}

> Add the package to an application in Laravel Go, Laravel Rust, or Laravel for PHP, and choose its time zone and language.

### Get the package {#get}

{{install}}

### Register it {#register}

List the package in your application. Laravel for PHP does it by itself:

{{register}}

### Settings {#settings}

These environment variables change its settings. None of them is required.

| Variable | Default | Sets |
| --- | --- | --- |
| `JALALI_TIMEZONE` | `Asia/Tehran` | The time zone that dates are shown and read in |
| `JALALI_LOCALE` | `fa` | The language of month names and phrases |
| `JALALI_DATE_FORMAT` | `Y-m-d` | How a date looks in JSON and as text |
| `JALALI_DATETIME_FORMAT` | `Y-m-d H:i:s` | How a date and time looks in JSON and as text |
| `JALALI_HOLIDAYS` | | A JSON file that [changes the holidays](../holidays/#change) |

<div class="note php">

In PHP, the time zone is the one of your application unless you set it, or `Asia/Tehran` when that is UTC. The settings are also in `config/jalali.php`, which `php artisan vendor:publish --tag=jalali-config` makes. The package reads them once, when a date first needs them.

</div>

### The weekend {#weekend}

The weekend is Thursday and Friday. Set other days in code:

{{weekend}}

## Laravel Go {#go}

> Jalali (Shamsi, Persian) dates in a Golang application made with Laravel Go: install the package, then use it in a model, a form, and a query.

### Install it {#start}

{{install go}}

It needs Go 1.27 or newer and Laravel Go 0.5. List it in your application, and it is ready:

{{register go}}

### Give a model a Jalali date {#model}

`jalali.Date` and `jalali.DateTime` are types for a model's fields. The database keeps ordinary Gregorian columns. [More about models](../models/)

{{model go}}

### Check a date in a form {#form}

[All the rules](../validation/#rules) read Persian and Latin digits.

{{form go}}

### Query a Jalali month {#month}

A month becomes a range of Gregorian dates, so the column's index is used. [More about queries](../queries/)

{{query go}}

### Convert and format {#convert}

{{to-jalali go}}

{{format go}}

The dates, their conversion, and their formatting also work in a Go program that isn't a Laravel application. [More about converting dates](../convert/)

Do you write Rust? See [Jalali dates in Rust](../rust/).

## Laravel Rust {#rust}

> Jalali (Shamsi, Persian) dates in a Rust application made with Laravel Rust: install the package, then use it in a model, a form, and a query.

### Install it {#start}

{{install rust}}

It needs Rust 1.99 or newer and Laravel Rust 0.5. List it in your application, and it is ready:

{{register rust}}

### Give a model a Jalali date {#model}

`JalaliDate` and `JalaliDateTime` are types for a model's fields. The database keeps ordinary Gregorian columns. [More about models](../models/)

{{model rust}}

### Check a date in a form {#form}

[All the rules](../validation/#rules) read Persian and Latin digits.

{{form rust}}

### Query a Jalali month {#month}

A month becomes a range of Gregorian dates, so the column's index is used. [More about queries](../queries/)

{{query rust}}

### Convert and format {#convert}

{{to-jalali rust}}

{{format rust}}

The dates, their conversion, and their formatting also work in a Rust program that isn't a Laravel application. There, add the package with one database feature, which Laravel needs to compile: `cargo add laravel-jalali --features database-sqlite`. [More about converting dates](../convert/)

Do you write Go? See [Jalali dates in Golang](../go/).

## Laravel PHP {#php}

> Jalali (Shamsi, Persian) dates in a Laravel application in PHP: install the package, then use it in a model, a form, a query, and a view.

### Install it {#start}

{{install php}}

It needs PHP 8.1 or newer, and Laravel 10, 11, 12, or 13. It adds no other package to your application, and Laravel finds it by itself. A request that shows no date doesn't load its calendar, languages, or holidays.

### Give a model a Jalali date {#model}

Name the type in the model's casts. It is the accessor and the mutator, and the database keeps ordinary Gregorian columns. [More about models](../models/)

{{model php}}

{{model-use php}}

### Check a date in a form {#form}

[All the rules](../validation/#rules) read Persian and Latin digits.

{{form php}}

### Query a Jalali month {#month}

A month becomes a range of Gregorian dates, so the column's index is used. [More about queries](../queries/)

{{query php}}

### Show it in Blade {#view}

{{view php}}

### Convert and format {#convert}

{{to-jalali php}}

{{format php}}

The dates, their conversion, and their formatting also work in a PHP program that isn't a Laravel application. [More about converting dates](../convert/)

## Models {#models}

> Give a field a Jalali type. It is Shamsi in your code and Gregorian in the database.

### Fields {#fields}

There is no accessor or mutator to write. The field's type does both: it turns the column into a Jalali date when the model is read, and back when it is saved.

{{model}}

### Save and change {#save}

The database keeps ordinary Gregorian `DATE` and `TIMESTAMP` columns, so indexes, sorting, and the database's own date functions keep working.

{{model-use}}

<div class="note go">

Keep `CreatedAt` and `UpdatedAt` as `time.Time`. Laravel Go fills in only that type.

Keep the connection in UTC, as Laravel sets it. On PostgreSQL, a `timezone` in `DATABASE_URL` stores the wrong moment in a `timestamptz` column.

</div>

<div class="note php">

Compare a column with a date, not with Jalali text: `where('birthday', '>', JalaliDate::parse($text))`. Laravel casts the values that you save, but not those of `where`, `firstOrCreate`, `upsert`, or the `unique` rule, and Jalali text there would be read as a Gregorian year. As a string, `(string) $date` is Gregorian for the same reason. For text that people read, use `format()` or `toJalali()`.

</div>

### Dates that keep Laravel's type {#convert}

Convert a value where you show it:

{{convert}}

### JSON {#json}

A Jalali field is written as `"1405-10-05"` or `"1405-10-05 14:30:00"`, and read back from any form that parsing accepts. For fields with Laravel's own types:

{{json}}

## Validation {#validation}

> Refuse a day that doesn't exist, compare it with another field, or ask for a working day or an age.

### A form {#form}

{{form}}

Laravel checks a field's type before its rules, and says only that the field is invalid when the text isn't a date. In Go, `jrule.Field` says that it must be a valid Jalali date. In Rust, the `invalid` message does. In PHP, `JalaliRule::date()` does, and a rule that compares also accepts a date with a time, so add `date()` for a day alone. All messages come with Persian and Arabic translations.

### Rules {#rules}

| Rule | Requires |
| --- | --- |
| [[Date / date() / date()]] | A real Jalali date |
| [[DateTime / datetime() / dateTime()]] | A real Jalali date with a time |
| [[Format("d/m/Y") / format(["d/m/Y"]) / format('d/m/Y')]] | Text in one of the layouts |
| [[After(x) / after(x) / after(x)]] [[AfterOrEqual(x) / after_or_equal(x) / afterOrEqual(x)]] | A date after `x`, or from `x` |
| [[Before(x) / before(x) / before(x)]] [[BeforeOrEqual(x) / before_or_equal(x) / beforeOrEqual(x)]] | A date before `x`, or up to `x` |
| [[Equal(x) / equal(x) / equal(x)]] [[NotEqual(x) / not_equal(x) / notEqual(x)]] | The same date as `x`, or another |
| [[Between(x, y) / between(x, y) / between(x, y)]] | A date from `x` to `y` |
| [[AfterToday / after_today() / afterToday()]] [[TodayOrAfter / today_or_after() / todayOrAfter()]] | A date after today, or from today |
| [[BeforeToday / before_today() / beforeToday()]] [[TodayOrBefore / today_or_before() / todayOrBefore()]] | A date before today, or up to today |
| [[Future / future() / future()]] [[Past / past() / past()]] | A moment after or before now |
| [[WorkingDay / working_day() / workingDay()]] | A day that is neither in the weekend nor [a holiday](../holidays/) |
| [[MinAge(18) / min_age(18) / minAge(18)]] [[MaxAge(60) / max_age(60) / maxAge(60)]] | The birthday of someone of that age |

In PHP, each rule is a method of `JalaliRule`, and has a name for rules written as text: `jalali_after_or_equal:starts_on` for `JalaliRule::afterOrEqual('starts_on')`.

### What a rule compares with {#values}

`x` is another field ([[&f.StartsOn / "starts_on" / 'starts_on']]), a date as text (`"1405/01/01"`), or a date. The rules read Persian and Arabic digits, and refuse a Gregorian date such as `2026-12-26`.

A date compares with a moment by its day. A field for a date and time that is sent as a date alone is its midnight, and is compared as that. In Go, use the `DateTime` rule on a `string` field, because a `jalali.DateTime` always has a time.

## Dates {#dates}

> Create, read, change, and compare dates, down to the last day of a leap year.

There are two types: a date, and a date with a time. Neither changes in place, so every method returns a new value.

### Create {#create}

{{create}}

### Read text {#parse}

{{parse}}

A weekday may be one word or two, as in پنجشنبه and پنج شنبه, and it isn't checked against the date. Text with a year from 1700 is refused, because it is a Gregorian date in the wrong field.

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

## Holidays {#holidays}

> Know Iran's official holidays, count working days, and change the list when a year's calendar does.

### Ask about a day {#ask}

{{holiday}}

A weekend isn't a holiday by itself. A working day is neither.

### Working days {#working-days}

{{working-days}}

### Which years {#years}

| Year | Holidays |
| --- | --- |
| 1403 | 27 |
| 1404 | 26 |
| 1405 | 26 |
| 1406 | 27 |

These are the days of each year's official calendar. Days off that the government announces during a year aren't in it. In any other year, only the holidays on a fixed Jalali day, such as Nowruz, are known, because the others follow the lunar calendar. [[HolidaysKnown(1407) / holidays_known(1407) / Jalali::holidaysKnown(1407)]] tells whether a year is complete.

### Change the list {#change}

Add a day off, or remove a holiday, without a new version of the package. Other days stay as they are.

Name a JSON file in `JALALI_HOLIDAYS`, such as `JALALI_HOLIDAYS=storage/holidays.json`. The application reads it when it starts:

```json
{
  "1406-02-05": "سالگرد شرکت",
  "1406-01-14": null
}
```

Or keep the days in your database, and pass them when the application starts and whenever they change:

{{set-holidays}}

Each call replaces the changes before it, and those of the file. The list belongs to the process, so when you run several servers, call it on each. In PHP, call it in the `boot` method of a service provider. It also takes a closure, which runs only when a date asks for a holiday.

## Formatting {#formatting}

> Show a date in the layout, the digits, and the language that your readers expect.

### Show a date {#show}

{{format}}

### Layout letters {#letters}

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

### Languages {#languages}

Persian, English, Dari, Arabic, Azerbaijani, Hazaragi, Kurdish, and Pashto are included. Dates use the package's language unless you name another, such as the request's:

{{request-language}}

[[RegisterLocale / register_locale / Jalali::registerLocale()]] adds a language of your own.

## Queries {#queries}

> Read one Jalali day, week, month, season, or year, and keep the use of the column's index.

A period is a Jalali day, week, month, quarter, or year. It becomes a range of Gregorian dates in the query, so the column's index is used.

### Records of a period {#period}

{{query}}

The type of the model's field says whether the column is a `DATE` or a `TIMESTAMP`. In PHP, its cast does: `JalaliDate::class` or `date` for a `DATE` column. For a query without a model, say it yourself: `within('shipped_on', date: true)`.

### A monthly report {#report}

Count a year's records by Jalali month, in one query:

{{count}}

For a sum or another report, take the months one by one:

{{months}}

## Views {#views}

> Print a Jalali date in a template, from any kind of value.

{{view}}

An empty date shows nothing.

<div class="note rust">

A view gets a `JalaliDateTime` as its text, so a `JALALI_DATETIME_FORMAT` without seconds or a year hides them from the filters too.

</div>

## Tests {#testing}

> Fix the time in a test, and check the dates that your application shows.

{{testing}}

## Reliability {#reliability}

> What the package promises to a production system, and its answer at each edge of the calendar.

### Guarantees {#guarantees}

What a production system can count on:

- **No hidden state.** Dates never change in place, and a request's time zone and language are arguments. One request can't change the dates of another.
- **No silent surprises.** Creating or reading a day that isn't in the calendar is an error, never a neighbouring day. A Gregorian date in a Jalali field is refused.
- **Your data stays standard.** Columns are Gregorian `DATE` and `TIMESTAMP`, so reports, replicas, and other services read them without this package.
- **Checked in the open.** The tests run on SQLite, PostgreSQL, and MySQL, in Go, Rust, and PHP, for every push.

### The edges {#edges}

The edges of the calendar have one answer, the same in every language:

| | Result |
| --- | --- |
| A year after 1403/12/30 | 1404/12/29 |
| A month after 1405/06/31 | 1405/07/30 |
| Whole months from 30 Mehr to 1 Aban | 0 |
| Whole years from 1403/12/30 to 1404/12/29 | 1 |
| `1404/12/30` | An error: 1404 isn't a leap year |
| `2026-10-05` as a Jalali date | An error |
| A birthday on 30 Esfand, in a common year | 29 Esfand |
| 00:30 on a night when the clock skips an hour at midnight | 01:30 |
| A time that the clock shows twice | The first one |
| A day past 9378/10/10 | 9378/10/10 in Go and Rust, and an error in PHP |

## The calendar {#calendar}

> Convert any day, see which years are leap years, and learn how the package counts them.

### Convert a day {#convert}

{{board}}

### Leap years {#leap}

Leap years follow the 33-year cycle: 1399, 1403, then 1408, five years later. The dates are the same as ICU's Persian calendar from 1200 to 1501, which the tests check. After that, ICU makes 1503 a leap year and this package makes it 1502.

### Range {#range}

Dates run from 1-01-01 to 9378-10-10, which is 31 December 9999, the last day that a database holds. Arithmetic past either end stops there in Go and Rust, and throws an exception in PHP.

## Convert dates {#convert}

> Turn a Gregorian date into a Jalali one, or the other way round, in one line of Go, Rust, or PHP.

### Gregorian to Jalali {#to-jalali}

{{to-jalali}}

### Jalali to Gregorian {#to-gregorian}

{{to-gregorian}}

A day that isn't in the calendar, such as 1404/12/30, gives an error.

### Digits {#digits}

{{digits}}

Parsing reads all three kinds of digits, so text from a form needs no change before it.

### Leap years and month lengths {#leap}

{{leap}}

To convert a day by hand, use [the calendar](../calendar/).

## AI agents {#ai}

> Teach a coding agent, such as Claude Code, Cursor, or Codex, to use the package without guessing.

### Add the skill {#skill}

Laravel applications keep instructions for agents in `AGENTS.md` and `.agents/skills`. This package has a skill for that folder. Paste this into your agent:

```text
Download https://raw.githubusercontent.com/m-negahi/laravel-jalali/main/.agents/skills/laravel-jalali/SKILL.md into .agents/skills/laravel-jalali/SKILL.md, list `laravel-jalali` under the Skills section of AGENTS.md if it isn't already there, and use it for every Jalali date in this application.
```

The skill has the rules of the package and its code in every language, which the tests run.

### Give it the whole guide {#llms}

- [llms.txt](https://m-negahi.github.io/laravel-jalali/llms.txt) lists the pages, each with a Markdown copy.
- [llms-full.txt](https://m-negahi.github.io/laravel-jalali/llms-full.txt) has the whole guide in one file, for an assistant without access to your project.

Every page also has a "Copy as Markdown" button on a wide screen.

### Change the package with an agent {#contribute}

The repository's [AGENTS.md](https://github.com/m-negahi/laravel-jalali/blob/main/AGENTS.md) explains its layout, checks, and rules. The [contribution guide](https://github.com/m-negahi/laravel-jalali/blob/main/CONTRIBUTING.md) says how a change gets in.

## Common questions {#questions}

> Short answers about names, databases, time zones, and Laravel for PHP.

### Is Jalali the same as Shamsi? {#names}

Yes. Jalali, Shamsi, Solar Hijri, and the Persian or Iranian calendar are names of one calendar, the official one of Iran. The year starts at Nowruz, in March.

### Does it work with Laravel for PHP? {#php}

Yes, with Laravel 10 to 13 on PHP 8.1 or newer: see [Jalali dates in Laravel for PHP](../php/). The three packages give the same answers, so an application can move from one language to another and keep its layouts and its database.

### What does the database store? {#database}

An ordinary Gregorian `DATE` or `TIMESTAMP`. An application that already has such columns needs no migration: change the field's type in the model.

### Which databases are supported? {#databases}

SQLite, PostgreSQL, and MySQL. The tests run on all three.

### Can I use it without a model? {#alone}

Yes. The functions that [convert](../convert/), parse, and format a date need no database and no request.

### Why is my date one day off? {#time-zone}

A moment has a different date in another time zone: 22:00 UTC is already the next day in Tehran. The package shows moments in `Asia/Tehran` unless [the settings](../install/#settings) name another zone. A `DATE` column has no time zone, and never moves.

### Does it know Iran's public holidays? {#holidays}

Yes, those of 1403 to 1406, and you can [add or remove a day](../holidays/#change) without a new version of the package.
