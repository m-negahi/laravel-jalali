package jalali

import (
	"fmt"
	"strconv"
	"strings"
	"time"
)

// Format formats t with a layout in the default language. Layouts use the
// letters of PHP's date function, as Laravel's PHP packages do:
//
//	t.Format("Y/m/d H:i")  // 1405/10/05 14:30
//	t.Format("l j F Y")    // شنبه 5 دی 1405
//	t.Format("Y-m-d")      // 1405-10-05
//
// The letters are:
//
//	Y y    year: 1405, 05
//	m n    month: 01 to 12, 1 to 12
//	F M    month's name: فروردین, فرو
//	d j    day: 01 to 31, 1 to 31
//	S      the suffix of an ordinal: م
//	l D    weekday's name: شنبه, ش
//	w N    weekday: 0 to 6, 1 to 7, from Saturday
//	z W    day of the year from 1, week of the year
//	t L    days in the month, 1 in a leap year
//	Q q    season's name and number
//	H G    hour: 00 to 23, 0 to 23
//	h g    hour: 01 to 12, 1 to 12
//	i s    minute and second: 00 to 59
//	v u    milliseconds and microseconds
//	A a    قبل از ظهر, ق ظ
//	e T    time zone's name and abbreviation
//	P O Z  offset from UTC: +03:30, +0330, 12600
//	c      1405-10-05T14:30:00+03:30
//	r      ش، 5 دی 1405 14:30:00 +03:30
//	U      seconds since 1 January 1970 UTC
//
// Any other character stands for itself. Write a backslash before a letter to
// show the letter. A layout may also use strftime's directives, such as
// "%d %B %Y".
func (t DateTime) Format(layout string) string {
	return t.FormatIn(settings().Locale, layout)
}

// FormatIn is [DateTime.Format] in another language, such as [English] or the
// request's own, [LocaleOf].
func (t DateTime) FormatIn(locale Locale, layout string) string {
	return t.format(locale, layout, false)
}

// FormatWord formats t with its numbers in words, so "l jS F Y" returns
// "شنبه پنجم دی یک هزار و چهارصد و پنج".
func (t DateTime) FormatWord(layout string) string {
	return t.FormatWordIn(settings().Locale, layout)
}

// FormatWordIn is [DateTime.FormatWord] in another language.
func (t DateTime) FormatWordIn(locale Locale, layout string) string {
	return t.format(locale, layout, true)
}

// FormatGregorian formats t in the Gregorian calendar with a layout of the
// standard library, such as [time.RFC3339].
func (t DateTime) FormatGregorian(layout string) string {
	return t.t.Format(layout)
}

func (t DateTime) format(locale Locale, layout string, words bool) string {
	d := t.Date()
	messages := locale.messages()
	tokens := parseLayout(layout)

	var b strings.Builder
	for i, token := range tokens {
		if token.letter == 0 {
			b.WriteString(token.text)
			continue
		}
		if token.letter == 'S' {
			// In words, the number before S already is an ordinal.
			if !words || i == 0 || !isNumeric(tokens[i-1].letter) {
				b.WriteString(messages.ordinalSuffix(locale, d.Day))
			}
			continue
		}
		text := t.letter(token.letter, d, messages, locale)
		if words && isNumeric(token.letter) {
			n, _ := strconv.ParseInt(text, 10, 64)
			text = NumberToWords(n, locale)
			if i+1 < len(tokens) && tokens[i+1].letter == 'S' {
				text = ordinalWords(text, locale)
			}
		}
		b.WriteString(text)
	}

	return b.String()
}

func isNumeric(letter byte) bool {
	return letter != 0 && strings.IndexByte("YyomndjwNzWtLqHGhgisvuBUIZ", letter) >= 0
}

func (m *Messages) ordinalSuffix(locale Locale, day int) string {
	if locale == English && day/10 != 1 {
		switch day % 10 {
		case 1:
			return "st"
		case 2:
			return "nd"
		case 3:
			return "rd"
		}
	}

	return m.OrdinalSuffix
}

