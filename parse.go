package jalali

import (
	"fmt"
	"strconv"
	"strings"
	"time"
	"unicode"
	"unicode/utf8"
)

// maxParsedYear is the last year that text may hold. A later one is a
// Gregorian date in a field for a Jalali one, such as what a browser's date
// input sends, which would otherwise be stored six centuries from now.
const maxParsedYear = 1699

// ParseDate reads a Jalali date written with its year first, such as
// "1405/10/05", "1405-10-5", "1405.10.05", or "۱۴۰۵/۱۰/۰۵", or with the month's
// name, such as "5 دی 1405" or "شنبه ۵ دی ۱۴۰۵". The weekday isn't checked. For another order, use
// [ParseFormat].
//
// It returns an error for a day that isn't in the calendar, and for a year past
// 1699, which is a Gregorian date in the wrong place.
func ParseDate(text string) (Date, error) {
	r := newReader(text)
	d, ok := r.date()
	if !ok || r.rest != "" {
		return Date{}, fmt.Errorf("jalali: %q isn't a Jalali date written as 1405-10-05", text)
	}

	return d, nil
}

// Parse reads a Jalali date and time, such as "1405-10-05 14:30:00",
// "1405/10/05 14:30", "1405-10-05T14:30:00+03:30", or "5 دی 1405 14:30". Text
// without a time is midnight, and text without an offset is in the default
// time zone.
func Parse(text string) (DateTime, error) {
	return ParseIn(text, settings().location)
}

// ParseIn is [Parse] for text written in another time zone.
func ParseIn(text string, loc *time.Location) (DateTime, error) {
	fail := func() (DateTime, error) {
		return DateTime{}, fmt.Errorf("jalali: %q isn't a Jalali date and time written as 1405-10-05 14:30:00", text)
	}

	r := newReader(text)
	d, ok := r.date()
	if !ok {
		return fail()
	}
	if r.rest == "" {
		return d.AtIn(0, 0, 0, loc), nil
	}
	if !r.any(" t,،-") {
		return fail()
	}
	for r.any(" -،,") {
	}

	hour, hourOK := r.number(1, 2)
	minuteOK := r.literal(":")
	minute, ok := r.number(2, 2)
	if !hourOK || !minuteOK || !ok {
		return fail()
	}
	second, nanosecond := 0, 0
	if r.literal(":") {
		if second, ok = r.number(2, 2); !ok {
			return fail()
		}
		if r.literal(".") {
			if nanosecond, ok = r.fraction(); !ok {
				return fail()
			}
		}
	}
	if !IsValidTime(hour, minute, second) {
		return fail()
	}
	if r.rest != "" {
		r.any(" ")
		offset, ok := r.offset()
		if !ok || r.rest != "" {
			return fail()
		}
		g := d.utc()
		t := time.Date(g.Year(), g.Month(), g.Day(), hour, minute, second, nanosecond, time.FixedZone("", offset))

		return DateTime{t.In(loc)}, nil
	}

	return DateTime{clockOn(d, hour, minute, second, nanosecond, loc)}, nil
}

// ParseFormat reads text in exactly one layout, with the letters of
// [DateTime.Format] for a year, month, day, weekday, or time of day, and S, P, O,
// and U:
//
//	jalali.ParseFormat("d/m/Y", "05/10/1405")
//	jalali.ParseFormat("Y/m/d H:i", "۱۴۰۵/۱۰/۰۵ ۱۴:۳۰")
//
// It returns an error for a layout with any other letter. The layout needs a year.
// Without a month or a day, it reads the first one. A
// two-digit year is from 1350 to 1449.
func ParseFormat(layout, text string) (DateTime, error) {
	return ParseFormatIn(layout, text, settings().location)
}

// ParseFormatIn is [ParseFormat] for text written in another time zone.
func ParseFormatIn(layout, text string, loc *time.Location) (DateTime, error) {
	t, ok := readFormat(layout, text, loc)
	if !ok {
		return DateTime{}, fmt.Errorf("jalali: %q isn't a Jalali date written as %s", text, layout)
	}

	return t, nil
}

