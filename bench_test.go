package jalali_test

import (
	"encoding/json"
	"testing"
	"time"

	jalali "github.com/m-negahi/laravel-jalali"
)

// Run them with go test -run xxx -bench . -benchmem

func BenchmarkFrom(b *testing.B) {
	now := time.Date(2026, 12, 26, 11, 0, 0, 0, time.UTC)
	b.ReportAllocs()
	for b.Loop() {
		_ = jalali.From(now).Date()
	}
}

func BenchmarkGregorian(b *testing.B) {
	d := jalali.D(1405, 10, 5)
	b.ReportAllocs()
	for b.Loop() {
		_ = d.Gregorian()
	}
}

func BenchmarkFormat(b *testing.B) {
	t := jalali.D(1405, 10, 5).At(14, 30, 0)
	for name, layout := range map[string]string{"numbers": "Y/m/d H:i", "names": "l j F Y"} {
		b.Run(name, func(b *testing.B) {
			b.ReportAllocs()
			for b.Loop() {
				_ = t.Format(layout)
			}
		})
	}
	b.Run("date", func(b *testing.B) {
		b.ReportAllocs()
		for b.Loop() {
			_ = t.Date().String()
		}
	})
}

func BenchmarkParse(b *testing.B) {
	for name, text := range map[string]string{
		"date": "1405/10/05", "persian": "۱۴۰۵/۱۰/۰۵", "names": "شنبه 5 دی 1405", "time": "1405-10-05 14:30:00",
	} {
		b.Run(name, func(b *testing.B) {
			b.ReportAllocs()
			for b.Loop() {
				if _, err := jalali.Parse(text); err != nil {
					b.Fatal(err)
				}
			}
		})
	}
	b.Run("layout", func(b *testing.B) {
		b.ReportAllocs()
		for b.Loop() {
			if _, err := jalali.ParseFormat("d/m/Y", "05/10/1405"); err != nil {
				b.Fatal(err)
			}
		}
	})
}

func BenchmarkJSON(b *testing.B) {
	type order struct {
		Day    jalali.Date     `json:"day"`
		PaidAt jalali.DateTime `json:"paid_at"`
	}
	value := order{jalali.D(1405, 10, 5), jalali.D(1405, 10, 5).At(14, 30, 0)}
	text, _ := json.Marshal(value)
	b.Run("write", func(b *testing.B) {
		b.ReportAllocs()
		for b.Loop() {
			_, _ = json.Marshal(value)
		}
	})
	b.Run("read", func(b *testing.B) {
		b.ReportAllocs()
		for b.Loop() {
			if err := json.Unmarshal(text, &value); err != nil {
				b.Fatal(err)
			}
		}
	})
}

func BenchmarkColumn(b *testing.B) {
	now := time.Date(2026, 12, 26, 11, 0, 0, 0, time.UTC)
	for name, src := range map[string]any{"time": now, "text": "2026-12-26 11:00:00"} {
		b.Run(name, func(b *testing.B) {
			var t jalali.DateTime
			b.ReportAllocs()
			for b.Loop() {
				if err := t.Scan(src); err != nil {
					b.Fatal(err)
				}
			}
		})
	}
	b.Run("date", func(b *testing.B) {
		var d jalali.Date
		b.ReportAllocs()
		for b.Loop() {
			if err := d.Scan("2026-12-26"); err != nil {
				b.Fatal(err)
			}
		}
	})
}

func BenchmarkWorkingDays(b *testing.B) {
	d := jalali.D(1405, 1, 1)
	b.ReportAllocs()
	for b.Loop() {
		_ = d.AddWorkingDays(20)
	}
}

func BenchmarkForHumans(b *testing.B) {
	from, to := jalali.D(1405, 10, 5).At(14, 30, 0), jalali.D(1405, 10, 5).At(14, 33, 0)
	b.ReportAllocs()
	for b.Loop() {
		_ = from.DiffForHumans(to)
	}
}
