package jalali_test

import (
	"encoding/json"
	"fmt"
	"os"
	"slices"
	"strings"
	"testing"
	"time"

	jalali "github.com/m-negahi/laravel-jalali"
)

// The leap years from 1300 to 1450.
var leapYears = []int{
	1300, 1304, 1309, 1313, 1317, 1321, 1325, 1329, 1333, 1337, 1342, 1346, 1350, 1354, 1358, 1362, 1366, 1370,
	1375, 1379, 1383, 1387, 1391, 1395, 1399, 1403, 1408, 1412, 1416, 1420, 1424, 1428, 1432, 1436, 1441, 1445, 1449,
}

func TestLeapYears(t *testing.T) {
	for year := 1300; year <= 1450; year++ {
		leap := slices.Contains(leapYears, year)
		days, last := 365, 29
		if leap {
			days, last = 366, 30
		}

		equal(t, jalali.IsLeapYear(year), leap)
		equal(t, jalali.DaysInYear(year), days)
		equal(t, jalali.DaysInMonth(year, 12), last)
		equal(t, jalali.IsValidDate(year, 12, 30), leap)
		equal(t, jalali.YearPeriod(year).Days(), days)
		equal(t, jalali.MonthPeriod(year, 12).Days(), last)
		equal(t, jalali.QuarterPeriod(year, 4).Days(), 60+last)

		end := jalali.MustDate(year, 1, 1).EndOfYear()
		equal(t, end, jalali.MustDate(year, 12, last))
		equal(t, end.DayOfYear(), days)
		equal(t, end.AddDays(1), jalali.MustDate(year+1, 1, 1))
		equal(t, jalali.MustDate(year+1, 1, 1).AddDays(-1), end)
		equal(t, end.Format("L t z"), map[bool]string{true: "1 30 366", false: "0 29 365"}[leap])

		// Every way in accepts 30 Esfand in a leap year only.
		text := fmt.Sprintf("%d-12-30", year)
		_, newErr := jalali.NewDate(year, 12, 30)
		_, _, _, convertErr := jalali.ToGregorian(year, 12, 30)
		_, parseErr := jalali.ParseDate(text)
		_, persianErr := jalali.Parse(jalali.ToPersianDigits(strings.ReplaceAll(text, "-", "/")))
		_, formatErr := jalali.ParseFormat("Y-m-d", text)
		var decoded jalali.Date
		jsonErr := json.Unmarshal([]byte(`"`+text+`"`), &decoded)
		for what, err := range map[string]error{
			"NewDate": newErr, "ToGregorian": convertErr, "ParseDate": parseErr,
			"Parse": persianErr, "ParseFormat": formatErr, "JSON": jsonErr,
		} {
			if (err == nil) != leap {
				t.Errorf("%s(%s): %v", what, text, err)
			}
		}
	}
}

func TestYearsMatchICU(t *testing.T) {
	data, err := os.ReadFile("testdata/nowruz.csv")
	if err != nil {
		t.Fatal(err)
	}
	for line := range strings.Lines(string(data)) {
		var year, days int
		var first string
		if _, err := fmt.Sscanf(strings.ReplaceAll(line, ",", " "), "%d %s %d", &year, &first, &days); err != nil {
			t.Fatal(err)
		}
		equal(t, jalali.MustDate(year, 1, 1).FormatGregorian(time.DateOnly), first)
		equal(t, jalali.DaysInYear(year), days)
	}
}

func TestTheLastDayOfALeapYear(t *testing.T) {
	for _, year := range leapYears {
		last := jalali.MustDate(year, 12, 30)

		equal(t, last.AddYears(1), jalali.MustDate(year+1, 12, 29))
		equal(t, last.AddYears(-1), jalali.MustDate(year-1, 12, 29))
		equal(t, last.AddMonths(12), jalali.MustDate(year+1, 12, 29))
		equal(t, last.AddMonths(1), jalali.MustDate(year+1, 1, 30))
		equal(t, last.AddMonths(-6), jalali.MustDate(year, 6, 30))
		equal(t, last.WithYear(year+1), jalali.MustDate(year+1, 12, 29))
		equal(t, last.DiffInYears(jalali.MustDate(year+1, 12, 28)), 0)
		equal(t, last.DiffInYears(jalali.MustDate(year+1, 12, 29)), 1)
		equal(t, last.DiffInDays(jalali.MustDate(year+1, 12, 29)), 365)
		equal(t, jalali.MustDate(year, 1, 1).DiffInDays(jalali.MustDate(year+1, 1, 1)), 366)
		equal(t, last.At(23, 59, 59).Add(time.Second), jalali.MustDate(year+1, 1, 1).StartOfDay())
		equal(t, last.At(12, 30, 0).AddYears(1).Format("Y-m-d H:i"), fmt.Sprintf("%d-12-29 12:30", year+1))
	}

	// The next leap year is 5 years later once in each cycle.
	equal(t, jalali.MustDate(1399, 12, 30).AddYears(4), jalali.MustDate(1403, 12, 30))
	equal(t, jalali.MustDate(1403, 12, 30).AddYears(4), jalali.MustDate(1407, 12, 29))
	equal(t, jalali.MustDate(1403, 12, 30).AddYears(5), jalali.MustDate(1408, 12, 30))
}

