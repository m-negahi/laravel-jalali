package jalali

import (
	"cmp"
	"context"
	"database/sql/driver"
	"fmt"
	"time"

	"go.laravel.com/date"
)

// Date is a day of the Jalali calendar without a time of day, such as a
// birthday or an invoice's due date:
//
//	type User struct {
//		ID       int64        `json:"id"`
//		Birthday *jalali.Date `json:"birthday"`
//	}
//
// A Date reads and writes a DATE column, which keeps holding the Gregorian
// date, and it is the Jalali date in JSON and in forms ("1370-05-12"). Compare
// dates with ==, [Date.Before], and [Date.After].
//
// Arithmetic that leaves the calendar stops at its first day, 1-01-01, or at its
// last, 9378-10-10, which is 31 December 9999.
type Date struct {
	Year  int
	Month int
	Day   int
}

// NewDate returns a date, or an error when it isn't a real day, such as
// 30 Esfand of a year that isn't a leap year.
func NewDate(year, month, day int) (Date, error) {
	if !IsValidDate(year, month, day) {
		return Date{}, fmt.Errorf("jalali: %04d-%02d-%02d isn't a Jalali date", year, month, day)
	}

	return Date{year, month, day}, nil
}

// D is [NewDate] for a date written in code, such as D(1405, 10, 5). It panics
// when the date isn't a real day.
func D(year, month, day int) Date {
	d, err := NewDate(year, month, day)
	if err != nil {
		panic(err)
	}

	return d
}

// DateOf returns the date that t falls on in the default time zone, which is
// Asia/Tehran unless you change it. For another zone, use From(t).In(loc).Date().
func DateOf(t time.Time) Date {
	return From(t).Date()
}

// FromDate converts a Gregorian date. One before the calendar starts on
// 21 March 622 is its first day.
func FromDate(d date.Date) Date {
	return fromUnixDays(int(d.In(time.UTC).Unix() / 86400))
}

// Today returns today's date in the default time zone, from the application's
// clock.
func Today(ctx context.Context) Date {
	return Now(ctx).Date()
}

// Tomorrow returns the date after [Today].
func Tomorrow(ctx context.Context) Date {
	return Today(ctx).AddDays(1)
}

// Yesterday returns the date before [Today].
func Yesterday(ctx context.Context) Date {
	return Today(ctx).AddDays(-1)
}

// IsZero reports whether d is the zero value Date{}.
func (d Date) IsZero() bool {
	return d == Date{}
}

// IsValid reports whether d is a real day.
func (d Date) IsValid() bool {
	return IsValidDate(d.Year, d.Month, d.Day)
}

// Gregorian returns the same day in the Gregorian calendar.
func (d Date) Gregorian() date.Date {
	return date.Of(d.utc())
}

func (d Date) utc() time.Time {
	return time.Unix(int64(unixDays(d.Year, d.Month, d.Day))*86400, 0).UTC()
}

// At returns the date at a time of day in the default time zone.
func (d Date) At(hour, minute, second int) DateTime {
	return d.AtIn(hour, minute, second, settings().location)
}

// AtIn returns the date at a time of day in loc.
func (d Date) AtIn(hour, minute, second int, loc *time.Location) DateTime {
	return DateTime{clockOn(d, hour, minute, second, 0, loc)}
}

// StartOfDay returns the first instant of the date in the default time zone.
func (d Date) StartOfDay() DateTime {
	return d.At(0, 0, 0)
}

// EndOfDay returns the last instant of the date in the default time zone.
func (d Date) EndOfDay() DateTime {
	return d.StartOfDay().EndOfDay()
}

// MonthName returns the month's name in the default language, such as "دی".
func (d Date) MonthName() string {
	return d.Format("F")
}

// Weekday returns the day of the week.
func (d Date) Weekday() Weekday {
	return Weekday(floorMod(unixDays(d.Year, d.Month, d.Day)+5, 7))
}

// DayOfYear returns the day of the year, from 1 to 366.
func (d Date) DayOfYear() int {
	return unixDays(d.Year, d.Month, d.Day) - unixDays(d.Year, 1, 1) + 1
}

// WeekOfYear returns the week of the year, from 1 to 54. Weeks start on
// Saturday, and 1 Farvardin is in the first one.
func (d Date) WeekOfYear() int {
	return (d.DayOfYear() + int(Date{d.Year, 1, 1}.Weekday()) + 6) / 7
}

