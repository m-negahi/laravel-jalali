package jalali

import (
	"context"
	"database/sql/driver"
	"fmt"
	"time"

	"go.laravel.com/date"
)

// DateTime is a moment shown in the Jalali calendar, such as when an order was
// paid:
//
//	type Order struct {
//		ID     int64            `json:"id"`
//		PaidAt *jalali.DateTime `json:"paid_at"`
//	}
//
// A DateTime reads and writes a timestamp column, which keeps holding the
// moment in UTC, and it is the Jalali date and time in JSON and in forms
// ("1405-10-05 14:30:00"), in the default time zone.
//
// Every method that changes a DateTime returns a new one. Compare moments with
// [DateTime.Equal] rather than ==, which also compares their time zones.
type DateTime struct {
	t time.Time
}

// NewDateTime returns a moment in the default time zone, or an error when the
// date isn't a real day or the time isn't a time of day.
func NewDateTime(year, month, day, hour, minute, second int) (DateTime, error) {
	d, err := NewDate(year, month, day)
	if err != nil {
		return DateTime{}, err
	}
	if !IsValidTime(hour, minute, second) {
		return DateTime{}, fmt.Errorf("jalali: %02d:%02d:%02d isn't a time of day", hour, minute, second)
	}

	return d.At(hour, minute, second), nil
}

// Now returns the current time in the default time zone, from the
// application's clock, so time travel in tests moves it.
func Now(ctx context.Context) DateTime {
	return From(date.Now(ctx))
}

// From converts a time to the default time zone, which is Asia/Tehran unless
// you change it. To keep t's own time zone, use [FromLocal].
func From(t time.Time) DateTime {
	return DateTime{t.In(settings().location)}
}

// FromLocal converts a time and keeps its time zone.
func FromLocal(t time.Time) DateTime {
	return DateTime{t}
}

// FromUnix converts seconds since 1 January 1970 UTC.
func FromUnix(seconds int64) DateTime {
	return From(time.Unix(seconds, 0))
}

// clockOn returns a time of day on d. When the clock moves back and shows that
// time twice, it returns the first one. When the clock skips it, as Iran's did
// at midnight each spring until 2022, it returns the time that is as much later
// as the clock moved, so 00:30 becomes 01:30.
func clockOn(d Date, hour, minute, second, nanosecond int, loc *time.Location) time.Time {
	return clockAt(d.utc(), hour, minute, second, nanosecond, loc)
}

func clockAt(g time.Time, hour, minute, second, nanosecond int, loc *time.Location) time.Time {
	at := func(loc *time.Location) time.Time {
		return time.Date(g.Year(), g.Month(), g.Day(), hour, minute, second, nanosecond, loc)
	}
	shows := func(t time.Time) bool {
		h, m, s := t.Clock()
		return h == hour && m == minute && s == second && t.Day() == g.Day()
	}

	t := at(loc)
	_, before := t.Add(-24 * time.Hour).Zone()
	if first := at(time.FixedZone("", before)).In(loc); shows(first) || !shows(t) && IsValidTime(hour, minute, second) {
		return first
	}

	return t
}

// Time returns the moment as a [time.Time].
func (t DateTime) Time() time.Time {
	return t.t
}

// Unix returns the seconds since 1 January 1970 UTC.
func (t DateTime) Unix() int64 {
	return t.t.Unix()
}

// IsZero reports whether t is the zero value DateTime{}.
func (t DateTime) IsZero() bool {
	return t.t.IsZero()
}

// Location returns the time zone that t shows its date and time in.
func (t DateTime) Location() *time.Location {
	return t.t.Location()
}

// In returns the same moment in another time zone.
func (t DateTime) In(loc *time.Location) DateTime {
	return DateTime{t.t.In(loc)}
}

// Date returns the Jalali date in t's time zone.
func (t DateTime) Date() Date {
	return fromUnixDays(int(floorDiv64(t.local(), 86400)))
}

