package jalali

import (
	_ "embed"
	"encoding/json"
	"fmt"
	"maps"
	"os"
	"strings"
	"sync/atomic"
)

// Holiday is an official holiday of Iran, or a day off that the application
// added.
type Holiday struct {
	Date Date
	// Name says what the day is for. A day with two occasions has both.
	Name string
}

//go:embed holidays.json
var holidaysJSON []byte

type occasion struct {
	Day     string
	Days    []Date
	Persian string `json:"fa"`
	English string `json:"en"`
}

func (o occasion) name(locale Locale) string {
	if locale == English {
		return o.English
	}

	return o.Persian
}

// official holds the holidays that the package includes: those on a fixed day
// of the Jalali year, by "month-day", and those of the lunar calendar, by date.
var official = func() (list struct {
	everyYear map[string]occasion
	byDate    map[Date][]occasion
	years     map[int]bool
}) {
	var file struct {
		EveryYear []occasion `json:"every_year"`
		ByYear    []occasion `json:"by_year"`
	}
	if err := json.Unmarshal(holidaysJSON, &file); err != nil {
		panic(err)
	}

	list.everyYear = map[string]occasion{}
	for _, o := range file.EveryYear {
		list.everyYear[o.Day] = o
	}
	list.byDate, list.years = map[Date][]occasion{}, map[int]bool{}
	for _, o := range file.ByYear {
		for _, d := range o.Days {
			list.byDate[d] = append(list.byDate[d], o)
			list.years[d.Year] = true
		}
	}

	return list
}()

// holidayChanges is what the application changed in the official list.
var holidayChanges atomic.Pointer[map[Date]string]

// SetHolidays changes the official holidays, for the whole process and at once,
// so an application can keep them in its database and call this when they
// change:
//
//	err := jalali.SetHolidays(map[jalali.Date]string{
//		jalali.D(1406, 2, 5):  "Company anniversary", // a day off to add
//		jalali.D(1406, 1, 14): "",                    // a holiday to remove
//	})
//
// Days that aren't in changes stay as the package has them. Each call replaces
// the changes of the one before and those of [Config], so SetHolidays(nil)
// brings the official list back.
func SetHolidays(changes map[Date]string) error {
	for d := range changes {
		if !d.IsValid() {
			return fmt.Errorf("jalali: the holiday %04d-%02d-%02d isn't a Jalali date", d.Year, d.Month, d.Day)
		}
	}
	changes = maps.Clone(changes)
	holidayChanges.Store(&changes)

	return nil
}

// readHolidays reads the changes in a JSON file, such as
// {"1406-02-05": "Company anniversary", "1406-01-14": null}.
func readHolidays(path string) (map[Date]string, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, fmt.Errorf("jalali: JALALI_HOLIDAYS names a file that can't be read: %w", err)
	}
	var changes map[Date]string
	if err := json.Unmarshal(data, &changes); err != nil {
		return nil, fmt.Errorf("jalali: %s must be a JSON object such as {\"1406-02-05\": \"Company anniversary\"}: %w", path, err)
	}

	return changes, nil
}

// HolidaysKnown reports whether the package, or a change of the application,
// has the year's lunar holidays, such as Eid al-Fitr. Their days are official
// only once the year's calendar is published. In other years, only the holidays
// on a fixed Jalali day, such as Nowruz, are known.
func HolidaysKnown(year int) bool {
	if official.years[year] {
		return true
	}
	for d, name := range *holidayChanges.Load() {
		if d.Year == year && name != "" {
			return true
		}
	}

	return false
}

// Holiday returns the name of the holiday on d, or "" on any other day. The
// name is in English when that is the default language, and in Persian
// otherwise.
func (d Date) Holiday() string {
	if name, changed := (*holidayChanges.Load())[d]; changed {
		return name
	}

	var names []string
	locale, separator := settings().Locale, "، "
	if locale == English {
		separator = ", "
	}
	if o, ok := official.everyYear[fmt.Sprintf("%02d-%02d", d.Month, d.Day)]; ok {
		names = append(names, o.name(locale))
	}
	for _, o := range official.byDate[d] {
		names = append(names, o.name(locale))
	}

	return strings.Join(names, separator)
}

// IsHoliday reports whether d is an official holiday of Iran, or a day off that
// the application added. A weekend isn't a holiday by itself.
func (d Date) IsHoliday() bool {
	return d.Holiday() != ""
}

// IsWorkingDay reports whether d is neither in the weekend nor a holiday.
func (d Date) IsWorkingDay() bool {
	return !d.IsWeekend() && !d.IsHoliday()
}

// AddWorkingDays returns the date n working days later, or earlier when n is
// negative, such as the day that a payment clears. AddWorkingDays(1) is the
// next working day, and AddWorkingDays(0) is d itself.
func (d Date) AddWorkingDays(n int) Date {
	step := 1
	if n < 0 {
		step, n = -1, -n
	}
	for idle := 0; n > 0 && idle < daysWithoutWork; idle++ {
		d = d.AddDays(step)
		if d.IsWorkingDay() {
			n--
			idle = 0
		}
	}

	return d
}

// daysWithoutWork is how long AddWorkingDays looks for a working day, which
// there is none of when the whole week is the weekend.
const daysWithoutWork = 366

// Holidays returns the holidays in the period, in order.
func (p Period) Holidays() []Holiday {
	var holidays []Holiday
	for d := p.From; !d.After(p.To); d = d.AddDays(1) {
		if name := d.Holiday(); name != "" {
			holidays = append(holidays, Holiday{d, name})
		}
	}

	return holidays
}

// WorkingDays returns the number of days in the period that are neither in the
// weekend nor holidays.
func (p Period) WorkingDays() int {
	days := 0
	for d := p.From; !d.After(p.To); d = d.AddDays(1) {
		if d.IsWorkingDay() {
			days++
		}
	}

	return days
}