func readFormat(layout, text string, loc *time.Location) (DateTime, bool) {
	r := newReader(text)
	year, month, day := 0, 1, 1
	hour, minute, second, nanosecond := 0, 0, 0, 0
	afternoon, meridiem, twelve := false, false, false
	unix, hasUnix := int64(0), false
	offset, hasOffset := 0, false

	for _, token := range parseLayout(strings.TrimSpace(layout)) {
		ok := true
		switch token.letter {
		case 0:
			ok = r.literal(token.text)
		case 'Y', 'o':
			year, ok = r.number(4, 4)
		case 'y':
			year, ok = r.number(2, 2)
			if year += 1400; year >= 1450 {
				year -= 100
			}
		case 'm', 'n':
			month, ok = r.number(1, 2)
		case 'F':
			month, ok = r.name(words().months)
		case 'M':
			month, ok = r.name(words().shortMonths)
		case 'd', 'j':
			day, ok = r.number(1, 2)
		case 'S':
			// A language may not have a suffix to write.
			r.name(words().ordinals)
		case 'l':
			_, ok = r.name(words().weekdays)
		case 'D':
			_, ok = r.name(words().shortWeekdays)
		case 'H', 'G':
			hour, ok = r.number(1, 2)
		case 'h', 'g':
			hour, ok = r.number(1, 2)
			ok, twelve = ok && hour >= 1 && hour <= 12, true
		case 'i':
			minute, ok = r.number(2, 2)
		case 's':
			second, ok = r.number(2, 2)
		case 'u', 'v':
			nanosecond, ok = r.fraction()
		case 'a', 'A':
			var half int
			half, ok = r.name(words().meridiems)
			ok = ok && half > 0
			afternoon, meridiem = half == 2, true
		case 'P', 'O':
			offset, ok = r.offset()
			hasOffset = true
		case 'U':
			unix, ok = r.unix()
			hasUnix = true
		default:
			ok = false
		}
		if !ok {
			return DateTime{}, false
		}
	}
	if r.rest != "" {
		return DateTime{}, false
	}
	if hasUnix {
		return DateTime{time.Unix(unix, 0).In(loc)}, true
	}
	if twelve && !meridiem {
		return DateTime{}, false
	}
	if twelve {
		hour %= 12
		if afternoon {
			hour += 12
		}
	}
	if year > maxParsedYear || !IsValidDate(year, month, day) || !IsValidTime(hour, minute, second) {
		return DateTime{}, false
	}

	d := Date{year, month, day}
	if hasOffset {
		g := d.utc()
		t := time.Date(g.Year(), g.Month(), g.Day(), hour, minute, second, nanosecond, time.FixedZone("", offset))

		return DateTime{t.In(loc)}, true
	}

	return DateTime{clockOn(d, hour, minute, second, nanosecond, loc)}, true
}

// A reader reads text from its start.
type reader struct {
	rest string
}

func newReader(text string) *reader {
	return &reader{strings.TrimSpace(normalize(text))}
}

// normalize makes the ways to type the same text equal: digits, the letters that
// keyboards type for ی and ک, آ without its sign, half-spaces, runs of spaces,
// vowel marks, marks that set the text's direction, and case.
func normalize(text string) string {
	if isNormal(text) {
		return text
	}

	var b strings.Builder
	b.Grow(len(text))
	space := false
	for _, r := range text {
		switch {
		case r >= '۰' && r <= '۹':
			r += '0' - '۰'
		case r >= '٠' && r <= '٩':
			r += '0' - '٠'
		case r == 'ي' || r == 'ى':
			r = 'ی'
		case r == 'ك':
			r = 'ک'
		case r == 'آ':
			r = 'ا'
		case r == '\u200c' || unicode.IsSpace(r):
			r = ' '
		case r >= '\u0300' && unicode.Is(unicode.Mn, r) || isDirection(r):
			continue
		default:
			r = unicode.ToLower(r)
		}
		if r == ' ' && space {
			continue
		}
		space = r == ' '
		b.WriteRune(r)
	}

	return b.String()
}

// isNormal reports whether text is in ASCII and has nothing for normalize to
// change, as a date that a program wrote.
func isNormal(text string) bool {
	for i := range len(text) {
		char := text[i]
		if char < ' ' || char > '~' || char >= 'A' && char <= 'Z' || char == ' ' && i > 0 && text[i-1] == ' ' {
			return false
		}
	}

	return true
}

// isDirection reports whether r only sets the text's direction, which comes along
// when text is copied from a page or a document.
func isDirection(r rune) bool {
	switch {
	case r == '\u061c', r == '\u200e', r == '\u200f', r >= '\u202a' && r <= '\u202e', r >= '\u2066' && r <= '\u2069', r == '\ufeff':
		return true
	}

	return false
}