// local returns the seconds since 1970 that t's clock shows.
func (t DateTime) local() int64 {
	_, offset := t.t.Zone()

	return t.t.Unix() + int64(offset)
}

func floorDiv64(a, b int64) int64 {
	q := a / b
	if a%b < 0 {
		q--
	}

	return q
}

// Year returns the Jalali year.
func (t DateTime) Year() int { return t.Date().Year }

// Month returns the Jalali month, from 1 to 12.
func (t DateTime) Month() int { return t.Date().Month }

// Day returns the day of the month.
func (t DateTime) Day() int { return t.Date().Day }

// Hour returns the hour, from 0 to 23.
func (t DateTime) Hour() int { return t.t.Hour() }

// Minute returns the minute, from 0 to 59.
func (t DateTime) Minute() int { return t.t.Minute() }

// Second returns the second, from 0 to 59.
func (t DateTime) Second() int { return t.t.Second() }

// Nanosecond returns the nanosecond within the second.
func (t DateTime) Nanosecond() int { return t.t.Nanosecond() }

// MonthName returns the month's name in the default language, such as "دی".
func (t DateTime) MonthName() string { return t.Format("F") }

// Weekday returns the day of the week.
func (t DateTime) Weekday() Weekday { return t.Date().Weekday() }

// DayOfYear returns the day of the year, from 1 to 366.
func (t DateTime) DayOfYear() int { return t.Date().DayOfYear() }

// WeekOfYear returns the week of the year, as [Date.WeekOfYear] counts it.
func (t DateTime) WeekOfYear() int { return t.Date().WeekOfYear() }

// Quarter returns the season, from 1 for spring to 4 for winter.
func (t DateTime) Quarter() int { return t.Date().Quarter() }

// DaysInMonth returns the number of days in the month.
func (t DateTime) DaysInMonth() int { return t.Date().DaysInMonth() }

// IsLeapYear reports whether the year has 366 days.
func (t DateTime) IsLeapYear() bool { return t.Date().IsLeapYear() }

// WithDate returns the same time of day on another date.
func (t DateTime) WithDate(d Date) DateTime {
	if d == t.Date() {
		return t
	}
	hour, minute, second := t.t.Clock()

	return DateTime{clockOn(d, hour, minute, second, t.t.Nanosecond(), t.t.Location())}
}

// WithTime returns another time of day on the same date.
func (t DateTime) WithTime(hour, minute, second int) DateTime {
	return t.Date().AtIn(hour, minute, second, t.t.Location())
}

// WithTimeString returns the time of day that text writes, such as "14:30" or
// "14:30:05", on the same date.
func (t DateTime) WithTimeString(text string) (DateTime, error) {
	r := newReader(text)
	clock := [3]int{}
	ok := false
	for i := range clock {
		if i > 0 && !r.literal(":") {
			break
		}
		if clock[i], ok = r.number(1, 2); !ok {
			break
		}
	}
	if !ok || r.rest != "" || !IsValidTime(clock[0], clock[1], clock[2]) {
		return DateTime{}, fmt.Errorf("jalali: %q isn't a time of day written as 14:30:05", text)
	}

	return t.WithTime(clock[0], clock[1], clock[2]), nil
}

// WithYear returns t in another year, as [Date.WithYear] does.
func (t DateTime) WithYear(year int) DateTime { return t.WithDate(t.Date().WithYear(year)) }

// WithMonth returns t in another month, as [Date.WithMonth] does.
func (t DateTime) WithMonth(month int) DateTime { return t.WithDate(t.Date().WithMonth(month)) }

// WithDay returns t on another day of its month, as [Date.WithDay] does.
func (t DateTime) WithDay(day int) DateTime { return t.WithDate(t.Date().WithDay(day)) }

// WithHour returns t at another hour.
func (t DateTime) WithHour(hour int) DateTime { return t.withClock(hour, t.Minute(), t.Second()) }

// WithMinute returns t at another minute.
func (t DateTime) WithMinute(minute int) DateTime { return t.withClock(t.Hour(), minute, t.Second()) }

