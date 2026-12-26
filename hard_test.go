package jalali_test

import (
	"encoding/json"
	"fmt"
	"math"
	"math/rand/v2"
	"slices"
	"sync"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/validation"

	jalali "github.com/m-negahi/laravel-jalali"
	"github.com/m-negahi/laravel-jalali/jrule"
)

var everyLocale = []jalali.Locale{
	jalali.Persian, jalali.English, jalali.Dari, jalali.Arabic, jalali.Azerbaijani, jalali.Hazaragi, jalali.Kurdish, jalali.Pashto,
}

func zone(t *testing.T, name string) *time.Location {
	t.Helper()

	loc, err := time.LoadLocation(name)
	if err != nil {
		t.Fatal(err)
	}

	return loc
}

func configure(t *testing.T, cfg jalali.Config) {
	t.Helper()
	t.Cleanup(func() { _ = jalali.Configure(jalali.Config{}) })

	if err := jalali.Configure(cfg); err != nil {
		t.Fatal(err)
	}
}

func TestDaysMeetWhereTheClockMoves(t *testing.T) {
	for _, name := range []string{"Asia/Tehran", "Asia/Kabul", "America/New_York", "America/St_Johns", "America/Sao_Paulo", "Asia/Beirut", "Australia/Lord_Howe"} {
		loc := zone(t, name)
		for d := jalali.D(1300, 1, 1); d.Year < 1420; d = d.AddDays(1) {
			start := d.AtIn(0, 0, 0, loc)
			end := d.AtIn(12, 0, 0, loc).EndOfDay()
			if start.Date() != d || start.Add(-1).Date() == d || end.Date() != d || !end.Add(1).Equal(d.AddDays(1).AtIn(0, 0, 0, loc)) {
				t.Fatalf("%s: %v is from %v to %v", name, d, start.Time(), end.Time())
			}
		}
	}
}

func TestDifferencesAgreeWithAdding(t *testing.T) {
	random := rand.New(rand.NewPCG(1, 2))
	zones := []*time.Location{zone(t, "Asia/Tehran"), zone(t, "America/New_York")}
	for i := range 40_000 {
		loc := zones[i%len(zones)]
		span := []int64{100_000, 10_000_000, 4_000_000_000}[random.IntN(3)]
		from := jalali.FromLocal(time.Unix(random.Int64N(4_000_000_000)-1_600_000_000, random.Int64N(1e9)).In(loc))
		to := from.Add(time.Duration(random.Int64N(2*span)-span)*time.Second + time.Duration(random.IntN(3)-1))

		for _, unit := range []struct {
			name string
			n    int
			add  func(int) jalali.DateTime
		}{
			{"days", from.DiffInDays(to), from.AddDays},
			{"months", from.DiffInMonths(to), from.AddMonths},
			{"years", from.DiffInYears(to), from.AddYears},
			{"seconds", from.DiffInSeconds(to), from.AddSeconds},
		} {
			ok := true
			switch {
			case to.After(from):
				ok = unit.n >= 0 && (unit.n == 0 || !unit.add(unit.n).After(to)) && unit.add(unit.n+1).After(to)
			case to.Before(from):
				ok = unit.n <= 0 && (unit.n == 0 || !unit.add(unit.n).Before(to)) && unit.add(unit.n-1).Before(to)
			}
			if !ok {
				t.Fatalf("from %v to %v are %d %s", from.Time(), to.Time(), unit.n, unit.name)
			}
		}

		a, b := from.Date(), to.Date()
		if a.AddDays(a.DiffInDays(b)) != b || a.Before(b) != (a.DiffInDays(b) > 0) || a.AddDays(37).AddDays(-37) != a {
			t.Fatalf("%v and %v are %d days apart", a, b, a.DiffInDays(b))
		}
	}
}

func TestTextWithoutLossReadsBack(t *testing.T) {
	for _, locale := range everyLocale {
		for _, layout := range []string{"j F Y", "l j F Y", "D، j F Y", "Y F j", "jF Y", "Ymd", "%A %d %B %Y", "A Y/m/d g:i", "Y/m/d h:i:s a"} {
			for d := jalali.D(1403, 1, 1); d.Year == 1403; d = d.AddDays(5) {
				text := d.At(13, 5, 0).FormatIn(locale, layout)
				got, err := jalali.ParseFormat(layout, text)
				if err != nil || got.Date() != d || got.Hour() != 0 && got.Hour() != 13 {
					t.Errorf("%s: %q in %q reads as %v, %v", locale, text, layout, got, err)
					break
				}
			}
		}
	}
}

