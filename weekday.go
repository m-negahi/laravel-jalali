package jalali

import "time"

// Weekday is a day of the Iranian week, which starts on Saturday.
type Weekday int

// The days of the week.
const (
	Saturday Weekday = iota
	Sunday
	Monday
	Tuesday
	Wednesday
	Thursday
	Friday
)

// String returns the day's name in the default language, such as "شنبه".
func (w Weekday) String() string {
	return w.In(settings().Locale)
}

// In returns the day's name in a language, such as "Saturday" in [English].
func (w Weekday) In(locale Locale) string {
	return locale.messages().Weekdays[floorMod(int(w), 7)]
}

// Gregorian returns the day as a [time.Weekday], which starts on Sunday.
func (w Weekday) Gregorian() time.Weekday {
	return time.Weekday(floorMod(int(w)-1, 7))
}

func floorMod(a, b int) int {
	return a - b*floorDiv(a, b)
}
