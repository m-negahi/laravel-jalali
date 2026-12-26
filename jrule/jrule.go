// Package jrule has the validation rules for Jalali dates. Use them in a form's
// Rules method beside Laravel's own:
//
//	func (f *StoreBooking) Rules() validation.Rules {
//		return validation.For(f,
//			jrule.Field(&f.StartsOn, rule.Required, jrule.TodayOrAfter),
//			jrule.Field(&f.EndsOn, rule.Required, jrule.AfterOrEqual(&f.StartsOn)),
//		)
//	}
//
// A field may be a [jalali.Date], a [jalali.DateTime], or a string in any of the
// forms that [jalali.Parse] reads. For text in a layout of your own, use [Format],
// and give the layout to the other rules on the field with [Check.Layout]. Rules
// skip a field that is missing or blank.
package jrule

import (
	"context"
	"errors"
	"fmt"
	"reflect"
	"strconv"
	"strings"
	"time"

	"go.laravel.com/date"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	jalali "github.com/m-negahi/laravel-jalali"
)

// The messages for a field whose Go type is [jalali.Date] or
// [jalali.DateTime]. Laravel checks the type before any rule runs, and says only
// that the field is invalid. [Field] sets these in place of that.
const (
	InvalidDate     = "The :attribute field must be a valid Jalali date."
	InvalidDateTime = "The :attribute field must be a valid Jalali date and time."
)

// Field is Laravel's rule.Field for a date: text that isn't a date gets the
// message [InvalidDate] or [InvalidDateTime], by the field's type.
//
//	jrule.Field(&f.Birthday, rule.Required, jrule.MinAge(18))
func Field[T any](ptr *T, rules ...validation.Rule) rule.FieldRules {
	field := rule.Field(ptr, rules...)
	switch any(*new(T)).(type) {
	case jalali.Date, *jalali.Date, validation.Sometimes[jalali.Date], validation.Sometimes[*jalali.Date]:
		return field.Invalid(InvalidDate)
	case jalali.DateTime, *jalali.DateTime, validation.Sometimes[jalali.DateTime], validation.Sometimes[*jalali.DateTime]:
		return field.Invalid(InvalidDateTime)
	}

	return field
}

// Check is a rule whose message [Check.Message] can change.
type Check struct {
	name    string
	message string
	layouts []string
	others  []any
	paths   []string
	passes  func(ctx context.Context, value moment, others []moment) bool
	reads   func(value any, layouts []string) (moment, bool)
	replace map[string]string
}

var (
	// Date requires a real Jalali date without a time, such as "1405/10/05",
	// "1405-10-05", or "۵ دی ۱۴۰۵".
	Date = Check{name: "date", message: InvalidDate, reads: func(value any, layouts []string) (moment, bool) {
		m, ok := read(value, layouts)
		return m, ok && m.day
	}}
	// DateTime requires a real Jalali date with a time, such as
	// "1405/10/05 14:30". Use it on a string: a [jalali.DateTime] always has a
	// time, because one that is sent as a date alone is its midnight.
	DateTime = Check{name: "datetime", message: InvalidDateTime, reads: func(value any, layouts []string) (moment, bool) {
		m, ok := read(value, layouts)
		return m, ok && !m.day
	}}

	// AfterToday requires a date after today.
	AfterToday = today("after_today", "The :attribute field must be a date after today.",
		func(order int) bool { return order > 0 })
	// TodayOrAfter requires today or a later date.
	TodayOrAfter = today("today_or_after", "The :attribute field must be today or a later date.",
		func(order int) bool { return order >= 0 })
	// BeforeToday requires a date before today.
	BeforeToday = today("before_today", "The :attribute field must be a date before today.",
		func(order int) bool { return order < 0 })
	// TodayOrBefore requires today or an earlier date.
	TodayOrBefore = today("today_or_before", "The :attribute field must be today or an earlier date.",
		func(order int) bool { return order <= 0 })

	// Future requires a moment after now, or a date after today.
	Future = Check{name: "future", message: "The :attribute field must be in the future.",
		passes: func(ctx context.Context, value moment, _ []moment) bool {
			return value.compare(moment{at: jalali.Now(ctx)}) > 0
		}}
	// Past requires a moment before now, or a date before today.
	Past = Check{name: "past", message: "The :attribute field must be in the past.",
		passes: func(ctx context.Context, value moment, _ []moment) bool {
			return value.compare(moment{at: jalali.Now(ctx)}) < 0
		}}

	// WorkingDay requires a date that is neither in the weekend nor a holiday,
	// as [jalali.Date.IsWorkingDay] says.
	WorkingDay = Check{name: "working_day", message: "The :attribute field must be a working day.",
		passes: func(_ context.Context, value moment, _ []moment) bool { return value.at.IsWorkingDay() }}
)