// Quarter returns the season, from 1 for spring to 4 for winter.
func (d Date) Quarter() int {
	return (d.Month + 2) / 3
}

// DaysInMonth returns the number of days in the date's month.
func (d Date) DaysInMonth() int {
	return DaysInMonth(d.Year, d.Month)
}

// IsLeapYear reports whether the date's year has 366 days.
func (d Date) IsLeapYear() bool {
	return IsLeapYear(d.Year)
}

// WithYear returns the date in another year. 30 Esfand becomes 29 Esfand in a
// year that isn't a leap year.
func (d Date) WithYear(year int) Date {
	return clamped(year, d.Month, d.Day)
}

// WithMonth returns the date in another month of its year, on the month's last
// day when it is shorter. A month past 12 or before 1 moves the year.
func (d Date) WithMonth(month int) Date {
	return d.AddMonths(month - d.Month)
}

// WithDay returns another day of the date's month. A day past the end of the
// month is the month's last day.
func (d Date) WithDay(day int) Date {
	return clamped(d.Year, d.Month, max(day, 1))
}

func clamped(year, month, day int) Date {
	day = min(day, DaysInMonth(year, month))
	if year < minYear || year >= maxYear {
		return fromUnixDays(unixDays(limited(year), month, day))
	}

	return Date{year, month, day}
}

// AddDays returns the date n days later, or earlier when n is negative.
func (d Date) AddDays(n int) Date {
	return fromUnixDays(unixDays(d.Year, d.Month, d.Day) + limited(n))
}

// AddWeeks returns the date n weeks later, or earlier when n is negative.
func (d Date) AddWeeks(n int) Date {
	return d.AddDays(7 * limited(n))
}

// AddMonths returns the date n months later, or earlier when n is negative. It
// stops at the end of a shorter month, so a month after 31 Shahrivar is
// 30 Mehr.
func (d Date) AddMonths(n int) Date {
	months := d.Year*12 + d.Month - 1 + limited(n)

	return clamped(floorDiv(months, 12), floorMod(months, 12)+1, d.Day)
}

// AddYears returns the date n years later, or earlier when n is negative. A
// year after 30 Esfand is 29 Esfand.
func (d Date) AddYears(n int) Date {
	return d.AddMonths(12 * limited(n))
}

// StartOfWeek returns the Saturday that starts the date's week.
func (d Date) StartOfWeek() Date {
	return d.AddDays(-int(d.Weekday()))
}

// EndOfWeek returns the Friday that ends the date's week.
func (d Date) EndOfWeek() Date {
	return d.AddDays(6 - int(d.Weekday()))
}

// StartOfMonth returns the first day of the date's month.
func (d Date) StartOfMonth() Date {
	return Date{d.Year, d.Month, 1}
}

// EndOfMonth returns the last day of the date's month.
func (d Date) EndOfMonth() Date {
	return clamped(d.Year, d.Month, 31)
}

// StartOfQuarter returns the first day of the date's season.
func (d Date) StartOfQuarter() Date {
	return Date{d.Year, d.Quarter()*3 - 2, 1}
}

// EndOfQuarter returns the last day of the date's season.
func (d Date) EndOfQuarter() Date {
	return Date{d.Year, d.Quarter() * 3, 1}.EndOfMonth()
}

// StartOfYear returns 1 Farvardin of the date's year.
func (d Date) StartOfYear() Date {
	return Date{d.Year, 1, 1}
}

// EndOfYear returns the last day of Esfand of the date's year.
func (d Date) EndOfYear() Date {
	return Date{d.Year, 12, 1}.EndOfMonth()
}

// Compare returns -1 when d is before other, 1 when it is after, and 0 when
// they are the same day.
func (d Date) Compare(other Date) int {
	return cmp.Or(cmp.Compare(d.Year, other.Year), cmp.Compare(d.Month, other.Month), cmp.Compare(d.Day, other.Day))
}

// Before reports whether d is earlier than other.
func (d Date) Before(other Date) bool {
	return d.Compare(other) < 0
}

// After reports whether d is later than other.
func (d Date) After(other Date) bool {
	return d.Compare(other) > 0
}

// Between reports whether d is from a to b, both included, in either order.
func (d Date) Between(a, b Date) bool {
	return d.Compare(a)*d.Compare(b) <= 0
}

