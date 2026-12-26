package jalali

import (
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
//	Y o y  year: 1405, 1405, 05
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
//	B      Swatch Internet Time: 000 to 999
//	I      1 while daylight saving time applies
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
	local := t.local()
	days := floorDiv64(local, 86400)

	return (&writer{
		moment: t,
		timed:  true,
		date:   fromUnixDays(int(days)),
		clock:  int(local - days*86400),
	}).format(locale, layout, words)
}

// A writer formats a date and its time of day.
type writer struct {
	date Date
	// clock is the seconds since midnight.
	clock int
	// moment is what a DateTime is, as timed says. A date without a time doesn't
	// have one.
	moment DateTime
	timed  bool

	locale   Locale
	messages *Messages
	words    bool
	// number is a number that waits for the letter after it, because an S makes
	// it an ordinal when numbers are in words.
	number string
	out    []byte
}

func (w *writer) time() time.Time {
	if !w.timed {
		return w.date.StartOfDay().t
	}

	return w.moment.t
}

func (w *writer) format(locale Locale, layout string, words bool) string {
	w.locale, w.messages, w.words = locale, locale.messages(), words
	var buffer [64]byte
	w.out = buffer[:0]
	w.layout(layout)
	w.flush()

	return string(w.out)
}

func (w *writer) layout(layout string) {
	for i := 0; i < len(layout); i++ {
		char := layout[i]
		switch {
		case char == '\\' && i+1 < len(layout):
			i++
			w.flush()
			w.out = append(w.out, layout[i])
		case char == '%' && i+1 < len(layout) && layout[i+1] == '%':
			i++
			w.flush()
			w.out = append(w.out, '%')
		case char == '%' && i+1 < len(layout) && directives[layout[i+1]] != "":
			i++
			w.layout(directives[layout[i]])
		case char == 'S':
			// In words, the number before S becomes an ordinal instead.
			if w.number != "" {
				w.out = append(w.out, ordinalWords(w.number, w.locale)...)
				w.number = ""
			} else {
				w.out = append(w.out, w.messages.ordinalSuffix(w.locale, w.date.Day)...)
			}
		case w.words && isNumeric(char):
			w.flush()
			start := len(w.out)
			w.letter(char)
			n, _ := strconv.ParseInt(string(w.out[start:]), 10, 64)
			w.out = w.out[:start]
			w.number = NumberToWords(n, w.locale)
		default:
			w.flush()
			w.letter(char)
		}
	}
}

