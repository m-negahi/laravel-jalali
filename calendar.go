package jalali

import (
	"fmt"
	"time"
)

// The days the package converts are from 1 Farvardin 1 to 10 Dey 9378, which is
// 31 December 9999, the last day that a database holds.
const (
	minYear  = 1
	maxYear  = 9378
	firstDay = -epochDays
	lastDay  = 2932896
)

// epochDays is the number of days from 1 Farvardin of the year 1 to
// 1 January 1970.
const epochDays = 492268

// IsLeapYear reports whether Esfand of year has 30 days.
//
// Leap years follow the 33-year cycle, which matches the official calendar of
// Iran for every year up to 1501 (2122 in the Gregorian calendar).
func IsLeapYear(year int) bool {
	return yearDays(year+1)-yearDays(year) == 366
}

// DaysInMonth returns the number of days in a month of a year, or 0 when month
// isn't between 1 and 12.
func DaysInMonth(year, month int) int {
	switch {
	case month < 1 || month > 12:
		return 0
	case month <= 6:
		return 31
	case month <= 11 || IsLeapYear(year):
		return 30
	}

	return 29
}

// DaysInYear returns 366 for a leap year and 365 for any other.
func DaysInYear(year int) int {
	return yearDays(year+1) - yearDays(year)
}

// IsValidDate reports whether a Jalali date is a real day, so 30 Esfand is
// valid only in a leap year. The last day is 9378-10-10, which is 31 December
// 9999.
func IsValidDate(year, month, day int) bool {
	if year < minYear || year > maxYear || day < 1 || day > DaysInMonth(year, month) {
		return false
	}

	return year < maxYear || unixDays(year, month, day) <= lastDay
}

// IsValidTime reports whether hour, minute, and second are a time of day.
func IsValidTime(hour, minute, second int) bool {
	return hour >= 0 && hour <= 23 && minute >= 0 && minute <= 59 && second >= 0 && second <= 59
}

// ToGregorian converts a Jalali date to a Gregorian one. It returns an error
// when the Jalali date isn't a real day.
func ToGregorian(year, month, day int) (gYear int, gMonth time.Month, gDay int, err error) {
	d, err := NewDate(year, month, day)
	if err != nil {
		return 0, 0, 0, err
	}
	g := d.Gregorian()

	return g.Year, g.Month, g.Day, nil
}

// ToJalali converts a Gregorian date to a Jalali one. It returns an error when
// the Gregorian date isn't a real day, or is before the calendar starts on
// 21 March 622.
func ToJalali(year int, month time.Month, day int) (jYear, jMonth, jDay int, err error) {
	t := time.Date(year, month, day, 0, 0, 0, 0, time.UTC)
	if y, m, d := t.Date(); y != year || m != month || d != day {
		return 0, 0, 0, fmt.Errorf("jalali: %04d-%02d-%02d isn't a Gregorian date", year, month, day)
	}
	days := int(t.Unix() / 86400)
	if days < firstDay || days > lastDay {
		return 0, 0, 0, fmt.Errorf("jalali: %04d-%02d-%02d is outside the Jalali calendar", year, month, day)
	}
	d := fromUnixDays(days)

	return d.Year, d.Month, d.Day, nil
}

// yearDays returns the days from the start of the calendar to 1 Farvardin of
// year.
func yearDays(year int) int {
	return 365*(year-1) + floorDiv(8*year+21, 33)
}

// unixDays returns the days from 1 January 1970 to a Jalali date.
func unixDays(year, month, day int) int {
	days := yearDays(year) + day - 1 - epochDays
	if month <= 7 {
		return days + 31*(month-1)
	}

	return days + 30*(month-1) + 6
}

// fromUnixDays returns the Jalali date that is days after 1 January 1970, or
// the first or last day of the calendar when it is outside.
func fromUnixDays(days int) Date {
	days = min(max(days, firstDay), lastDay) + epochDays
	year := 1 + floorDiv(33*days+3, 12053)
	for yearDays(year) > days {
		year--
	}
	for yearDays(year+1) <= days {
		year++
	}

	days -= yearDays(year)
	if days < 186 {
		return Date{year, days/31 + 1, days%31 + 1}
	}

	return Date{year, (days-186)/30 + 7, (days-186)%30 + 1}
}

func floorDiv(a, b int) int {
	q := a / b
	if a%b < 0 {
		q--
	}

	return q
}

// limited keeps a number of days, months, or years small enough to calculate
// with. Any larger one leaves the calendar too.
func limited(n int) int {
	const limit = 100_000_000

	return min(max(n, -limit), limit)
}
