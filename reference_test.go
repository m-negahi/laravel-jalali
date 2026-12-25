package jalali_test

import (
	"encoding/json"
	"fmt"
	"os"
	"strings"
	"testing"
	"time"

	jalali "github.com/m-negahi/laravel-jalali"
)

// reference is what a PHP implementation answers, as tools/reference/record.php
// wrote it.
type reference struct {
	Layout  string
	Years   [][3]any
	Samples []struct {
		Timestamp int64
		Format    string
		Word      string
		AddMonths [2]any   `json:"add_months"`
		AddDays   [2]any   `json:"add_days"`
		StartOf   []string `json:"start_of"`
		EndOf     []string `json:"end_of"`
		Other     int64
		Diff      [5]int
		Weekend   bool
	}
	Parse [][3]*string
}

func recorded(t *testing.T) reference {
	t.Helper()

	data, err := os.ReadFile("testdata/reference.json")
	if err != nil {
		t.Fatal(err)
	}
	var v reference
	if err := json.Unmarshal(data, &v); err != nil {
		t.Fatal(err)
	}

	return v
}

func TestYearsMatchTheReference(t *testing.T) {
	for _, row := range recorded(t).Years {
		year := int(row[0].(float64))
		g := jalali.MustDate(year, 1, 1).Gregorian()
		if got := fmt.Sprintf("%d-%d-%d", g.Year, g.Month, g.Day); got != row[1] {
			t.Errorf("1 Farvardin %d is %s, want %s", year, got, row[1])
		}
		if got := jalali.IsLeapYear(year); got != row[2] {
			t.Errorf("IsLeapYear(%d) = %v, want %v", year, got, row[2])
		}
	}
}

func TestSamplesMatchTheReference(t *testing.T) {
	recorded := recorded(t)
	show := func(t jalali.DateTime) string { return t.Format("Y-m-d H:i:s") }

	for _, sample := range recorded.Samples {
		at := jalali.FromUnix(sample.Timestamp)
		check := func(what, got, want string) {
			t.Helper()
			if got != want {
				t.Errorf("%d: %s = %s, want %s", sample.Timestamp, what, got, want)
			}
		}

		check("Format", at.Format(recorded.Layout), sample.Format)
		check("FormatWord", at.FormatWord("l j F Y"), sample.Word)
		check("AddMonths", show(at.AddMonths(int(sample.AddMonths[0].(float64)))), sample.AddMonths[1].(string))
		check("AddDays", show(at.AddDays(int(sample.AddDays[0].(float64)))), sample.AddDays[1].(string))
		for i, got := range []jalali.DateTime{
			at.StartOfMinute(), at.StartOfHour(), at.StartOfDay(), at.StartOfWeek(),
			at.StartOfMonth(), at.StartOfQuarter(), at.StartOfYear(),
		} {
			check("StartOf", show(got), sample.StartOf[i])
		}
		for i, got := range []jalali.DateTime{
			at.EndOfMinute(), at.EndOfHour(), at.EndOfDay(), at.EndOfWeek(),
			at.EndOfMonth(), at.EndOfQuarter(), at.EndOfYear(),
		} {
			check("EndOf", show(got), sample.EndOf[i])
		}

		other := jalali.FromUnix(sample.Other)
		diff := [5]int{
			at.DiffInDays(other), at.DiffInWeeks(other), at.DiffInHours(other),
			at.DiffInMinutes(other), at.DiffInSeconds(other),
		}
		for i := range diff {
			diff[i] = max(diff[i], -diff[i])
		}
		check("Diff", fmt.Sprint(diff), fmt.Sprint(sample.Diff))
		check("IsWeekend", fmt.Sprint(at.IsWeekend()), fmt.Sprint(sample.Weekend))
	}
}

func TestParseFormatMatchesTheReference(t *testing.T) {
	// The reference reads a missing day as 0 and fails, and it can't read a month's
	// name with F.
	better := map[string]string{"5 دی 1405": "1405-10-05 00:00:00"}

	for _, row := range recorded(t).Parse {
		want := ""
		if row[2] != nil {
			want = *row[2]
		}
		if override, ok := better[*row[1]]; ok {
			want = override
		}
		got := ""
		if parsed, err := jalali.ParseFormat(*row[0], *row[1]); err == nil {
			got = parsed.Format("Y-m-d H:i:s")
		}
		if got != want {
			t.Errorf("ParseFormat(%q, %q) = %q, want %q", *row[0], *row[1], got, want)
		}
	}
}

func TestEveryDayConvertsBothWays(t *testing.T) {
	d := jalali.MustDate(1, 1, 1)
	start := d.Gregorian().In(time.UTC)
	for day := range 9377 * 365 {
		if !d.IsValid() {
			t.Fatalf("%v isn't valid", d)
		}
		g := start.AddDate(0, 0, day)
		if got := d.FormatGregorian(time.DateOnly); day%97 == 0 && got != g.Format(time.DateOnly) {
			t.Fatalf("%v is %s, want %s", d, got, g.Format(time.DateOnly))
		}
		next := d.AddDays(1)
		if next.Compare(d) != 1 || d.DiffInDays(next) != 1 {
			t.Fatalf("the day after %v is %v", d, next)
		}
		if next.Day != 1 && next.Day != d.Day+1 || strings.HasPrefix(next.Format("m-d"), "00") {
			t.Fatalf("the day after %v is %v", d, next)
		}
		d = next
	}
}
