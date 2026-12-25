package jrule_test

import (
	"context"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/date"
	"go.laravel.com/lang"
	"go.laravel.com/laraveltest"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	jalali "github.com/m-negahi/laravel-jalali"
	"github.com/m-negahi/laravel-jalali/jrule"
)

type form struct {
	On    string          `json:"on"`
	Other string          `json:"other"`
	Day   *jalali.Date    `json:"day"`
	At    jalali.DateTime `json:"at"`
}

// today is Saturday 5 Dey 1405 at 14:00.
func today(t *testing.T) context.Context {
	t.Helper()

	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{jalali.New()}})
	client.TravelTo(jalali.MustDate(1405, 10, 5).At(14, 0, 0).Time())

	return client.Context()
}

func message(t *testing.T, ctx context.Context, f *form, fields ...validation.FieldRules) string {
	t.Helper()

	failed, err := validation.Validate(ctx, f, fields...)
	if err != nil {
		t.Fatal(err)
	}
	for _, messages := range failed.All() {
		return messages[0]
	}

	return ""
}

func TestRulesPassAndFail(t *testing.T) {
	ctx := today(t)
	newYear := jalali.MustDate(1405, 1, 1)

	for name, test := range map[string]struct {
		rule       jrule.Check
		pass, fail []string
	}{
		"date":     {jrule.Date, []string{"1405/10/05", "۱۴۰۳-۱۲-۳۰", "5 دی 1405", ""}, []string{"1404-12-30", "1405-10-05 14:30", "2026-12-26", "x"}},
		"datetime": {jrule.DateTime, []string{"1405/10/05 14:30", "1405-10-05T14:30:00Z"}, []string{"1405/10/05", "1405/10/05 25:00"}},
		"format":   {jrule.Format("d/m/Y", "Y/m"), []string{"05/10/1405", "1405/10"}, []string{"1405-10-05", "31/07/1405"}},
		"after":    {jrule.After(newYear), []string{"1405/01/02"}, []string{"1405/01/01", "1404/12/29", "x"}},
		// A date and a moment on that day are the same day.
		"after a moment":    {jrule.After(newYear.At(9, 0, 0)), []string{"1405/01/01 09:01", "1405/01/02"}, []string{"1405/01/01 09:00", "1405/01/01"}},
		"after or equal":    {jrule.AfterOrEqual("1405/01/01"), []string{"1405/01/01", "1405/01/01 00:00"}, []string{"1404/12/29"}},
		"before":            {jrule.Before(date.Date{Year: 2026, Month: time.March, Day: 21}), []string{"1404/12/29"}, []string{"1405/01/01"}},
		"before or equal":   {jrule.BeforeOrEqual(newYear), []string{"1405/01/01"}, []string{"1405/01/02"}},
		"equal":             {jrule.Equal(newYear), []string{"1405/1/1", "۱ فروردین ۱۴۰۵"}, []string{"1405/01/02"}},
		"not equal":         {jrule.NotEqual(newYear), []string{"1405/01/02"}, []string{"1405/01/01"}},
		"between":           {jrule.Between(newYear, "1405/01/13"), []string{"1405/01/01", "1405/01/13 23:59"}, []string{"1404/12/29", "1405/01/14"}},
		"after today":       {jrule.AfterToday, []string{"1405/10/06"}, []string{"1405/10/05", "1405/10/05 23:00"}},
		"today or after":    {jrule.TodayOrAfter, []string{"1405/10/05", "1405/10/05 01:00"}, []string{"1405/10/04"}},
		"before today":      {jrule.BeforeToday, []string{"1405/10/04"}, []string{"1405/10/05"}},
		"today or before":   {jrule.TodayOrBefore, []string{"1405/10/05"}, []string{"1405/10/06"}},
		"future":            {jrule.Future, []string{"1405/10/05 14:01", "1405/10/06"}, []string{"1405/10/05 13:59", "1405/10/05"}},
		"past":              {jrule.Past, []string{"1405/10/05 13:59", "1405/10/04"}, []string{"1405/10/05 14:01", "1405/10/05"}},
		"working day":       {jrule.WorkingDay, []string{"1405/10/05", "1405/10/09"}, []string{"1405/10/10", "1405/10/11"}},
		"min age":           {jrule.MinAge(18), []string{"1387/10/05"}, []string{"1387/10/06"}},
		"max age":           {jrule.MaxAge(18), []string{"1386/10/06", "1405/10/05"}, []string{"1386/10/05", "1405/10/06"}},
		"after in a layout": {jrule.After("1405/01/01").Layout("d/m/Y"), []string{"02/01/1405"}, []string{"01/01/1405", "1405/01/02"}},
	} {
		t.Run(name, func(t *testing.T) {
			for _, text := range test.pass {
				f := form{On: text}
				if got := message(t, ctx, &f, rule.Field(&f.On, test.rule)); got != "" {
					t.Errorf("%q fails: %s", text, got)
				}
			}
			for _, text := range test.fail {
				f := form{On: text}
				if message(t, ctx, &f, rule.Field(&f.On, test.rule)) == "" {
					t.Errorf("%q passes", text)
				}
			}
		})
	}
}