func TestHolidaysAndLocalesChangeBesideReads(t *testing.T) {
	t.Cleanup(func() { _ = jalali.Configure(jalali.Config{}) })

	done := make(chan struct{})
	var readers sync.WaitGroup
	for range 2 {
		readers.Go(func() {
			for d := jalali.D(1405, 1, 1); ; d = d.AddDays(1) {
				select {
				case <-done:
					return
				default:
				}
				_, _ = d.AddWorkingDays(3), jalali.HolidaysKnown(1407)
				if got, err := jalali.ParseDate(d.FormatIn("test", "l j F Y")); err != nil || got != d && d.Year < 1700 {
					t.Errorf("%v reads as %v, %v", d, got, err)
					return
				}
				if d.Year > 1500 {
					d = jalali.D(1405, 1, 1)
				}
			}
		})
	}
	for i := range 500 {
		changes := map[jalali.Date]string{jalali.D(1405, 1, 5): fmt.Sprint(i)}
		if err := jalali.SetHolidays(changes); err != nil {
			t.Error(err)
		}
		changes[jalali.D(1405, 1, 6)] = "the caller's map"
		jalali.RegisterLocale("test", jalali.English.Messages())
	}
	close(done)
	readers.Wait()
	equal(t, jalali.D(1405, 1, 6).IsHoliday(), false)
}

func TestTextThatIsNotADate(t *testing.T) {
	long := string(slices.Repeat([]byte("۹"), 100_000))
	for _, text := range []string{
		"\x00", "1405-10-05\x00", "\xff1405-10-05", "1405-10-05\xff", "1405-10--5", "+1405-10-05", "1405-1e-05", "05-10-05",
		"0000-01-01", "1405-00-01", "1405-01-00", "99999-01-01", "1405-10-05 24:00", "1405-10-05 23:59:60", "1405-10-05 14:30+15:00", long,
	} {
		if got, err := jalali.Parse(text); err == nil {
			t.Errorf("Parse(%.40q) = %v", text, got)
		}
	}
	for _, text := range []string{"\u200f1405/10/05", "  ۱۴٠5 / ", "1405/10/05\u200e"} {
		_, err := jalali.ParseDate(text)
		equal(t, err == nil, text != "  ۱۴٠5 / ")
	}
}

func TestAddingTooManyDaysEnds(t *testing.T) {
	done := make(chan jalali.Date, 1)
	go func() { done <- jalali.D(1405, 10, 5).AddDays(math.MaxInt) }()
	select {
	case <-done:
	case <-time.After(500 * time.Millisecond):
		t.Error("AddDays(math.MaxInt) doesn't return")
	}
}

func TestAddingALongTimeDoesNotGoBack(t *testing.T) {
	moment := at(t, "1405-10-05 12:00")
	for name, later := range map[string]jalali.DateTime{
		"AddHours(2_600_000)":       moment.AddHours(2_600_000),
		"AddMinutes(160_000_000)":   moment.AddMinutes(160_000_000),
		"AddSeconds(9_300_000_000)": moment.AddSeconds(9_300_000_000),
		"AddYears(1<<62)":           moment.AddYears(1 << 62),
	} {
		if !later.After(moment) {
			t.Errorf("%s = %v", name, later)
		}
	}
}

func TestClosestOfDistantMoments(t *testing.T) {
	moment, far, near := at(t, "1405-01-01"), at(t, "1000-01-01"), at(t, "1100-01-01")
	equal(t, moment.Closest(far, near).String(), near.String())
	equal(t, moment.Farthest(near, far).String(), far.String())
}

func TestEnglishOrdinalsReadBack(t *testing.T) {
	for day := 1; day <= 31; day++ {
		text := jalali.D(1405, 1, day).FormatIn(jalali.English, "jS F Y")
		if got, err := jalali.ParseFormat("jS F Y", text); err != nil || got.Day() != day {
			t.Errorf("%q reads as %v, %v", text, got, err)
		}
	}
}