func TestEveryMonthOfEveryYear(t *testing.T) {
	for year := 1; year <= 9376; year++ {
		total := 0
		for month := 1; month <= 12; month++ {
			days := jalali.DaysInMonth(year, month)
			total += days
			first := jalali.MustDate(year, month, 1)
			last := first.EndOfMonth()
			if last != jalali.MustDate(year, month, days) || last.AddDays(1) != first.AddMonths(1) || last.StartOfMonth() != first {
				t.Fatalf("%v ends on %v", first, last)
			}
			if jalali.IsValidDate(year, month, days+1) || jalali.IsValidDate(year, month, 0) {
				t.Fatalf("%d-%d has more than %d days", year, month, days)
			}
			y, m, d, err := jalali.ToJalali(last.Gregorian().Year, last.Gregorian().Month, last.Gregorian().Day)
			if err != nil || jalali.MustDate(y, m, d) != last {
				t.Fatalf("%v converts to %d-%d-%d: %v", last, y, m, d, err)
			}
		}
		if total != jalali.DaysInYear(year) {
			t.Fatalf("the months of %d have %d days", year, total)
		}
	}
}

// Counting one day or month at a time gives what the arithmetic gives.
func TestArithmeticAcrossACycle(t *testing.T) {
	start := jalali.MustDate(1396, 1, 1)
	week := 1
	for d := start; d.Year < 1430; d = d.AddDays(1) {
		switch {
		case d.DayOfYear() == 1:
			week = 1
		case d.Weekday() == jalali.Saturday:
			week++
		}
		if d.WeekOfYear() != week {
			t.Fatalf("%v is in week %d, want %d", d, d.WeekOfYear(), week)
		}
		if s := d.StartOfWeek(); s.Weekday() != jalali.Saturday || s.DiffInDays(d) != int(d.Weekday()) || s.AddDays(6) != d.EndOfWeek() {
			t.Fatalf("the week of %v starts on %v", d, s)
		}
		if int(d.Gregorian().In(time.UTC).Weekday()+1)%7 != int(d.Weekday()) {
			t.Fatalf("%v is a %v", d, d.Weekday())
		}

		year, month := d.Year, d.Month
		for n := range 61 {
			want := jalali.MustDate(year, month, min(d.Day, jalali.DaysInMonth(year, month)))
			later := d.AddMonths(n)
			if later != want || d.DiffInMonths(later) != n || d.DiffInYears(later) != n/12 {
				t.Fatalf("%v and %d months is %v (%d months), want %v", d, n, later, d.DiffInMonths(later), want)
			}
			if n > 0 && d.DiffInMonths(later.AddDays(-1)) != n-1 {
				t.Fatalf("%v to %v is %d months", d, later.AddDays(-1), d.DiffInMonths(later.AddDays(-1)))
			}
			if month++; month > 12 {
				year, month = year+1, 1
			}
		}
	}
}

func TestEveryHourOfALeapYearAndTheNext(t *testing.T) {
	moment := jalali.MustDate(1403, 1, 1).StartOfDay()
	for hour := range (366 + 365) * 24 {
		want := jalali.MustDate(1403, 1, 1).AddDays(hour / 24)
		if moment.Date() != want || moment.Hour() != hour%24 {
			t.Fatalf("hour %d is %v", hour, moment)
		}
		read, err := jalali.Parse(moment.String())
		if err != nil || !read.Equal(moment) {
			t.Fatalf("%v reads as %v: %v", moment, read, err)
		}
		moment = moment.AddHours(1)
	}
	equal(t, moment.String(), "1405-01-01 00:00:00")
}
