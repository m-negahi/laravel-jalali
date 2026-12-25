package jalali

import (
	"cmp"
	"fmt"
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

	location *time.Location
}

func defaults() Config {
	return Config{
		Timezone:       "Asia/Tehran",
		Locale:         Persian,
		DateFormat:     "Y-m-d",
		DateTimeFormat: "Y-m-d H:i:s",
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
	}
}