func TestShortMonthNamesNeverReadAsAnotherMonth(t *testing.T) {
	for _, locale := range everyLocale {
		for month := 1; month <= 12; month++ {
			text := jalali.D(1405, month, 1).FormatIn(locale, "j M Y")
			if got, err := jalali.ParseFormat("j M Y", text); err == nil && got.Month() != month {
				t.Errorf("%s: %q is in month %d, and reads as %v", locale, text, month, got.Date())
			}
		}
	}
}

func TestWeekdaysWrittenAsOneWordOrTwo(t *testing.T) {
	for _, text := range []string{"پنجشنبه 10 دی 1405", "پنج‌شنبه 10 دی 1405", "یک‌شنبه 6 دی 1405", "چهار شنبه 9 دی 1405", "سه‌شنبه 8 دی 1405"} {
		if _, err := jalali.ParseDate(text); err != nil {
			t.Error(err)
		}
	}
}

func TestTheLastGregorianDayCanBeSavedAgain(t *testing.T) {
	var d jalali.Date
	if err := d.Scan("9999-12-31"); err != nil {
		t.Fatal(err)
	}
	if stored, err := d.Value(); err != nil || stored != "9999-12-31" {
		t.Errorf("Value() = %v, %v", stored, err)
	}
	if _, err := json.Marshal(d); err != nil {
		t.Error(err)
	}
}

func TestJSONOfAnEarlyYearReadsBack(t *testing.T) {
	want, got := jalali.D(999, 1, 1), jalali.Date{}
	text, err := json.Marshal(want)
	if err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(text, &got); err != nil || got != want {
		t.Errorf("%s reads as %v, %v", text, got, err)
	}
}

func TestJSONReadsTheDefaultFormatFirst(t *testing.T) {
	configure(t, jalali.Config{DateFormat: "Y-d-m"})
	want, got := jalali.D(1405, 10, 2), jalali.Date{}
	text, err := json.Marshal(want)
	if err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(text, &got); err != nil || got != want {
		t.Errorf("%s reads as %#v, %v", text, got, err)
	}
}

func TestSpacesAroundALayout(t *testing.T) {
	for _, layout := range []string{"Y-m-d ", " Y-m-d"} {
		if _, err := jalali.ParseFormat(layout, jalali.D(1405, 10, 5).Format(layout)); err != nil {
			t.Error(err)
		}
	}
}

func TestAnotherHourKeepsTheFraction(t *testing.T) {
	moment := at(t, "1405-10-05 14:30:09.123456")
	equal(t, moment.WithHour(5).Format("H:i:s.u"), "05:30:09.123456")
	equal(t, moment.WithMinute(5).Format("H:i:s.u"), "14:05:09.123456")
}

func TestADayThatAZoneSkips(t *testing.T) {
	// Samoa went from 29 to 31 December 2011.
	apia := zone(t, "Pacific/Apia")
	noon := jalali.FromLocal(time.Date(2011, 12, 31, 12, 0, 0, 0, apia))
	equal(t, noon.StartOfDay().Date(), noon.Date())
	equal(t, noon.WithTime(9, 0, 0).Date(), noon.Date())

	// A date has no time zone, so its text doesn't depend on one.
	configure(t, jalali.Config{Timezone: "Pacific/Apia"})
	equal(t, jalali.D(1390, 10, 9).String(), "1390-10-09")
	equal(t, jalali.D(1390, 10, 10).String(), "1390-10-10")
}

func TestRulesCompareDaysInTheDefaultTimeZone(t *testing.T) {
	ctx := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{jalali.New()}}).Context()
	// 00:30 on 5 Dey in Tehran.
	utc := time.Date(2026, 12, 25, 21, 0, 0, 0, time.UTC)
	field := validation.Field{Value: jalali.D(1405, 10, 5)}
	for _, other := range []any{utc, jalali.From(utc), jalali.FromLocal(utc)} {
		if err := jrule.Equal(other).Validate(ctx, field); err != nil {
			t.Errorf("5 Dey isn't the day of %T %v", other, other)
		}
	}
}

