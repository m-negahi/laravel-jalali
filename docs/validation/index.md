# Validate Jalali dates in Laravel

Refuse a day that doesn't exist, compare it with another field, or ask for a working day or an age.

## A form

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

Laravel checks a field's type before its rules, and says only that the field is invalid when the text isn't a date. In Go, `jrule.Field` says that it must be a valid Jalali date. In Rust, the `invalid` message does. All messages come with Persian and Arabic translations.

## Rules

| Rule | Requires |
| --- | --- |
| `Date` (Go), `date()` (Rust) | A real Jalali date |
| `DateTime` (Go), `datetime()` (Rust) | A real Jalali date with a time |
| `Format("d/m/Y")` (Go), `format(["d/m/Y"])` (Rust) | Text in one of the layouts |
| `After(x)` (Go), `after(x)` (Rust) `AfterOrEqual(x)` (Go), `after_or_equal(x)` (Rust) | A date after `x`, or from `x` |
| `Before(x)` (Go), `before(x)` (Rust) `BeforeOrEqual(x)` (Go), `before_or_equal(x)` (Rust) | A date before `x`, or up to `x` |
| `Equal(x)` (Go), `equal(x)` (Rust) `NotEqual(x)` (Go), `not_equal(x)` (Rust) | The same date as `x`, or another |
| `Between(x, y)` (Go), `between(x, y)` (Rust) | A date from `x` to `y` |
| `AfterToday` (Go), `after_today()` (Rust) `TodayOrAfter` (Go), `today_or_after()` (Rust) | A date after today, or from today |
| `BeforeToday` (Go), `before_today()` (Rust) `TodayOrBefore` (Go), `today_or_before()` (Rust) | A date before today, or up to today |
| `Future` (Go), `future()` (Rust) `Past` (Go), `past()` (Rust) | A moment after or before now |
| `WorkingDay` (Go), `working_day()` (Rust) | A day that is neither in the weekend nor [a holiday](../holidays/) |
| `MinAge(18)` (Go), `min_age(18)` (Rust) `MaxAge(60)` (Go), `max_age(60)` (Rust) | The birthday of someone of that age |

## What a rule compares with

`x` is another field (`&f.StartsOn` (Go), `"starts_on"` (Rust)), a date as text (`"1405/01/01"`), or a date. The rules read Persian and Arabic digits, and refuse a Gregorian date such as `2026-12-26`.

A date compares with a moment by its day. A field for a date and time that is sent as a date alone is its midnight, and is compared as that. In Go, use the `DateTime` rule on a `string` field, because a `jalali.DateTime` always has a time.

