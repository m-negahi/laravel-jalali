package jalali_test

import (
	"encoding/json"
	"testing"
	"time"

	"go.laravel.com/date"

	jalali "github.com/m-negahi/laravel-jalali"
)

func at(t *testing.T, text string) jalali.DateTime {
	t.Helper()

	parsed, err := jalali.Parse(text)
	if err != nil {
		t.Fatal(err)
	}

	return parsed
}

func equal[T comparable](t *testing.T, got, want T) {
	t.Helper()

	if got != want {
		t.Errorf("got %v, want %v", got, want)
	}
}

func TestConversions(t *testing.T) {
	equal(t, jalali.MustDate(1405, 10, 5).Gregorian(), date.Date{Year: 2026, Month: 12, Day: 26})
	equal(t, jalali.FromDate(date.Date{Year: 2025, Month: 3, Day: 20}), jalali.MustDate(1403, 12, 30))

	// 21:00 UTC is already the next day in Tehran.
	evening := time.Date(2026, 12, 25, 21, 0, 0, 0, time.UTC)
	equal(t, jalali.DateOf(evening), jalali.MustDate(1405, 10, 5))
	equal(t, jalali.FromLocal(evening).Date(), jalali.MustDate(1405, 10, 4))

	if _, _, _, err := jalali.ToGregorian(1404, 12, 30); err == nil {
		t.Error("30 Esfand 1404 converted")
	}
	if _, _, _, err := jalali.ToJalali(2026, time.February, 30); err == nil {
		t.Error("30 February converted")
	}
}

func TestMonthsAndYearsStopAtTheEndOfAShorterMonth(t *testing.T) {
	equal(t, jalali.MustDate(1405, 6, 31).AddMonths(1), jalali.MustDate(1405, 7, 30))
	equal(t, jalali.MustDate(1405, 6, 31).WithMonth(7), jalali.MustDate(1405, 7, 30))
	equal(t, jalali.MustDate(1403, 12, 30).AddYears(1), jalali.MustDate(1404, 12, 29))
	equal(t, jalali.MustDate(1405, 1, 31).AddMonths(-1), jalali.MustDate(1404, 12, 29))
	equal(t, jalali.MustDate(1405, 1, 15).AddMonths(-25), jalali.MustDate(1402, 12, 15))

	// The fraction of a second stays.
	moment := jalali.From(time.Date(2026, 1, 1, 10, 0, 0, 123456000, time.UTC))
	equal(t, moment.AddMonths(1).Format("u"), "123456")
}

func TestMidnightsThatTheClockSkipsOrRepeats(t *testing.T) {
	skipped := jalali.MustDate(1401, 1, 2)
	equal(t, skipped.StartOfDay().Format("Y-m-d H:i P"), "1401-01-02 01:00 +04:30")
	equal(t, skipped.AddDays(-1).EndOfDay().Format("Y-m-d H:i:s P"), "1401-01-01 23:59:59 +03:30")
	equal(t, at(t, "1401-01-01 00:00").AddDays(1).Date(), skipped)
	equal(t, at(t, "1401-01-01 12:00").DiffInDays(at(t, "1401-01-03 12:00")), 2)

	repeated := jalali.MustDate(1401, 6, 30)
	equal(t, repeated.At(23, 30, 0).Format("H:i P"), "23:30 +04:30")
	equal(t, repeated.EndOfDay().Format("Y-m-d H:i:s P"), "1401-06-30 23:59:59 +03:30")
}

func TestDifferencesCountWholeUnits(t *testing.T) {
	from := jalali.MustDate(1405, 7, 30)
	equal(t, from.DiffInMonths(jalali.MustDate(1405, 8, 1)), 0)
	equal(t, from.DiffInMonths(jalali.MustDate(1405, 8, 30)), 1)
	equal(t, from.DiffInMonths(jalali.MustDate(1405, 7, 1)), 0)
	equal(t, from.DiffInMonths(jalali.MustDate(1405, 6, 30)), -1)
	equal(t, from.DiffInYears(jalali.MustDate(1407, 7, 29)), 1)
	equal(t, from.DiffInDays(jalali.MustDate(1405, 7, 28)), -2)
	equal(t, at(t, "1405-10-05 14:00").DiffInDays(at(t, "1405-10-07 13:59")), 1)
	equal(t, at(t, "1405-10-05 14:00").DiffInMonths(at(t, "1405-11-05 13:59")), 0)
}