func TestPeopleWriteDatesInManyWays(t *testing.T) {
	for text, want := range map[string]jalali.Date{
		"10 ابان 1405": jalali.D(1405, 8, 10), "10 آبان ماه 1405": jalali.D(1405, 8, 10),
		"۱۰ آبان‌ماه ۱۴۰۵": jalali.D(1405, 8, 10), "1405 آبان 10": jalali.D(1405, 8, 10),
		"يك شنبه 10 آبان 1405": jalali.D(1405, 8, 10), "پنج شنبه، 10 دی 1405": jalali.D(1405, 10, 10),
		"\u202b1405/10/05\u202c": jalali.D(1405, 10, 5), "\u2067۱۴۰۵/۱۰/۰۵\u2069": jalali.D(1405, 10, 5),
	} {
		if got, err := jalali.ParseDate(text); err != nil || got != want {
			t.Errorf("%q reads as %v, %v", text, got, err)
		}
	}
	for _, text := range []string{"+9:05", "9:055", "9:+5", "14:30:09:", "14:"} {
		if _, err := at(t, "1405-10-05").WithTimeString(text); err == nil {
			t.Errorf("%q is a time of day", text)
		}
	}
}

func TestAnOffsetEndsWithADigit(t *testing.T) {
	for _, text := range []string{"1405-10-05 14:30:00+03:30:", "1405-10-05 14:30:00+0330:", "1405-10-05 14:30:00+03:"} {
		if got, err := jalali.Parse(text); err == nil {
			t.Errorf("%q reads as %v", text, got)
		}
	}
	got, err := jalali.ParseFormat("Y-m-d P: H:i", "1405-10-05 +03:30: 14:30")
	if err != nil || !got.Equal(at(t, "1405-10-05 14:30:00+03:30")) {
		t.Errorf("a colon after the offset gives %v, %v", got, err)
	}
}

func TestADateWithoutATimeIsAtMidnight(t *testing.T) {
	// The clock skipped midnight, so the day started at what was 24:00 of the day
	// before.
	d := jalali.D(1401, 1, 2)
	equal(t, d.Format("H:i P"), "00:00 +03:30")
	equal(t, at(t, d.Format("c")).Equal(d.StartOfDay()), true)
}

func TestTheCalendarEndsWithTheGregorianYear9999(t *testing.T) {
	last := jalali.D(9378, 10, 10)
	equal(t, last.Gregorian().String(), "9999-12-31")
	equal(t, last.AddDays(1), last)
	equal(t, last.AddYears(math.MaxInt), last)
	equal(t, last.StartOfMonth().EndOfMonth(), last)
	equal(t, last.StartOfYear().EndOfYear(), last)
	equal(t, last.AddWorkingDays(math.MaxInt), last)
	equal(t, jalali.IsValidDate(9378, 10, 11), false)
	equal(t, len(jalali.YearPeriod(9377).Months()), 12)
	equal(t, len(jalali.DayPeriod(last).Months()), 1)

	first := jalali.D(1, 1, 1)
	equal(t, first.AddDays(math.MinInt), first)
	equal(t, first.EndOfWeek(), jalali.D(1, 1, 2))
	if err := new(jalali.Date).Scan("0622-03-20"); err == nil {
		t.Error("a column before the calendar is a date")
	}
}

func TestMomentsAroundAClockChange(t *testing.T) {
	// The second 23:30 of the night that the clock moved back.
	second := at(t, "1401-06-30 23:30:00+03:30")
	equal(t, second.AddDays(0), second)
	equal(t, second.WithDay(30), second)

	// The clock moved from 02:00 to 02:30, and in Tehran by 4 minutes and 16 seconds.
	for name, unix := range map[string]string{"Australia/Lord_Howe": "2026-10-03T15:45:00Z", "Asia/Tehran": "1935-06-12T20:38:16Z"} {
		moment, err := time.Parse(time.RFC3339, unix)
		if err != nil {
			t.Fatal(err)
		}
		local := jalali.FromLocal(moment.In(zone(t, name)))
		start, end := local.StartOfHour(), local.EndOfHour()
		if start.Hour() != local.Hour() || start.Date() != local.Date() || end.Hour() != local.Hour() || end.Minute() != 59 {
			t.Errorf("%s: the hour of %v is from %v to %v", name, local.Time(), start.Time(), end.Time())
		}
	}
}
