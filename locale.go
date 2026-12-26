package jalali

import (
	"cmp"
	"context"
	_ "embed"
	"encoding/json"
	"maps"
	"slices"
	"strconv"
	"strings"
	"sync"
	"sync/atomic"

	"go.laravel.com/lang"
)

// Locale is a language that dates are written in.
type Locale string

// The languages the package includes. [RegisterLocale] adds others.
const (
	Persian     Locale = "fa"
	English     Locale = "en"
	Dari        Locale = "fa_AF"
	Arabic      Locale = "ar"
	Azerbaijani Locale = "az"
	Hazaragi    Locale = "haz"
	Kurdish     Locale = "ku"
	Pashto      Locale = "ps"
)

// Messages are the words that a language writes dates with.
type Messages struct {
	// Months are the names from Farvardin to Esfand.
	Months [12]string `json:"months"`
	// Weekdays and ShortWeekdays are the names from Saturday to Friday.
	Weekdays      [7]string `json:"weekdays"`
	ShortWeekdays [7]string `json:"short_weekdays"`
	// Seasons are the names from spring to winter.
	Seasons [4]string `json:"seasons"`
	// Units are second, minute, hour, day, week, month, and year. PluralUnits
	// are the same for a number other than 1, in a language that has them.
	Units       [7]string `json:"units"`
	PluralUnits [7]string `json:"plural_units"`
	// Ago and Later hold a length of time in place of :time.
	Ago   string `json:"ago"`
	Later string `json:"later"`

	Now       string `json:"now"`
	Today     string `json:"today"`
	Tomorrow  string `json:"tomorrow"`
	Yesterday string `json:"yesterday"`

	// AM and PM are the short forms, and AnteMeridiem and PostMeridiem the
	// long ones.
	AM            string `json:"am"`
	PM            string `json:"pm"`
	AnteMeridiem  string `json:"ante_meridiem"`
	PostMeridiem  string `json:"post_meridiem"`
	OrdinalSuffix string `json:"ordinal"`
}

type unit int

const (
	unitSecond unit = iota
	unitMinute
	unitHour
	unitDay
	unitWeek
	unitMonth
	unitYear
)

//go:embed locales.json
var localesJSON []byte

// languages are the words of every language, with the names that a parser looks
// for. RegisterLocale replaces it as a whole, so readers need no lock.
type languages struct {
	messages map[Locale]*Messages

	months, shortMonths, weekdays, shortWeekdays, ordinals, meridiems []name
}

// A name is a normalized name of a month, or of another part of a date.
type name struct {
	text string
	// position is the place among the language's names, from 1.
	position int
	locale   Locale
}

var (
	registered atomic.Pointer[languages]
	// registering lets one RegisterLocale at a time replace the languages.
	registering sync.Mutex
)

func words() *languages {
	if known := registered.Load(); known != nil {
		return known
	}
	var messages map[Locale]*Messages
	if err := json.Unmarshal(localesJSON, &messages); err != nil {
		panic(err)
	}
	registered.CompareAndSwap(nil, newLanguages(messages))

	return registered.Load()
}

func newLanguages(messages map[Locale]*Messages) *languages {
	l := &languages{messages: messages}
	for locale, m := range messages {
		add := func(names *[]name, position int, texts ...string) {
			for _, text := range texts {
				if text = normalize(text); text != "" {
					*names = append(*names, name{text, position, locale})
				}
			}
		}
		for i, month := range m.Months {
			add(&l.months, i+1, month)
			add(&l.shortMonths, i+1, firstRunes(month, 3))
		}
		for i, weekday := range m.Weekdays {
			add(&l.weekdays, i+1, spellings(weekday)...)
			add(&l.shortWeekdays, i+1, m.ShortWeekdays[i])
		}
		add(&l.ordinals, 1, m.OrdinalSuffix, "st", "nd", "rd", "th")
		add(&l.meridiems, 1, m.AM, m.AnteMeridiem, "am")
		add(&l.meridiems, 2, m.PM, m.PostMeridiem, "pm")
	}
	for _, names := range [][]name{l.months, l.shortMonths, l.weekdays, l.shortWeekdays, l.ordinals, l.meridiems} {
		// The longest name first, because one may start with another.
		slices.SortFunc(names, func(a, b name) int {
			return cmp.Or(cmp.Compare(len(b.text), len(a.text)), cmp.Compare(a.text, b.text))
		})
	}

	return l
}

// spellings returns the ways to write a weekday such as پنجشنبه, which people
// write as one word or as two.
func spellings(weekday string) []string {
	joined := strings.ReplaceAll(normalize(weekday), " ", "")
	if number, ok := strings.CutSuffix(joined, "شنبه"); ok && number != "" {
		return []string{joined, number + " شنبه"}
	}

	return []string{weekday}
}

// RegisterLocale adds a language, or replaces the words of one the package
// includes. Call it while the application starts.
func RegisterLocale(locale Locale, messages Messages) {
	registering.Lock()
	defer registering.Unlock()

	all := maps.Clone(words().messages)
	all[locale] = &messages
	registered.Store(newLanguages(all))
}

// Messages returns the language's words, to change some of them and pass them
// to [RegisterLocale]. A language the package doesn't have returns Persian's.
func (l Locale) Messages() Messages {
	return *l.messages()
}

func (l Locale) messages() *Messages {
	all := words().messages
	if messages, ok := all[l]; ok {
		return messages
	}

	return all[Persian]
}

func (l Locale) known() bool {
	return words().messages[l] != nil
}

// LocaleOf returns the language of the request or job that carries ctx, for
// [DateTime.FormatIn] on a site in several languages. When the package doesn't
// have that language, it returns the default one.
func LocaleOf(ctx context.Context) Locale {
	locale := Locale(strings.ReplaceAll(lang.Locale(ctx), "-", "_"))
	if locale.known() {
		return locale
	}
	if language, _, ok := strings.Cut(string(locale), "_"); ok && Locale(language).known() {
		return Locale(language)
	}

	return settings().Locale
}

// relative writes a signed number of units before or after now.
func (m *Messages) relative(n int, u unit) string {
	template := m.Later
	if n < 0 {
		template, n = m.Ago, -n
	}
	name := m.Units[u]
	if n != 1 && m.PluralUnits[u] != "" {
		name = m.PluralUnits[u]
	}

	return strings.ReplaceAll(template, ":time", strconv.Itoa(n)+" "+name)
}