func TestRulesOnLeapDays(t *testing.T) {
	for _, test := range []struct {
		today      jalali.Date
		rule       jrule.Check
		pass, fail []string
	}{
		{jalali.MustDate(1403, 12, 30), jrule.TodayOrAfter, []string{"1403/12/30", "1404/01/01"}, []string{"1403/12/29", "1404/12/30"}},
		{jalali.MustDate(1403, 12, 30), jrule.AfterToday, []string{"1404/01/01", "1408/12/30"}, []string{"1403/12/30", "1407/12/30"}},
		{jalali.MustDate(1404, 1, 1), jrule.BeforeToday, []string{"1403/12/30", "1399/12/30"}, []string{"1404/01/01", "1402/12/30"}},
		{jalali.MustDate(1404, 1, 1), jrule.Between("1403/12/30", "1404/12/29"), []string{"1403/12/30", "1404/12/29"}, []string{"1403/12/29", "1404/12/30", "1405/01/01"}},
		{jalali.MustDate(1404, 1, 1), jrule.Format("d/m/Y"), []string{"30/12/1403", "۳۰/۱۲/۱۳۹۹"}, []string{"30/12/1404", "31/12/1403"}},
		// Someone born on 30 Esfand turns 18 on 29 Esfand of a year without that day.
		{jalali.MustDate(1405, 12, 28), jrule.MinAge(18), []string{"1387/12/28"}, []string{"1387/12/29", "1387/12/30"}},
		{jalali.MustDate(1405, 12, 29), jrule.MinAge(18), []string{"1387/12/29", "1387/12/30"}, []string{"1388/01/01"}},
		{jalali.MustDate(1403, 12, 29), jrule.MinAge(4), []string{"1399/12/29"}, []string{"1399/12/30"}},
		{jalali.MustDate(1403, 12, 30), jrule.MinAge(4), []string{"1399/12/30"}, []string{"1400/01/01"}},
	} {
		client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{jalali.New()}})
		client.TravelTo(test.today.At(14, 0, 0).Time())
		for text, passes := range outcomes(test.pass, test.fail) {
			f := form{On: text}
			if got := message(t, client.Context(), &f, rule.Field(&f.On, test.rule)); (got == "") != passes {
				t.Errorf("on %v, %q passes: %v, want %v (%s)", test.today, text, got == "", passes, got)
			}
		}
	}
}

func outcomes(pass, fail []string) map[string]bool {
	texts := map[string]bool{}
	for _, text := range pass {
		texts[text] = true
	}
	for _, text := range fail {
		texts[text] = false
	}

	return texts
}

func TestRulesCompareFields(t *testing.T) {
	ctx := today(t)
	day := jalali.MustDate(1405, 10, 5)

	f := form{On: "1405/10/06", Other: "1405/10/05", Day: &day, At: day.At(10, 0, 0)}
	for _, check := range []jrule.Check{
		jrule.After(&f.Other), jrule.After(&f.Day), jrule.After(&f.At), jrule.Between(&f.Day, "1405/10/06"), jrule.NotEqual(&f.At),
	} {
		if got := message(t, ctx, &f, rule.Field(&f.On, check)); got != "" {
			t.Error(got)
		}
	}
	if message(t, ctx, &f, rule.Field(&f.Day, jrule.After(&f.On))) == "" || message(t, ctx, &f, rule.Field(&f.At, jrule.Future)) == "" {
		t.Error("typed fields pass")
	}

	// A field that isn't a date can't be compared with.
	f.Other = ""
	if message(t, ctx, &f, rule.Field(&f.On, jrule.After(&f.Other))) == "" {
		t.Error("a date is after a blank field")
	}
}

func TestMessages(t *testing.T) {
	ctx := today(t)
	persian := lang.WithLocale(ctx, "fa")
	f := form{On: "1405/01/01", Other: "1405/02/01"}

	for _, test := range []struct {
		rule         jrule.Check
		english, own string
	}{
		{jrule.DateTime, "The on field must be a valid Jalali date and time.", "on یک تاریخ و زمان شمسی معتبر نیست."},
		{jrule.After("1405/02/01"), "The on field must be a date after 1405/02/01.", "on باید بعد از ۱۴۰۵/۰۲/۰۱ باشد."},
		{jrule.After(&f.Other), "The on field must be a date after other.", "on باید بعد از other باشد."},
		{jrule.Between(&f.Other, "1405/03/01"), "The on field must be a date from other to 1405/03/01.", "on باید بین other و ۱۴۰۵/۰۳/۰۱ باشد."},
		{jrule.MinAge(18), "The on field must be the birthday of someone at least 18 years old.", "با توجه به on، سن باید حداقل ۱۸ سال باشد."},
		{jrule.Format("d/m/Y"), "The on field must be a Jalali date written as 25/10/1405.", "on باید یک تاریخ شمسی مانند ۲۵/۱۰/۱۴۰۵ باشد."},
		{jrule.After("1405/02/01").Message("Not before :date"), "Not before 1405/02/01", "Not before ۱۴۰۵/۰۲/۰۱"},
	} {
		if got := message(t, lang.WithLocale(ctx, "en"), &f, rule.Field(&f.On, test.rule)); got != test.english {
			t.Errorf("got %q, want %q", got, test.english)
		}
		if got := message(t, persian, &f, rule.Field(&f.On, test.rule)); got != test.own {
			t.Errorf("got %q, want %q", got, test.own)
		}
	}
}

func TestAMistakeInARulePanics(t *testing.T) {
	for _, other := range []any{"1404-12-30", 5, nil} {
		func() {
			defer func() {
				if recover() == nil {
					t.Errorf("After(%v) didn't panic", other)
				}
			}()
			jrule.After(other)
		}()
	}
}