func TestFormat(t *testing.T) {
	moment := at(t, "1405-10-05 14:30:09")
	for layout, want := range map[string]string{
		"Y/m/d H:i":           "1405/10/05 14:30",
		"l j F Y":             "شنبه 5 دی 1405",
		`\Y Y`:                "Y 1405",
		"%d %B %Y":            "05 دی 1405",
		"%H:%M %z 100%":       "14:30 +0330 100%",
		"c":                   "1405-10-05T14:30:09+03:30",
		"r":                   "ش، 5 دی 1405 14:30:09 +03:30",
		"g:i a":               "2:30 ب ظ",
		"j F سال Y، ساعت H:i": "5 دی سال 1405، ساعت 14:30",
	} {
		equal(t, moment.Format(layout), want)
	}
	equal(t, moment.FormatIn(jalali.English, "l jS F Y g:i a"), "Saturday 5th Dey 1405 2:30 pm")
	equal(t, moment.FormatIn(jalali.English, "D, M j"), "Sat, Dey 5")
	equal(t, moment.FormatIn(jalali.Dari, "j F"), "5 جدی")
	equal(t, moment.FormatWord("l jS F Y"), "شنبه پنجم دی یک هزار و چهارصد و پنج")
	equal(t, jalali.MustDate(1405, 3, 3).FormatWord("jS F"), "سوم خرداد")
	equal(t, jalali.MustDate(1405, 3, 30).FormatWord("jS F"), "سی‌ام خرداد")
	equal(t, moment.WithDay(21).FormatWordIn(jalali.English, "jS F"), "twenty-first Dey")
	equal(t, moment.WithDay(23).FormatIn(jalali.English, "jS"), "23rd")
	equal(t, moment.WithDay(13).FormatIn(jalali.English, "jS"), "13th")
	equal(t, moment.FormatGregorian(time.DateTime), "2026-12-26 14:30:09")
}

func TestNumberToWords(t *testing.T) {
	equal(t, jalali.NumberToWords(0, jalali.Persian), "صفر")
	equal(t, jalali.NumberToWords(12_500_000, jalali.Persian), "دوازده میلیون و پانصد هزار")
	equal(t, jalali.NumberToWords(-1_000_021, jalali.English), "minus one million twenty-one")
	equal(t, jalali.NumberToWords(-1<<63, jalali.English)[:10], "minus nine")
}

func TestParse(t *testing.T) {
	for text, want := range map[string]string{
		"1405-10-05":                "1405-10-05 00:00:00",
		"1405/10/5 9:05":            "1405-10-05 09:05:00",
		"۱۴۰۵/۱۰/۰۵ ۱۴:۳۰:۰۹":       "1405-10-05 14:30:09",
		"١٤٠٥.١٠.٠٥":                "1405-10-05 00:00:00",
		"1405-10-05T14:30:00+03:30": "1405-10-05 14:30:00",
		"1405-10-05T11:00:00Z":      "1405-10-05 14:30:00",
		"5 دی 1405":                 "1405-10-05 00:00:00",
		"شنبه، ۵ دي ۱۴۰۵ - ۱۴:۳۰":   "1405-10-05 14:30:00",
		"یکشنبه 6 دی 1405":          "1405-10-06 00:00:00",
		"سه‌شنبه 8 دی 1405":         "1405-10-08 00:00:00",
		"1405 دی 5":                 "1405-10-05 00:00:00",
		"5 Dey 1405":                "1405-10-05 00:00:00",
		"5 جدی 1405":                "1405-10-05 00:00:00",
	} {
		equal(t, at(t, text).String(), want)
	}

	for _, text := range []string{
		"", "abc", "1405", "1405-10", "1405-13-01", "1404-12-30", "1405-07-31", "1405/10-05", "1405-10-05 25:00",
		"1405-10-05 14", "1405-10-05 14:3", "1405-10-05x", "1405-10-0514:30", "05-10-1405",
		// A Gregorian date, as a browser's date input sends.
		"2026-12-26",
	} {
		if got, err := jalali.Parse(text); err == nil {
			t.Errorf("Parse(%q) = %v", text, got)
		}
	}
}

func TestParseFormat(t *testing.T) {
	for _, test := range [][3]string{
		{"d/m/Y", "05/10/1405", "1405-10-05 00:00:00"},
		{"y/m/d", "05/10/05", "1405-10-05 00:00:00"},
		{"y/m/d", "70/05/12", "1370-05-12 00:00:00"},
		{"Y/m", "1405/10", "1405-10-01 00:00:00"},
		{"Ymd", "14051005", "1405-10-05 00:00:00"},
		{"l j F Y", "شنبه ۵ دی ۱۴۰۵", "1405-10-05 00:00:00"},
		{"j M Y", "5 مهر 1405", "1405-07-05 00:00:00"},
		{"g:i a Y/m/d", "12:05 ق ظ 1405/10/05", "1405-10-05 00:05:00"},
		{"Y/m/d h:i A", "1405/10/05 02:05 بعد از ظهر", "1405-10-05 14:05:00"},
		{"%Y-%m-%d", "1405-10-05", "1405-10-05 00:00:00"},
		{"c", "1405-10-05T14:30:00+03:30", ""},
		{"H:i", "14:30", ""},
		{"Y/m/d g:i", "1405/10/05 2:30", ""},
		{"Y/m/d g:i a", "1405/10/05 14:30 pm", ""},
		{"Y-m-d", "2026-12-26", ""},
	} {
		got := ""
		if parsed, err := jalali.ParseFormat(test[0], test[1]); err == nil {
			got = parsed.String()
		}
		if got != test[2] {
			t.Errorf("ParseFormat(%q, %q) = %q, want %q", test[0], test[1], got, test[2])
		}
	}
}