// Format requires text in one of the layouts, with the letters that
// [jalali.DateTime.Format] lists, such as Format("d/m/Y").
func Format(layouts ...string) Check {
	sample := jalali.D(1405, 10, 25).At(14, 30, 0)
	examples := make([]string, len(layouts))
	for i, layout := range layouts {
		examples[i] = sample.Format(layout)
	}

	return Check{
		name:    "format",
		message: "The :attribute field must be a Jalali date written as :example.",
		layouts: layouts,
		reads: func(value any, layouts []string) (moment, bool) {
			if _, ok := textOf(value); !ok {
				return moment{}, false
			}
			return read(value, layouts)
		},
		replace: map[string]string{"format": strings.Join(layouts, ", "), "example": strings.Join(examples, ", ")},
	}
}

// After requires a date after other, which is a pointer to another field of the
// form (&f.StartsOn), a [jalali.Date], a [jalali.DateTime], a [time.Time], a
// [date.Date], or a Jalali date as text ("1405/01/01").
//
// A date compares with a moment by its day, so a date is not after a moment on
// the same day. After panics when other is none of these, or isn't a real date.
func After(other any) Check {
	return compared("after", "The :attribute field must be a date after :date.", other,
		func(order int) bool { return order > 0 })
}

// AfterOrEqual requires other or a later date. other is as in [After].
func AfterOrEqual(other any) Check {
	return compared("after_or_equal", "The :attribute field must be :date or a later date.", other,
		func(order int) bool { return order >= 0 })
}

// Before requires a date before other. other is as in [After].
func Before(other any) Check {
	return compared("before", "The :attribute field must be a date before :date.", other,
		func(order int) bool { return order < 0 })
}

// BeforeOrEqual requires other or an earlier date. other is as in [After].
func BeforeOrEqual(other any) Check {
	return compared("before_or_equal", "The :attribute field must be :date or an earlier date.", other,
		func(order int) bool { return order <= 0 })
}

// Equal requires the same date or moment as other. other is as in [After].
func Equal(other any) Check {
	return compared("equal", "The :attribute field must be the same date as :date.", other,
		func(order int) bool { return order == 0 })
}

// NotEqual requires another date or moment than other. other is as in [After].
func NotEqual(other any) Check {
	return compared("not_equal", "The :attribute field must be a different date from :date.", other,
		func(order int) bool { return order != 0 })
}

// Between requires a date from first to last, both included. Each is as in
// [After].
func Between(first, last any) Check {
	return Check{
		name:    "between",
		message: "The :attribute field must be a date from :min to :max.",
		others:  []any{checked("between", first), checked("between", last)},
		passes: func(_ context.Context, value moment, others []moment) bool {
			return value.compare(others[0]) >= 0 && value.compare(others[1]) <= 0
		},
	}
}

// MinAge requires the birthday of someone who is at least years old today.
func MinAge(years int) Check {
	return Check{
		name:    "min_age",
		message: "The :attribute field must be the birthday of someone at least :min years old.",
		passes: func(ctx context.Context, value moment, _ []moment) bool {
			born := value.at.Date()
			return !born.IsFuture(ctx) && born.Age(ctx) >= years
		},
		replace: map[string]string{"min": strconv.Itoa(years)},
	}
}

// MaxAge requires the birthday of someone who is at most years old today, and
// was born by today.
func MaxAge(years int) Check {
	return Check{
		name:    "max_age",
		message: "The :attribute field must be the birthday of someone at most :max years old.",
		passes: func(ctx context.Context, value moment, _ []moment) bool {
			born := value.at.Date()
			return !born.IsFuture(ctx) && born.Age(ctx) <= years
		},
		replace: map[string]string{"max": strconv.Itoa(years)},
	}
}

func today(name, message string, passes func(order int) bool) Check {
	return Check{name: name, message: message, passes: func(ctx context.Context, value moment, _ []moment) bool {
		return passes(value.at.Date().Compare(jalali.Today(ctx)))
	}}
}

func compared(name, message string, other any, passes func(order int) bool) Check {
	return Check{
		name:    name,
		message: message,
		others:  []any{checked(name, other)},
		passes: func(_ context.Context, value moment, others []moment) bool {
			return passes(value.compare(others[0]))
		},
	}
}

// checked returns other as a moment, or as it is when it points to a field.
func checked(name string, other any) any {
	if v := reflect.ValueOf(other); v.Kind() == reflect.Pointer && !v.IsNil() {
		return other
	}
	m, ok := read(other, nil)
	if !ok || m.at.IsZero() {
		panic(fmt.Sprintf("jrule: %s takes a field pointer such as &f.StartsOn or a date, not %#v", name, other))
	}

	return m
}

