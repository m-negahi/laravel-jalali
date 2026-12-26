package jalali_test

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	jalali "github.com/m-negahi/laravel-jalali"
)

func TestOfficialHolidays(t *testing.T) {
	// The numbers that the official calendars of these years have.
	for year, days := range map[int]int{1403: 27, 1404: 26, 1405: 26, 1406: 27} {
		equal(t, len(jalali.YearPeriod(year).Holidays()), days)
		equal(t, jalali.HolidaysKnown(year), true)
	}
	equal(t, jalali.HolidaysKnown(1407), false)
	equal(t, len(jalali.YearPeriod(1407).Holidays()), 10)
	equal(t, len(jalali.YearPeriod(1408).Holidays()), 11)

	equal(t, jalali.D(1405, 1, 1).Holiday(), "آغاز نوروز، عید فطر")
	equal(t, jalali.D(1405, 10, 5).IsHoliday(), false)
	equal(t, jalali.D(1405, 10, 16).At(9, 0, 0).IsHoliday(), true)

	// 16 Dey 1405 is a Wednesday, before the weekend.
	tuesday := jalali.D(1405, 10, 15)
	equal(t, tuesday.At(9, 0, 0).IsWorkingDay(), true)
	equal(t, tuesday.AddWorkingDays(1), jalali.D(1405, 10, 19))
	equal(t, jalali.D(1405, 10, 19).AddWorkingDays(-1), tuesday)
	equal(t, tuesday.AddWorkingDays(0), tuesday)
	equal(t, jalali.D(1405, 12, 28).AddWorkingDays(1), jalali.D(1406, 1, 7))

	dey := jalali.MonthPeriod(1405, 10)
	equal(t, dey.WorkingDays(), 20)
	equal(t, dey.Holidays()[0].Date, jalali.D(1405, 10, 2))
}

func TestHolidaysCanChange(t *testing.T) {
	t.Cleanup(func() { _ = jalali.Configure(jalali.Config{}) })

	added, removed := jalali.D(1406, 2, 5), jalali.D(1406, 1, 14)
	err := jalali.SetHolidays(map[jalali.Date]string{added: "سالگرد شرکت", removed: "", jalali.D(1407, 1, 5): "عید"})
	if err != nil {
		t.Fatal(err)
	}
	equal(t, added.Holiday(), "سالگرد شرکت")
	equal(t, removed.IsHoliday(), false)
	equal(t, jalali.D(1406, 1, 1).IsHoliday(), true)
	equal(t, jalali.HolidaysKnown(1407), true)
	if jalali.SetHolidays(map[jalali.Date]string{{Year: 1404, Month: 12, Day: 30}: "x"}) == nil {
		t.Error("30 Esfand 1404 is a holiday")
	}

	if err := jalali.SetHolidays(nil); err != nil {
		t.Fatal(err)
	}
	equal(t, added.IsHoliday(), false)
	equal(t, removed.IsHoliday(), true)

	file := filepath.Join(t.TempDir(), "holidays.json")
	write := func(text string) {
		if err := os.WriteFile(file, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	write(`{"1406-02-05": "سالگرد شرکت", "1406-01-14": null}`)
	laraveltest.New(t, laravel.Options{Packages: []laravel.Package{jalali.New()}},
		laraveltest.Env(map[string]string{"JALALI_HOLIDAYS": file}))
	equal(t, added.Holiday(), "سالگرد شرکت")
	equal(t, removed.IsHoliday(), false)

	// A day in the settings wins over the file.
	if err := jalali.Configure(jalali.Config{HolidaysFile: file, Holidays: map[jalali.Date]string{added: ""}}); err != nil {
		t.Fatal(err)
	}
	equal(t, added.IsHoliday(), false)

	write(`{"1404-12-30": "x"}`)
	for path, says := range map[string]string{file: "JSON object", file + ".missing": "JALALI_HOLIDAYS"} {
		if err := jalali.Configure(jalali.Config{HolidaysFile: path}); err == nil || !strings.Contains(err.Error(), says) {
			t.Errorf("%s: %v", path, err)
		}
	}

	everyDay := []jalali.Weekday{0, 1, 2, 3, 4, 5, 6}
	if err := jalali.Configure(jalali.Config{Locale: jalali.English, Weekend: everyDay}); err != nil {
		t.Fatal(err)
	}
	equal(t, jalali.D(1405, 1, 1).Holiday(), "Nowruz, Eid al-Fitr")
	// No day is a working day, and the search for one ends.
	equal(t, jalali.D(1405, 1, 1).AddWorkingDays(1).After(jalali.D(1405, 1, 1)), true)
}