// DiffInDays returns the days from d to other, negative when other is earlier.
func (d Date) DiffInDays(other Date) int {
	return unixDays(other.Year, other.Month, other.Day) - unixDays(d.Year, d.Month, d.Day)
}

// DiffInWeeks returns the whole weeks from d to other.
func (d Date) DiffInWeeks(other Date) int {
	return d.DiffInDays(other) / 7
}

// DiffInMonths returns the whole Jalali months from d to other, negative when
// other is earlier.
func (d Date) DiffInMonths(other Date) int {
	months := (other.Year-d.Year)*12 + other.Month - d.Month
	switch reached := d.AddMonths(months); {
	case months > 0 && reached.After(other):
		months--
	case months < 0 && reached.Before(other):
		months++
	}

	return months
}

// DiffInYears returns the whole Jalali years from d to other, negative when
// other is earlier.
func (d Date) DiffInYears(other Date) int {
	return d.DiffInMonths(other) / 12
}

// Age returns how many years old someone born on d is today.
func (d Date) Age(ctx context.Context) int {
	return d.DiffInYears(Today(ctx))
}

// IsToday reports whether d is today.
func (d Date) IsToday(ctx context.Context) bool {
	return d == Today(ctx)
}

// IsTomorrow reports whether d is tomorrow.
func (d Date) IsTomorrow(ctx context.Context) bool {
	return d == Tomorrow(ctx)
}

// IsYesterday reports whether d is yesterday.
func (d Date) IsYesterday(ctx context.Context) bool {
	return d == Yesterday(ctx)
}

// IsPast reports whether d is before today.
func (d Date) IsPast(ctx context.Context) bool {
	return d.Before(Today(ctx))
}

// IsFuture reports whether d is after today.
func (d Date) IsFuture(ctx context.Context) bool {
	return d.After(Today(ctx))
}

// IsCurrentWeek reports whether d is in this week.
func (d Date) IsCurrentWeek(ctx context.Context) bool {
	return d.StartOfWeek() == Today(ctx).StartOfWeek()
}

// IsNextWeek reports whether d is in the week after this one.
func (d Date) IsNextWeek(ctx context.Context) bool {
	return d.StartOfWeek() == Today(ctx).AddWeeks(1).StartOfWeek()
}

// IsLastWeek reports whether d is in the week before this one.
func (d Date) IsLastWeek(ctx context.Context) bool {
	return d.StartOfWeek() == Today(ctx).AddWeeks(-1).StartOfWeek()
}

// IsCurrentMonth reports whether d is in this month of this year.
func (d Date) IsCurrentMonth(ctx context.Context) bool {
	return d.IsSameMonth(Today(ctx))
}

// IsNextMonth reports whether d is in the month after this one.
func (d Date) IsNextMonth(ctx context.Context) bool {
	return d.IsSameMonth(Today(ctx).AddMonths(1))
}

// IsLastMonth reports whether d is in the month before this one.
func (d Date) IsLastMonth(ctx context.Context) bool {
	return d.IsSameMonth(Today(ctx).AddMonths(-1))
}

// IsCurrentYear reports whether d is in this year.
func (d Date) IsCurrentYear(ctx context.Context) bool {
	return d.Year == Today(ctx).Year
}

// IsNextYear reports whether d is in the year after this one.
func (d Date) IsNextYear(ctx context.Context) bool {
	return d.Year == Today(ctx).Year+1
}

// IsLastYear reports whether d is in the year before this one.
func (d Date) IsLastYear(ctx context.Context) bool {
	return d.Year == Today(ctx).Year-1
}

// IsSameMonth reports whether d and other are in the same month of the same
// year.
func (d Date) IsSameMonth(other Date) bool {
	return d.Year == other.Year && d.Month == other.Month
}

// IsBirthday reports whether other is an anniversary of d. Someone born on
// 30 Esfand has their birthday on 29 Esfand in years without that day.
func (d Date) IsBirthday(other Date) bool {
	return d.WithYear(other.Year) == other
}

// IsWeekend reports whether d is a Thursday or a Friday, or one of the days
// that [Config.Weekend] sets.
func (d Date) IsWeekend() bool {
	for _, day := range settings().Weekend {
		if d.Weekday() == day {
			return true
		}
	}

	return false
}