// Message returns the rule with another message. It may use the same
// placeholders, such as :attribute and :date.
func (c Check) Message(text string) Check {
	c.message = text

	return c
}

// Layout returns the rule reading text in one of the layouts, in the field and in
// a field it compares with, such as After(&f.StartsOn).Layout("d/m/Y").
func (c Check) Layout(layouts ...string) Check {
	c.layouts = layouts

	return c
}

// ResolveField finds the fields that the rule compares with. Laravel calls it.
func (c Check) ResolveField(resolve func(ptr any) string) validation.Rule {
	c.paths = make([]string, len(c.others))
	for i, other := range c.others {
		if _, fixed := other.(moment); !fixed {
			c.paths[i] = resolve(other)
		}
	}

	return c
}

// Validate implements [validation.Rule].
func (c Check) Validate(ctx context.Context, field validation.Field) error {
	// Laravel skips a blank field, but doesn't know a zero date in a struct that is
	// validated without a request.
	switch value := field.Value.(type) {
	case jalali.Date:
		if value.IsZero() {
			return nil
		}
	case jalali.DateTime:
		if value.IsZero() {
			return nil
		}
	}

	replace := map[string]string{}
	for key, value := range c.replace {
		replace[key] = localized(ctx, value)
	}

	others := make([]moment, len(c.others))
	known := true
	for i, other := range c.others {
		var label string
		if fixed, ok := other.(moment); ok {
			others[i], label = fixed, localized(ctx, fixed.String())
		} else {
			if c.paths == nil {
				return errors.New("jrule: a rule that compares with a field must be used inside validation.For")
			}
			target := field.Other(c.paths[i])
			var ok bool
			others[i], ok = read(target.Value, c.layouts)
			known, label = known && ok, target.Label()
		}
		if len(c.others) == 2 {
			replace[[...]string{"min", "max"}[i]] = label
		} else {
			replace["date"], replace["other"] = label, label
		}
	}

	reads := c.reads
	if reads == nil {
		reads = read
	}
	value, ok := reads(field.Value, c.layouts)
	if ok && known && (c.passes == nil || c.passes(ctx, value, others)) {
		return nil
	}

	return &validation.Failure{Rule: "jalali_" + c.name, Message: c.message, Replace: replace}
}

// localized writes a date's digits as the request's language does.
func localized(ctx context.Context, text string) string {
	if jalali.LocaleOf(ctx) == jalali.English {
		return text
	}

	return jalali.ToPersianDigits(text)
}

// A moment is a date, or a date with a time.
type moment struct {
	at  jalali.DateTime
	day bool
}

func (m moment) compare(other moment) int {
	if m.day || other.day {
		return m.at.Date().Compare(other.at.Date())
	}

	return m.at.Compare(other.at)
}

func (m moment) String() string {
	if m.day {
		return m.at.Format("Y/m/d")
	}

	return m.at.Format("Y/m/d H:i")
}

func textOf(value any) (string, bool) {
	v := reflect.ValueOf(value)
	for v.Kind() == reflect.Pointer && !v.IsNil() {
		v = v.Elem()
	}

	return v.String(), v.Kind() == reflect.String
}

// read reads a date from a field's value or a rule's argument.
func read(value any, layouts []string) (moment, bool) {
	if v := reflect.ValueOf(value); v.Kind() == reflect.Pointer && !v.IsNil() {
		return read(v.Elem().Interface(), layouts)
	}

	switch value := value.(type) {
	case jalali.Date:
		return moment{value.StartOfDay(), true}, value.IsValid()
	case date.Date:
		return moment{jalali.FromDate(value).StartOfDay(), true}, !value.IsZero()
	case jalali.DateTime:
		return moment{at: jalali.From(value.Time())}, !value.IsZero()
	case time.Time:
		return moment{at: jalali.From(value)}, !value.IsZero()
	}

	text, ok := textOf(value)
	if !ok {
		return moment{}, false
	}
	for _, layout := range layouts {
		if t, err := jalali.ParseFormat(layout, text); err == nil {
			return moment{t, !hasTime(layout)}, true
		}
	}
	if layouts != nil || strings.TrimSpace(text) == "" {
		return moment{}, false
	}
	// This reads the default format too, as a field of these types does.
	var d jalali.Date
	if d.UnmarshalText([]byte(text)) == nil {
		return moment{d.StartOfDay(), true}, true
	}
	var t jalali.DateTime
	err := t.UnmarshalText([]byte(text))

	return moment{at: t}, err == nil
}

// hasTime reports whether a layout shows a time of day, by formatting two times
// of the same day.
func hasTime(layout string) bool {
	d := jalali.D(1405, 1, 1)

	return d.At(1, 2, 3).Format(layout) != d.At(14, 5, 6).Format(layout)
}