func (r *reader) literal(text string) bool {
	rest, ok := strings.CutPrefix(r.rest, normalize(text))
	if ok {
		r.rest = rest
	}

	return ok
}

// any reads one of the characters in chars.
func (r *reader) any(chars string) bool {
	next, size := utf8.DecodeRuneInString(r.rest)
	if size == 0 || !strings.ContainsRune(chars, next) {
		return false
	}
	r.rest = r.rest[size:]

	return true
}

func (r *reader) number(least, most int) (int, bool) {
	n := 0
	for n < len(r.rest) && n < most && r.rest[n] >= '0' && r.rest[n] <= '9' {
		n++
	}
	if n < least {
		return 0, false
	}
	value, err := strconv.Atoi(r.rest[:n])
	r.rest = r.rest[n:]

	return value, err == nil
}

// fraction reads the digits after a decimal point as nanoseconds.
func (r *reader) fraction() (int, bool) {
	before := r.rest
	value, ok := r.number(1, 9)
	for range 9 - (len(before) - len(r.rest)) {
		value *= 10
	}

	return value, ok
}

func (r *reader) unix() (int64, bool) {
	value, err := strconv.ParseInt(r.rest, 10, 64)
	r.rest = ""

	return value, err == nil
}

// offset reads Z, +03:30, +0330, or +03 as seconds.
func (r *reader) offset() (int, bool) {
	if r.any("z") {
		return 0, true
	}
	sign := 1
	if r.any("-") {
		sign = -1
	} else if !r.any("+") {
		return 0, false
	}
	hours, ok := r.number(2, 2)
	if !ok {
		return 0, false
	}
	minutes, seconds := 0, 0
	if r.literal(":") || r.rest != "" {
		if minutes, ok = r.number(2, 2); !ok {
			return 0, false
		}
		// Offsets of the past have seconds, such as Tehran's before 1314.
		before := r.rest
		r.literal(":")
		if seconds, ok = r.number(2, 2); !ok {
			r.rest = before
		}
	}

	return sign * (hours*3600 + minutes*60 + seconds), hours <= 14 && minutes <= 59 && seconds <= 59
}

// date reads a date with its year first, or with a month's name.
func (r *reader) date() (Date, bool) {
	if _, ok := r.name(words().weekdays); ok {
		r.any("،,")
		r.any(" ")
	}

	d, ok := Date{}, false
	before := r.rest
	if d.Year, ok = r.number(4, 4); ok {
		if separator := r.rest; r.any("-/.") {
			separator = separator[:1]
			if d.Month, ok = r.number(1, 2); !ok || !r.literal(separator) {
				return Date{}, false
			}
		} else {
			r.any(" ")
			if d.Month, ok = r.month(); !ok {
				return Date{}, false
			}
		}
		d.Day, ok = r.number(1, 2)
	} else {
		r.rest = before
		if d.Day, ok = r.number(1, 2); !ok {
			return Date{}, false
		}
		r.any(" ")
		if d.Month, ok = r.month(); !ok {
			return Date{}, false
		}
		d.Year, ok = r.number(4, 4)
	}

	return d, ok && d.Year <= maxParsedYear && d.IsValid()
}

// month reads a month's name, which may have the word for month after it, as in
// "دی ماه".
func (r *reader) month() (int, bool) {
	month, ok := r.name(words().months)
	r.any(" ")
	if r.literal("ماه") {
		r.any(" ")
	}

	return month, ok
}

// name reads one of the names, and returns its position from 1. It returns 0 when
// languages have the same text for different positions, and the default language
// doesn't decide.
func (r *reader) name(names []name) (int, bool) {
	if r.rest == "" || r.rest[0] >= '0' && r.rest[0] <= '9' {
		return 0, false
	}

	for i, found := range names {
		if !strings.HasPrefix(r.rest, found.text) {
			continue
		}
		r.rest = r.rest[len(found.text):]
		position, ours := found.position, 0
		for _, same := range names[i:] {
			if same.text != found.text {
				break
			}
			if same.position != found.position {
				position = 0
			}
			if same.locale == settings().Locale {
				if ours != 0 && ours != same.position {
					return 0, true
				}
				ours = same.position
			}
		}
		if ours != 0 {
			position = ours
		}

		return position, true
	}

	return 0, false
}