// WithSecond returns t at another second.
func (t DateTime) WithSecond(second int) DateTime { return t.withClock(t.Hour(), t.Minute(), second) }

// withClock is WithTime with t's fraction of a second.
func (t DateTime) withClock(hour, minute, second int) DateTime {
	return DateTime{clockOn(t.Date(), hour, minute, second, t.t.Nanosecond(), t.t.Location())}
}

// Add returns t moved by a duration, such as 90 * time.Minute.
func (t DateTime) Add(d time.Duration) DateTime { return DateTime{t.t.Add(d)} }

// AddSeconds returns t n seconds later, or earlier when n is negative.
func (t DateTime) AddSeconds(n int) DateTime { return t.addSeconds(n, 1) }

// addSeconds moves t by n units of a number of seconds. A time.Duration ends
// after 292 years, so it adds to the Unix time, and stops where Laravel's times
// do, at the end of the year 9999.
func (t DateTime) addSeconds(n int, unit int64) DateTime {
	const first, last = -377705023201, 253402207200

	seconds, nanoseconds := t.t.Unix()+min(max(int64(n), first), last)*unit, t.t.Nanosecond()
	if seconds < first {
		seconds, nanoseconds = first, 0
	} else if seconds > last {
		seconds, nanoseconds = last, 999_999_999
	}

	return DateTime{time.Unix(seconds, int64(nanoseconds)).In(t.t.Location())}
}

// AddMinutes returns t n minutes later, or earlier when n is negative.
func (t DateTime) AddMinutes(n int) DateTime { return t.addSeconds(n, 60) }

// AddHours returns t n hours later, or earlier when n is negative.
func (t DateTime) AddHours(n int) DateTime { return t.addSeconds(n, 3600) }

// AddDays returns t at the same time of day n days later, or earlier when n is
// negative.
func (t DateTime) AddDays(n int) DateTime { return t.WithDate(t.Date().AddDays(n)) }

// AddWeeks returns t at the same time of day n weeks later.
func (t DateTime) AddWeeks(n int) DateTime { return t.AddDays(7 * limited(n)) }

// AddMonths returns t at the same time of day n months later, stopping at the
// end of a shorter month as [Date.AddMonths] does.
func (t DateTime) AddMonths(n int) DateTime { return t.WithDate(t.Date().AddMonths(n)) }

// AddYears returns t at the same time of day n years later. A year after
// 30 Esfand is 29 Esfand.
func (t DateTime) AddYears(n int) DateTime { return t.WithDate(t.Date().AddYears(n)) }

func (t DateTime) startOf(d Date) DateTime {
	return d.AtIn(0, 0, 0, t.t.Location())
}

func (t DateTime) endOf(d Date) DateTime {
	return DateTime{clockAt(d.utc().AddDate(0, 0, 1), 0, 0, 0, 0, t.t.Location()).Add(-1)}
}

// StartOfMinute returns the first instant of t's minute.
func (t DateTime) StartOfMinute() DateTime {
	return t.Add(-time.Duration(t.Second())*time.Second - time.Duration(t.Nanosecond()))
}

// EndOfMinute returns the last instant of t's minute.
func (t DateTime) EndOfMinute() DateTime { return t.StartOfMinute().Add(time.Minute - 1) }

// StartOfHour returns the first instant of t's hour.
func (t DateTime) StartOfHour() DateTime {
	start := t.StartOfMinute().AddMinutes(-t.Minute())
	if start.Hour() != t.Hour() {
		// The clock moved to the middle of the hour.
		moved, _ := t.t.ZoneBounds()
		return DateTime{moved.In(t.t.Location())}
	}

	return start
}

// EndOfHour returns the last instant of t's hour.
func (t DateTime) EndOfHour() DateTime { return t.StartOfMinute().AddMinutes(60 - t.Minute()).Add(-1) }

// StartOfDay returns the first instant of t's day.
func (t DateTime) StartOfDay() DateTime { return t.startOf(t.Date()) }