// flush writes the number that no S follows.
func (w *writer) flush() {
	if w.number != "" {
		w.out = append(w.out, w.number...)
		w.number = ""
	}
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

func (w *writer) letter(letter byte) {
	d, m := w.date, w.messages
	hour, minute, second := w.clock/3600, w.clock/60%60, w.clock%60
	switch letter {
	case 'Y', 'o':
		w.pad(d.Year, 4)
	case 'y':
		w.pad(floorMod(d.Year, 100), 2)
	case 'm':
		w.pad(d.Month, 2)
	case 'n':
		w.pad(d.Month, 1)
	case 'F':
		w.text(m.Months[floorMod(d.Month-1, 12)])
	case 'M':
		w.text(firstRunes(m.Months[floorMod(d.Month-1, 12)], 3))
	case 'd':
		w.pad(d.Day, 2)
	case 'j':
		w.pad(d.Day, 1)
	case 'l':
		w.text(m.Weekdays[d.Weekday()])
	case 'D':
		w.text(m.ShortWeekdays[d.Weekday()])
	case 'w':
		w.pad(int(d.Weekday()), 1)
	case 'N':
		w.pad(int(d.Weekday())+1, 1)
	case 'z':
		w.pad(d.DayOfYear(), 1)
	case 'W':
		w.pad(d.WeekOfYear(), 1)
	case 't':
		w.pad(d.DaysInMonth(), 1)
	case 'L':
		w.flag(d.IsLeapYear())
	case 'q':
		w.pad(d.Quarter(), 1)
	case 'Q':
		w.text(m.Seasons[floorMod(d.Quarter()-1, 4)])
	case 'H':
		w.pad(hour, 2)
	case 'G':
		w.pad(hour, 1)
	case 'h':
		w.pad((hour+11)%12+1, 2)
	case 'g':
		w.pad((hour+11)%12+1, 1)
	case 'i':
		w.pad(minute, 2)
	case 's':
		w.pad(second, 2)
	case 'v':
		w.pad(w.nanosecond()/1e6, 3)
	case 'u':
		w.pad(w.nanosecond()/1e3, 6)
	case 'a':
		if hour >= 12 {
			w.text(m.PM)
		} else {
			w.text(m.AM)
		}
	case 'A':
		if hour >= 12 {
			w.text(m.PostMeridiem)
		} else {
			w.text(m.AnteMeridiem)
		}
	case 'B':
		utc := w.time().UTC().Add(time.Hour)
		w.pad((utc.Hour()*3600+utc.Minute()*60+utc.Second())*10/864, 3)
	case 'e':
		w.text(w.time().Location().String())
	case 'T':
		w.out = w.time().AppendFormat(w.out, "MST")
	case 'I':
		w.flag(w.time().IsDST())
	case 'P':
		w.offset(":")
	case 'O':
		w.offset("")
	case 'Z':
		w.out = strconv.AppendInt(w.out, w.seconds(), 10)
	case 'U':
		w.out = strconv.AppendInt(w.out, w.time().Unix(), 10)
	case 'c':
		w.letters("Y-m-d")
		w.text("T")
		w.letters("H:i:sP")
	case 'r':
		w.letters("D")
		w.text("، ")
		w.letters("j F Y H:i:s P")
	default:
		w.out = append(w.out, letter)
	}
}

// letters writes the letters of a layout that has only letters and punctuation.
func (w *writer) letters(layout string) {
	for i := range len(layout) {
		w.letter(layout[i])
	}
}

func (w *writer) text(text string) {
	w.out = append(w.out, text...)
}

func (w *writer) flag(set bool) {
	if set {
		w.text("1")
	} else {
		w.text("0")
	}
}

// pad writes a number with zeros before it up to a width.
func (w *writer) pad(n, width int) {
	digits := 1
	for rest := n / 10; rest != 0; rest /= 10 {
		digits++
	}
	for ; digits < width; digits++ {
		w.out = append(w.out, '0')
	}
	w.out = strconv.AppendInt(w.out, int64(n), 10)
}

func (w *writer) nanosecond() int {
	if !w.timed {
		return 0
	}

	return w.moment.Nanosecond()
}

// seconds returns the offset from UTC. That of a date without a time makes its
// midnight the start of the day, even when the clock skips midnight.
func (w *writer) seconds() int64 {
	if w.timed {
		_, offset := w.moment.t.Zone()
		return int64(offset)
	}

	return w.date.utc().Unix() - w.time().Unix()
}

// offset writes the offset from UTC. Those of the past, such as Tehran's before
// 1314, also had seconds.
func (w *writer) offset(separator string) {
	offset, sign := int(w.seconds()), "+"
	if offset < 0 {
		offset, sign = -offset, "-"
	}
	w.text(sign)
	w.pad(offset/3600, 2)
	w.text(separator)
	w.pad(offset/60%60, 2)
	if offset%60 != 0 {
		w.text(separator)
		w.pad(offset%60, 2)
	}
}

func firstRunes(text string, n int) string {
	for i := range text {
		if n == 0 {
			return text[:i]
		}
		n--
	}

	return text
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
	tokens := make([]token, 0, len(layout))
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
			start := i
			for i+1 < len(layout) && layout[i+1] != '\\' && layout[i+1] != '%' && strings.IndexByte(layoutLetters, layout[i+1]) < 0 {
				i++
			}
			literal(layout[start : i+1])
		}
	}

	return tokens
}