func TestDigits(t *testing.T) {
	equal(t, jalali.ToPersianDigits("1405/١٠"), "۱۴۰۵/۱۰")
	equal(t, jalali.ToArabicDigits("1405"), "١٤٠٥")
	equal(t, jalali.ToLatinDigits("۱۴۰۵/١٠/5"), "1405/10/5")
}

func TestJSON(t *testing.T) {
	type form struct {
		On *jalali.Date    `json:"on"`
		At jalali.DateTime `json:"at"`
	}
	var f form
	if err := json.Unmarshal([]byte(`{"on": "۱۳۷۰/۰۵/۱۲", "at": "1405/10/05 14:30"}`), &f); err != nil {
		t.Fatal(err)
	}
	equal(t, *f.On, jalali.MustDate(1370, 5, 12))
	out, err := json.Marshal(f)
	if err != nil {
		t.Fatal(err)
	}
	equal(t, string(out), `{"on":"1370-05-12","at":"1405-10-05 14:30:00"}`)
	if err := json.Unmarshal([]byte(`{"on": "1404-12-30"}`), &f); err == nil {
		t.Error("a day that doesn't exist decoded")
	}
}

func TestJSONWrapperConvertsTimesAtAnyDepth(t *testing.T) {
	type order struct {
		ID        int         `json:"id"`
		CreatedAt time.Time   `json:"created_at"`
		PaidAt    *time.Time  `json:"paid_at"`
		DueOn     date.Date   `json:"due_on"`
		Shipped   []time.Time `json:"shipped"`
	}
	created := time.Date(2026, 12, 25, 21, 0, 0, 0, time.UTC)
	value := map[string][]order{"orders": {{1, created, nil, date.Date{Year: 2026, Month: 3, Day: 21}, []time.Time{created}}}}

	out, err := json.Marshal(map[string]any{"data": jalali.JSON(value)})
	if err != nil {
		t.Fatal(err)
	}
	equal(t, string(out), `{"data":{"orders":[{"id":1,"created_at":"1405-10-05 00:30:00","paid_at":null,"due_on":"1405-01-01","shipped":["1405-10-05 00:30:00"]}]}}`)
}

func TestPeriods(t *testing.T) {
	mehr := jalali.MonthPeriod(1405, 7)
	equal(t, mehr.Start().Time().UTC().Format(time.DateTime), "2026-09-22 20:30:00")
	equal(t, mehr.Until().Time().UTC().Format(time.DateTime), "2026-10-22 20:30:00")
	equal(t, mehr.Days(), 30)
	equal(t, jalali.MonthPeriod(1405, 13).From, jalali.MustDate(1406, 1, 1))
	equal(t, jalali.QuarterPeriod(1403, 4).To, jalali.MustDate(1403, 12, 30))
	equal(t, jalali.WeekPeriod(jalali.MustDate(1405, 10, 7)).From, jalali.MustDate(1405, 10, 5))
	equal(t, len(jalali.YearPeriod(1405).Months()), 12)

	parts := jalali.Period{From: jalali.MustDate(1405, 6, 20), To: jalali.MustDate(1405, 7, 5)}.Months()
	equal(t, len(parts), 2)
	equal(t, parts[0].To, jalali.MustDate(1405, 6, 31))
	equal(t, parts[1], jalali.Period{From: jalali.MustDate(1405, 7, 1), To: jalali.MustDate(1405, 7, 5)})
}

func TestDiffForHumans(t *testing.T) {
	now := at(t, "1405-10-05 14:00")
	for text, want := range map[string]string{
		"1405-10-05 14:00:00": "الان",
		"1405-10-05 13:59:30": "30 ثانیه قبل",
		"1405-10-05 12:20":    "1 ساعت قبل",
		"1405-10-06 14:00":    "1 روز بعد",
		"1405-08-20 14:00":    "1 ماه قبل",
		"1380-10-05 14:00":    "25 سال قبل",
	} {
		equal(t, at(t, text).DiffForHumans(now), want)
	}
	equal(t, at(t, "1405-10-02 14:00").DiffForHumansIn(jalali.English, now), "3 days ago")
	equal(t, at(t, "1405-11-05 14:00").DiffForHumansIn(jalali.English, now), "in 1 month")
	equal(t, at(t, "1405-10-02 14:00").DiffForHumansIn(jalali.Arabic, now), "قبل 3 يوم")
}