// EndOfDay returns the last instant of t's day.
func (t DateTime) EndOfDay() DateTime { return t.endOf(t.Date()) }

// StartOfWeek returns the first instant of the Saturday of t's week.
func (t DateTime) StartOfWeek() DateTime { return t.startOf(t.Date().StartOfWeek()) }

// EndOfWeek returns the last instant of the Friday of t's week.
func (t DateTime) EndOfWeek() DateTime { return t.endOf(t.Date().EndOfWeek()) }

// StartOfMonth returns the first instant of t's Jalali month.
func (t DateTime) StartOfMonth() DateTime { return t.startOf(t.Date().StartOfMonth()) }

// EndOfMonth returns the last instant of t's Jalali month.
func (t DateTime) EndOfMonth() DateTime { return t.endOf(t.Date().EndOfMonth()) }

// StartOfQuarter returns the first instant of t's season.
func (t DateTime) StartOfQuarter() DateTime { return t.startOf(t.Date().StartOfQuarter()) }

// EndOfQuarter returns the last instant of t's season.
func (t DateTime) EndOfQuarter() DateTime { return t.endOf(t.Date().EndOfQuarter()) }

// StartOfYear returns the first instant of 1 Farvardin.
func (t DateTime) StartOfYear() DateTime { return t.startOf(t.Date().StartOfYear()) }

// EndOfYear returns the last instant of Esfand.
func (t DateTime) EndOfYear() DateTime { return t.endOf(t.Date().EndOfYear()) }

// Compare returns -1 when t is before other, 1 when it is after, and 0 when
// they are the same moment.
func (t DateTime) Compare(other DateTime) int { return t.t.Compare(other.t) }

// Equal reports whether t and other are the same moment.
func (t DateTime) Equal(other DateTime) bool { return t.t.Equal(other.t) }

// Before reports whether t is earlier than other.
func (t DateTime) Before(other DateTime) bool { return t.t.Before(other.t) }

// After reports whether t is later than other.
func (t DateTime) After(other DateTime) bool { return t.t.After(other.t) }

// Between reports whether t is from a to b, both included, in either order.
func (t DateTime) Between(a, b DateTime) bool { return t.Compare(a)*t.Compare(b) <= 0 }

// Min returns the earlier of t and other.
func (t DateTime) Min(other DateTime) DateTime {
	if other.Before(t) {
		return other
	}

	return t
}

// Max returns the later of t and other.
func (t DateTime) Max(other DateTime) DateTime {
	if other.After(t) {
		return other
	}

	return t
}

// Closest returns whichever of a and b is closer to t.
func (t DateTime) Closest(a, b DateTime) DateTime {
	if t.distance(b).Compare(t.distance(a)) < 0 {
		return b
	}

	return a
}

// distance returns the length of time between t and other after 1970, because a
// time.Duration ends after 292 years.
func (t DateTime) distance(other DateTime) time.Time {
	a, b := t.Min(other).t, t.Max(other).t

	return time.Unix(b.Unix()-a.Unix(), int64(b.Nanosecond()-a.Nanosecond()))
}

// Farthest returns whichever of a and b is farther from t.
func (t DateTime) Farthest(a, b DateTime) DateTime {
	if t.distance(b).Compare(t.distance(a)) > 0 {
		return b
	}

	return a
}

// DiffInSeconds returns the whole seconds from t to other, negative when other
// is earlier, as every Diff method is.
func (t DateTime) DiffInSeconds(other DateTime) int {
	seconds := other.t.Unix() - t.t.Unix()
	switch nanoseconds := other.t.Nanosecond() - t.t.Nanosecond(); {
	case seconds > 0 && nanoseconds < 0:
		seconds--
	case seconds < 0 && nanoseconds > 0:
		seconds++
	}

	return int(seconds)
}

// DiffInMinutes returns the whole minutes from t to other.
func (t DateTime) DiffInMinutes(other DateTime) int { return t.DiffInSeconds(other) / 60 }

