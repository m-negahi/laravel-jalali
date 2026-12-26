package jalali

import (
	"cmp"
	"fmt"
	"maps"
	"slices"
	"strings"
	"sync/atomic"
	"time"
	_ "time/tzdata" // Asia/Tehran loads on servers without a zoneinfo database.

	"go.laravel.com/config"
)

// Config is the package's settings, which every date in the process shares.
type Config struct {
	// Timezone is the time zone that dates are shown and read in.
	// JALALI_TIMEZONE sets it, and it is Asia/Tehran unless set.
	Timezone string
	// Locale is the language that dates are written in. JALALI_LOCALE sets it,
	// and it is fa unless set.
	Locale Locale
	// DateFormat and DateTimeFormat are the layouts that String and JSON use.
	// JALALI_DATE_FORMAT and JALALI_DATETIME_FORMAT set them, and they are
	// "Y-m-d" and "Y-m-d H:i:s" unless set.
	DateFormat     string
	DateTimeFormat string
	// Weekend are the days off. They are Thursday and Friday unless set.
	Weekend []Weekday
	// Holidays changes the official holidays that the package includes: a name
	// adds a day off, and "" removes one. [SetHolidays] changes them later.
	Holidays map[Date]string
	// HolidaysFile is a JSON file with such changes, which JALALI_HOLIDAYS sets:
	// {"1406-02-05": "Company anniversary", "1406-01-14": null}. A day in
	// Holidays wins over the same day in the file.
	HolidaysFile string

	location *time.Location
}

// The formats that Config has unless set, which the parsers read by themselves.
const (
	usualDateFormat     = "Y-m-d"
	usualDateTimeFormat = "Y-m-d H:i:s"
)

func defaults() Config {
	return Config{
		Timezone:       "Asia/Tehran",
		Locale:         Persian,
		DateFormat:     usualDateFormat,
		DateTimeFormat: usualDateTimeFormat,
		Weekend:        []Weekday{Thursday, Friday},
	}
}

var current atomic.Pointer[Config]

func init() {
	if err := Configure(Config{}); err != nil {
		panic(err)
	}
}

func settings() *Config {
	return current.Load()
}

// Configure changes the settings of a program that doesn't install the package
// with [New]. An empty field keeps its default. Call it once, while the program
// starts.
func Configure(cfg Config) error {
	base := defaults()
	cfg.Timezone = cmp.Or(cfg.Timezone, base.Timezone)
	cfg.Locale = cmp.Or(cfg.Locale, base.Locale)
	cfg.DateFormat = cmp.Or(cfg.DateFormat, base.DateFormat)
	cfg.DateTimeFormat = cmp.Or(cfg.DateTimeFormat, base.DateTimeFormat)
	if cfg.Weekend == nil {
		cfg.Weekend = base.Weekend
	}
	cfg.Weekend = slices.Clone(cfg.Weekend)

	location, err := time.LoadLocation(cfg.Timezone)
	if err != nil {
		return fmt.Errorf("jalali: JALALI_TIMEZONE is %q, which isn't a time zone such as Asia/Tehran", cfg.Timezone)
	}
	cfg.location = location
	if !cfg.Locale.known() {
		return fmt.Errorf("jalali: JALALI_LOCALE is %q, which isn't a language that the package has: add it with jalali.RegisterLocale, or use one of fa, en, fa_AF, ar, az, haz, ku, and ps", cfg.Locale)
	}

	holidays := map[Date]string{}
	if cfg.HolidaysFile != "" {
		changes, err := readHolidays(cfg.HolidaysFile)
		if err != nil {
			return err
		}
		maps.Copy(holidays, changes)
	}
	maps.Copy(holidays, cfg.Holidays)
	if err := SetHolidays(holidays); err != nil {
		return err
	}
	current.Store(&cfg)

	return nil
}

func fromEnv(env *config.Env) Config {
	base := defaults()

	return Config{
		Timezone:       env.String("JALALI_TIMEZONE", base.Timezone),
		Locale:         Locale(strings.ReplaceAll(env.String("JALALI_LOCALE", string(base.Locale)), "-", "_")),
		DateFormat:     env.String("JALALI_DATE_FORMAT", base.DateFormat),
		DateTimeFormat: env.String("JALALI_DATETIME_FORMAT", base.DateTimeFormat),
		Weekend:        base.Weekend,
		HolidaysFile:   env.String("JALALI_HOLIDAYS", ""),
	}
}