// IsWeekday reports whether d isn't in the weekend. [Date.IsWorkingDay] leaves
// out the holidays too.
func (d Date) IsWeekday() bool {
	return !d.IsWeekend()
}

// Format formats d with a layout such as "l j F Y", in the default language.
// [DateTime.Format] lists the letters. A time of day in the layout is midnight.
func (d Date) Format(layout string) string {
	return d.FormatIn(settings().Locale, layout)
}

// FormatIn is [Date.Format] in another language.
func (d Date) FormatIn(locale Locale, layout string) string {
	return (&writer{date: d}).format(locale, layout, false)
}

// FormatWord formats d with its numbers in words, as
// [DateTime.FormatWord] does.
func (d Date) FormatWord(layout string) string {
	return (&writer{date: d}).format(settings().Locale, layout, true)
}

// FormatGregorian formats the same day of the Gregorian calendar with a layout
// of the standard library, such as [time.DateOnly].
func (d Date) FormatGregorian(layout string) string {
	return d.utc().Format(layout)
}

// ForHumans describes d relative to today in the default language, such as
// "امروز", "فردا", or "3 روز قبل".
func (d Date) ForHumans(ctx context.Context) string {
	return d.ForHumansIn(ctx, settings().Locale)
}

// ForHumansIn is [Date.ForHumans] in another language.
func (d Date) ForHumansIn(ctx context.Context, locale Locale) string {
	today, messages := Today(ctx), locale.messages()
	switch today.DiffInDays(d) {
	case 0:
		return messages.Today
	case 1:
		return messages.Tomorrow
	case -1:
		return messages.Yesterday
	}

	return messages.relative(today.span(d))
}

// span returns the largest whole unit from d to other.
func (d Date) span(other Date) (int, unit) {
	if years := d.DiffInYears(other); years != 0 {
		return years, unitYear
	}
	if months := d.DiffInMonths(other); months != 0 {
		return months, unitMonth
	}
	if weeks := d.DiffInWeeks(other); weeks != 0 {
		return weeks, unitWeek
	}

	return d.DiffInDays(other), unitDay
}

// String returns the date in the default format, such as "1405-10-05".
func (d Date) String() string {
	return d.Format(settings().DateFormat)
}

// MarshalText encodes the date as [Date.String] does, so JSON shows the Jalali
// date. A zero date is empty.
func (d Date) MarshalText() ([]byte, error) {
	if d.IsZero() {
		return nil, nil
	}
	if !d.IsValid() {
		return nil, fmt.Errorf("jalali: %04d-%02d-%02d isn't a Jalali date", d.Year, d.Month, d.Day)
	}

	return []byte(d.String()), nil
}

// UnmarshalText reads a Jalali date in the default format, or in any of the
// forms that [ParseDate] does.
func (d *Date) UnmarshalText(text []byte) error {
	if len(text) == 0 {
		*d = Date{}
		return nil
	}
	// ParseDate reads the usual format by itself, and faster.
	if s := settings(); s.DateFormat != usualDateFormat {
		if t, ok := readFormat(s.DateFormat, string(text), s.location); ok {
			*d = t.Date()
			return nil
		}
	}
	parsed, err := ParseDate(string(text))
	if err != nil {
		return err
	}
	*d = parsed

	return nil
}

// Value implements [driver.Valuer] with the Gregorian date, which is what a
// DATE column holds.
func (d Date) Value() (driver.Value, error) {
	if !d.IsValid() {
		return nil, fmt.Errorf("jalali: %04d-%02d-%02d isn't a Jalali date: use a *jalali.Date for a column that may be NULL", d.Year, d.Month, d.Day)
	}

	return d.Gregorian().String(), nil
}

// Scan implements [database/sql.Scanner] by converting the Gregorian date that
// a DATE column holds.
func (d *Date) Scan(src any) error {
	if src == nil {
		return fmt.Errorf("jalali: the column is NULL, which a jalali.Date can't hold: declare the field as a *jalali.Date")
	}
	var g date.Date
	if err := g.Scan(src); err != nil {
		return err
	}
	days := int(g.In(time.UTC).Unix() / 86400)
	if days < firstDay || days > lastDay {
		return fmt.Errorf("jalali: the column holds %s, which is outside the Jalali calendar", g)
	}
	*d = fromUnixDays(days)

	return nil
}