// DiffInHours returns the whole hours from t to other.
func (t DateTime) DiffInHours(other DateTime) int { return t.DiffInSeconds(other) / 3600 }

// DiffInDays returns the whole days from t to other. A day ends at the same
// time of day, even when it is 23 or 25 hours long.
func (t DateTime) DiffInDays(other DateTime) int {
	return t.whole(other, t.Date().DiffInDays(other.In(t.Location()).Date()), t.AddDays)
}

// DiffInWeeks returns the whole weeks from t to other.
func (t DateTime) DiffInWeeks(other DateTime) int { return t.DiffInDays(other) / 7 }

// DiffInMonths returns the whole Jalali months from t to other.
func (t DateTime) DiffInMonths(other DateTime) int {
	o := other.In(t.Location()).Date()

	return t.whole(other, (o.Year-t.Year())*12+o.Month-t.Month(), t.AddMonths)
}

// DiffInYears returns the whole Jalali years from t to other.
func (t DateTime) DiffInYears(other DateTime) int { return t.DiffInMonths(other) / 12 }

// whole drops a unit that t doesn't complete before it reaches other.
func (t DateTime) whole(other DateTime, n int, add func(int) DateTime) int {
	switch reached := add(n); {
	case n > 0 && reached.After(other):
		n--
	case n < 0 && reached.Before(other):
		n++
	}

	return n
}

// IsPast reports whether t is before now.
func (t DateTime) IsPast(ctx context.Context) bool { return t.Before(Now(ctx)) }

// IsFuture reports whether t is after now.
func (t DateTime) IsFuture(ctx context.Context) bool { return t.After(Now(ctx)) }

func (t DateTime) today(ctx context.Context) Date { return Now(ctx).In(t.Location()).Date() }

// IsToday reports whether t is today, in t's time zone. For the other checks,
// such as [Date.IsCurrentMonth], call them on [DateTime.Date].
func (t DateTime) IsToday(ctx context.Context) bool { return t.Date() == t.today(ctx) }

// IsTomorrow reports whether t is tomorrow, in t's time zone.
func (t DateTime) IsTomorrow(ctx context.Context) bool {
	return t.Date() == t.today(ctx).AddDays(1)
}

// IsYesterday reports whether t was yesterday, in t's time zone.
func (t DateTime) IsYesterday(ctx context.Context) bool {
	return t.Date() == t.today(ctx).AddDays(-1)
}

// IsWeekend reports whether t is in the weekend, as [Date.IsWeekend] does.
func (t DateTime) IsWeekend() bool { return t.Date().IsWeekend() }

// IsWeekday reports whether t isn't in the weekend.
func (t DateTime) IsWeekday() bool { return !t.IsWeekend() }

// IsHoliday reports whether t is on a holiday, as [Date.IsHoliday] does.
func (t DateTime) IsHoliday() bool { return t.Date().IsHoliday() }

// IsWorkingDay reports whether t is on a working day, as [Date.IsWorkingDay]
// does.
func (t DateTime) IsWorkingDay() bool { return t.Date().IsWorkingDay() }

// IsSameDay reports whether t and other are on the same date, in t's time zone.
func (t DateTime) IsSameDay(other DateTime) bool {
	return t.Date() == other.In(t.Location()).Date()
}

// IsSameAs reports whether t and other format to the same text, so
// IsSameAs("Y-m", other) compares their months.
func (t DateTime) IsSameAs(layout string, other DateTime) bool {
	return t.Format(layout) == other.In(t.Location()).Format(layout)
}

// ForHumans describes t relative to now in the default language, in its largest
// whole unit, such as "3 دقیقه قبل" or "2 ماه بعد".
func (t DateTime) ForHumans(ctx context.Context) string {
	return t.ForHumansIn(ctx, settings().Locale)
}

// ForHumansIn is [DateTime.ForHumans] in another language.
func (t DateTime) ForHumansIn(ctx context.Context, locale Locale) string {
	return t.DiffForHumansIn(locale, Now(ctx))
}

