package jalali_test

import (
	"encoding/json"
	"testing"
	"time"
	"unicode/utf8"

	"go.laravel.com/date"

	jalali "github.com/m-negahi/laravel-jalali"
)

// The fuzz targets run their seeds in go test, and search for more with
// go test -fuzz=FuzzParse.

// FuzzParse checks that whatever Parse accepts is a real day that it reads
// again from its own text.
func FuzzParse(f *testing.F) {
	for _, text := range []string{
		"", "1405-10-05", "۱۴٠5/1٠/۰۵ ۱۴:۳۰", "شنبه، ۵ دي ۱۴۰۵ - ۱۴:۳۰", "5 Dey 1405", "1405-10-05T14:30:00.123456+03:30",
		"\u200f1405/10/05", "1405-10-05\x00", "\xff\xfe", "0001-01-01 00:00Z", "1699-12-29", "1401-01-02 00:30", "İ 1405",
	} {
		f.Add(text)
	}
	f.Fuzz(func(t *testing.T, text string) {
		if d, err := jalali.ParseDate(text); err == nil {
			if !d.IsValid() || d.Year > 1699 {
				t.Fatalf("ParseDate(%q) = %#v", text, d)
			}
			if again, err := jalali.ParseDate(d.Format("j F Y")); d.Year >= 1000 && (err != nil || again != d) {
				t.Fatalf("%q: %v reads as %v, %v", text, d, again, err)
			}
			if moment, err := jalali.Parse(text); err != nil || moment.Date() != d {
				t.Fatalf("Parse(%q) = %v, %v, but ParseDate = %v", text, moment, err, d)
			}
		}
		moment, err := jalali.ParseIn(text, time.UTC)
		if err != nil || moment.Year() < 1000 {
			return
		}
		again, err := jalali.ParseIn(moment.Format("Y-m-d H:i:s.u P"), time.UTC)
		if err != nil || again.Time().Sub(moment.Time()).Abs() >= time.Microsecond {
			t.Fatalf("%q: %v reads as %v, %v", text, moment, again, err)
		}
	})
}

// FuzzParseFormat checks that no layout or text makes ParseFormat panic or
// return a day that isn't in the calendar.
func FuzzParseFormat(f *testing.F) {
	for _, seed := range [][2]string{
		{"Y-m-d", "1405-10-05"}, {"y/m/d", "05/10/05"}, {"l jS F Y", "شنبه 5م دی 1405"}, {"%A %d %B %Y", "شنبه 05 دی 1405"},
		{"Y/m/d h:i A", "1405/10/05 02:05 بعد از ظهر"}, {"Y-m-d H:i:s.u P", "1405-10-05 14:30:00.5 +0330"}, {`\Y Y \`, `Y 1405 \`},
		{"U", "1798282800"}, {"%", "%"}, {"\xff", "\xff"}, {"SSS Y", "م 1405"},
	} {
		f.Add(seed[0], seed[1])
	}
	f.Fuzz(func(t *testing.T, layout, text string) {
		moment, err := jalali.ParseFormat(layout, text)
		if err != nil {
			return
		}
		if y := moment.Year(); (y < 0 || y > 1700) && !hasLetter(layout, 'U') && !hasLetter(layout, 's') {
			t.Fatalf("ParseFormat(%q, %q) = %v", layout, text, moment)
		}
	})
}

func hasLetter(layout string, letter byte) bool {
	for i := range len(layout) {
		if layout[i] == letter {
			return true
		}
	}

	return false
}

// FuzzFormat checks that every layout formats every moment, and that valid
// text stays valid.
func FuzzFormat(f *testing.F) {
	f.Add("Y y m n F M d j S l D w N z W t L Q q H G h g i s v u A a e T P O Z c r U B I o", int64(1798282800), int64(5))
	f.Add(`\\\Y%%%Y%-d%n%`, int64(-62135596800), int64(0))
	f.Add("سال Y%", int64(253402300799), int64(999999999))
	f.Fuzz(func(t *testing.T, layout string, seconds, nanoseconds int64) {
		moment := jalali.From(time.Unix(seconds, nanoseconds))
		for _, locale := range []jalali.Locale{jalali.Persian, jalali.English, jalali.Kurdish, "none"} {
			for _, text := range []string{moment.FormatIn(locale, layout), moment.FormatWordIn(locale, layout)} {
				if utf8.ValidString(layout) && !utf8.ValidString(text) {
					t.Fatalf("%q formats as %q", layout, text)
				}
			}
		}
	})
}

// FuzzJSON checks that a date or a moment that decodes encodes to text that
// decodes to the same one.
func FuzzJSON(f *testing.F) {
	for _, text := range []string{
		`"1405-10-05"`, `"1405-10-05 14:30:00"`, `null`, `""`, `"۵ دی ۱۴۰۵"`, `5`, `{}`, `"\ud800"`, `"1405-10-05T14:30:00Z"`,
	} {
		f.Add([]byte(text))
	}
	f.Fuzz(func(t *testing.T, data []byte) {
		var d, d2 jalali.Date
		if json.Unmarshal(data, &d) == nil && (d.IsZero() || d.Year >= 1000) {
			out, err := json.Marshal(d)
			if err != nil || json.Unmarshal(out, &d2) != nil || d2 != d {
				t.Fatalf("%s: %#v encodes as %s, %v", data, d, out, err)
			}
		}
		var m, m2 jalali.DateTime
		if json.Unmarshal(data, &m) == nil && m.Year() >= 1325 {
			out, err := json.Marshal(m)
			if err != nil || json.Unmarshal(out, &m2) != nil {
				t.Fatalf("%s: %v encodes as %s, %v", data, m, out, err)
			}
			// The hour that the clock shows twice reads as the first one.
			if gap := m.Time().Sub(m2.Time()); gap < 0 || gap >= time.Hour+time.Second || gap >= time.Second && gap < time.Hour {
				t.Fatalf("%s: %v reads again as %v", data, m, m2)
			}
		}
	})
}

// FuzzScan checks that text which a column may hold scans to a value that
// stores the same text.
func FuzzScan(f *testing.F) {
	for _, text := range []string{
		"2026-12-26", "2026-12-26 14:30:00", "2026-12-26T14:30:00.123456Z", "2026-12-26 14:30:00+00", "0000-00-00", "", "2026-02-30", "infinity",
	} {
		f.Add([]byte(text))
	}
	f.Fuzz(func(t *testing.T, text []byte) {
		var d jalali.Date
		if d.Scan(text) == nil && d.IsValid() {
			stored, err := d.Value()
			if want, _ := date.Parse(string(text[:10])); err != nil || stored != want.String() {
				t.Fatalf("%q stores %v, %v", text, stored, err)
			}
		}
		var m, again jalali.DateTime
		if m.Scan(text) == nil && m.Scan(string(text)) == nil && !m.IsZero() && m.Year() > 0 && m.Year() < 9378 {
			stored, err := m.Value()
			if err != nil || again.Scan(stored) != nil || m.Time().Sub(again.Time()).Abs() >= time.Microsecond {
				t.Fatalf("%q stores %v, %v", text, stored, err)
			}
		}
	})
}