func (t DateTime) letter(letter byte, d Date, m *Messages, locale Locale) string {
	afternoon := t.Hour() >= 12
	switch letter {
	case 'Y', 'o':
		return strconv.Itoa(d.Year)
	case 'y':
		return pad(floorMod(d.Year, 100), 2)
	case 'm':
		return pad(d.Month, 2)
	case 'n':
		return strconv.Itoa(d.Month)
	case 'F':
		return m.Months[floorMod(d.Month-1, 12)]
	case 'M':
		return string(firstRunes(m.Months[floorMod(d.Month-1, 12)], 3))
	case 'd':
		return pad(d.Day, 2)
	case 'j':
		return strconv.Itoa(d.Day)
	case 'l':
		return d.Weekday().In(locale)
	case 'D':
		return m.ShortWeekdays[d.Weekday()]
	case 'w':
		return strconv.Itoa(int(d.Weekday()))
	case 'N':
		return strconv.Itoa(int(d.Weekday()) + 1)
	case 'z':
		return strconv.Itoa(d.DayOfYear())
	case 'W':
		return strconv.Itoa(d.WeekOfYear())
	case 't':
		return strconv.Itoa(d.DaysInMonth())
	case 'L':
		if d.IsLeapYear() {
			return "1"
		}
		return "0"
	case 'q':
		return strconv.Itoa(d.Quarter())
	case 'Q':
		return m.Seasons[floorMod(d.Quarter()-1, 4)]
	case 'H':
		return pad(t.Hour(), 2)
	case 'G':
		return strconv.Itoa(t.Hour())
	case 'h':
		return pad((t.Hour()+11)%12+1, 2)
	case 'g':
		return strconv.Itoa((t.Hour()+11)%12 + 1)
	case 'i':
		return pad(t.Minute(), 2)
	case 's':
		return pad(t.Second(), 2)
	case 'v':
		return pad(t.Nanosecond()/1e6, 3)
	case 'u':
		return pad(t.Nanosecond()/1e3, 6)
	case 'a':
		if afternoon {
			return m.PM
		}
		return m.AM
	case 'A':
		if afternoon {
			return m.PostMeridiem
		}
		return m.AnteMeridiem
	case 'B':
		utc := t.t.UTC().Add(time.Hour)
		return pad((utc.Hour()*3600+utc.Minute()*60+utc.Second())*10/864, 3)
	case 'e':
		return t.Location().String()
	case 'T':
		return t.t.Format("MST")
	case 'I':
		if t.t.IsDST() {
			return "1"
		}
		return "0"
	case 'P':
		return t.t.Format("-07:00")
	case 'O':
		return t.t.Format("-0700")
	case 'Z':
		_, offset := t.t.Zone()
		return strconv.Itoa(offset)
	case 'U':
		return strconv.FormatInt(t.Unix(), 10)
	case 'c':
		return fmt.Sprintf("%04d-%02d-%02dT%s", d.Year, d.Month, d.Day, t.t.Format("15:04:05-07:00"))
	case 'r':
		return m.ShortWeekdays[d.Weekday()] + "، " + strconv.Itoa(d.Day) + " " + m.Months[floorMod(d.Month-1, 12)] +
			" " + strconv.Itoa(d.Year) + " " + t.t.Format("15:04:05 -07:00")
	}

	return string(letter)
}

func pad(n, width int) string {
	return fmt.Sprintf("%0*d", width, n)
}

func firstRunes(text string, n int) []rune {
	runes := []rune(text)

	return runes[:min(n, len(runes))]
}

// layoutLetters are the letters that stand for a part of a date.
const layoutLetters = "YyomnFMdjSlDwNzWtLQqHGhgisvuAaBeTIPOZcrU"

// directives are strftime's, as layouts.
var directives = map[byte]string{
	'a': "D", 'A': "l", 'd': "d", 'e': "j", 'j': "z", 'u': "N", 'w': "w",
	'U': "W", 'V': "W", 'W': "W", 'b': "M", 'B': "F", 'h': "M", 'm': "m",
	'g': "y", 'G': "Y", 'y': "y", 'Y': "Y",
	'H': "H", 'I': "h", 'k': "G", 'l': "g", 'M': "i", 'p': "A", 'P': "a", 'S': "s",
	'r': "h:i:s A", 'R': "H:i", 'T': "H:i:s", 'X': "H:i:s", 'z': "O", 'Z': "T",
	'c': "D j M H:i:s", 'D': "d/m/y", 'F': "Y-m-d", 's': "U", 'x': "d/m/y",
	'q': "q", 'Q': "Q", 'n': "\n", 't': "\t",
}

// A token is a letter of a layout, or text that stands for itself.
type token struct {
	letter byte
	text   string
}

func parseLayout(layout string) []token {
	var tokens []token
	literal := func(text string) {
		if last := len(tokens) - 1; last >= 0 && tokens[last].letter == 0 {
			tokens[last].text += text
			return
		}
		tokens = append(tokens, token{text: text})
	}

	for i := 0; i < len(layout); i++ {
		char := layout[i]
		switch {
		case char == '\\' && i+1 < len(layout):
			i++
			literal(layout[i : i+1])
		case char == '%' && i+1 < len(layout) && layout[i+1] == '%':
			i++
			literal("%")
		case char == '%' && i+1 < len(layout) && directives[layout[i+1]] != "":
			i++
			for _, t := range parseLayout(directives[layout[i]]) {
				if t.letter == 0 {
					literal(t.text)
				} else {
					tokens = append(tokens, t)
				}
			}
		case strings.IndexByte(layoutLetters, char) >= 0:
			tokens = append(tokens, token{letter: char})
		default:
			literal(layout[i : i+1])
		}
	}

	return tokens
}