// DiffForHumans describes t relative to another moment in the default language.
func (t DateTime) DiffForHumans(other DateTime) string {
	return t.DiffForHumansIn(settings().Locale, other)
}

// DiffForHumansIn is [DateTime.DiffForHumans] in another language.
func (t DateTime) DiffForHumansIn(locale Locale, other DateTime) string {
	other = other.In(t.Location())
	messages := locale.messages()
	if days := other.DiffInDays(t); days != 0 {
		if years := other.DiffInYears(t); years != 0 {
			return messages.relative(years, unitYear)
		}
		if months := other.DiffInMonths(t); months != 0 {
			return messages.relative(months, unitMonth)
		}
		if weeks := days / 7; weeks != 0 {
			return messages.relative(weeks, unitWeek)
		}

		return messages.relative(days, unitDay)
	}
	seconds := other.DiffInSeconds(t)
	switch {
	case seconds/3600 != 0:
		return messages.relative(seconds/3600, unitHour)
	case seconds/60 != 0:
		return messages.relative(seconds/60, unitMinute)
	case seconds != 0:
		return messages.relative(seconds, unitSecond)
	}

	return messages.Now
}

// String returns the date and time in the default format, such as
// "1405-10-05 14:30:00".
func (t DateTime) String() string {
	return t.Format(settings().DateTimeFormat)
}

// MarshalText encodes t in the default time zone and format, so JSON shows the
// Jalali date and time. The default format leaves out fractions of a second. A
// zero DateTime is empty.
func (t DateTime) MarshalText() ([]byte, error) {
	if t.IsZero() {
		return nil, nil
	}

	return []byte(From(t.t).String()), nil
}

// UnmarshalText reads a Jalali date and time in the default format, or in any of
// the forms that [Parse] does.
func (t *DateTime) UnmarshalText(text []byte) error {
	if len(text) == 0 {
		*t = DateTime{}
		return nil
	}
	// Parse reads the usual format by itself, and faster.
	if s := settings(); s.DateTimeFormat != usualDateTimeFormat {
		if parsed, ok := readFormat(s.DateTimeFormat, string(text), s.location); ok {
			*t = parsed
			return nil
		}
	}
	parsed, err := Parse(string(text))
	if err != nil {
		return err
	}
	*t = parsed

	return nil
}

// columnLayout is how Laravel writes a time to SQLite. MySQL and PostgreSQL
// read it too, because Laravel's connections run in UTC.
const columnLayout = "2006-01-02 15:04:05.999999"

// Value implements [driver.Valuer] with the moment in UTC, to the microsecond.
func (t DateTime) Value() (driver.Value, error) {
	if t.IsZero() {
		return nil, fmt.Errorf("jalali: a zero jalali.DateTime can't be stored: use a *jalali.DateTime for a column that may be NULL")
	}

	return t.t.UTC().Format(columnLayout), nil
}

// Scan implements [database/sql.Scanner] by reading the moment that a timestamp
// column holds, in the default time zone.
func (t *DateTime) Scan(src any) error {
	var text string
	switch src := src.(type) {
	case nil:
		return fmt.Errorf("jalali: the column is NULL, which a jalali.DateTime can't hold: declare the field as a *jalali.DateTime")
	case time.Time:
		*t = From(src)
		return nil
	case string:
		text = src
	case []byte:
		text = string(src)
	default:
		return fmt.Errorf("jalali: a timestamp column holds a time or text, but this one holds a %T", src)
	}

	for _, layout := range []string{
		"2006-01-02 15:04:05.999999999", "2006-01-02 15:04:05.999999999Z07:00", "2006-01-02 15:04:05.999999999Z07",
		"2006-01-02T15:04:05.999999999", time.RFC3339Nano, "2006-01-02 15:04", "2006-01-02T15:04", time.DateOnly,
	} {
		if parsed, err := time.ParseInLocation(layout, text, time.UTC); err == nil {
			*t = From(parsed)
			return nil
		}
	}

	return fmt.Errorf("jalali: %q isn't a time that a database writes", text)
}
