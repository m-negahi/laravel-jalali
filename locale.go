package jalali

import (
	"context"
	_ "embed"
	"encoding/json"
	"strconv"
	"strings"
	"sync"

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

var locales = struct {
	sync.RWMutex
	all map[Locale]*Messages
}{all: func() map[Locale]*Messages {
	var all map[Locale]*Messages
	if err := json.Unmarshal(localesJSON, &all); err != nil {
		panic(err)
	}

	return all
}()}

// RegisterLocale adds a language, or replaces the words of one the package
// includes. Call it while the application starts.
func RegisterLocale(locale Locale, messages Messages) {
	locales.Lock()
	defer locales.Unlock()

	locales.all[locale] = &messages
}

// Messages returns the language's words, to change some of them and pass them
// to [RegisterLocale]. A language the package doesn't have returns Persian's.
func (l Locale) Messages() Messages {
	return *l.messages()
}

func (l Locale) messages() *Messages {
	locales.RLock()
	defer locales.RUnlock()

	if messages, ok := locales.all[l]; ok {
		return messages
	}

	return locales.all[Persian]
}

func (l Locale) known() bool {
	locales.RLock()
	defer locales.RUnlock()

	return locales.all[l] != nil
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
