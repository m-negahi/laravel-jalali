package jalali

import (
	"context"
	"embed"
	"fmt"
	"html/template"
	"io/fs"
	"reflect"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/date"
)

// Package installs the Jalali calendar in a Laravel application. List [New] in
// laravel.Options.Packages.
type Package struct {
	configure []func(cfg *Config)
}

// New returns the package. Each configure function changes the settings that
// the package read from the environment.
func New(configure ...func(cfg *Config)) *Package {
	return &Package{configure: configure}
}

//go:embed lang/*.json
var translations embed.FS

// Register implements [laravel.Package]. It reads the settings, translates the
// validation messages, and adds the view functions jdate, jago, jwords, and
// jdigits.
func (p *Package) Register(app *laravel.Registrar) error {
	cfg := fromEnv(app.Env())
	for _, change := range p.configure {
		change(&cfg)
	}
	if err := Configure(cfg); err != nil {
		return err
	}

	files, err := fs.Sub(translations, "lang")
	if err != nil {
		return err
	}
	app.Translations(files)
	app.ViewFuncs(ViewFuncs)

	return nil
}

// ViewFuncs returns the functions that views may call:
//
//	{{jdate .CreatedAt}}                 5 دی 1405
//	{{jdate "Y/m/d H:i" .CreatedAt}}     1405/10/05 14:30
//	{{jago .CreatedAt}}                  3 دقیقه قبل
//	{{jwords "l jS F Y" .CreatedAt}}     شنبه پنجم دی یک هزار و چهارصد و پنج
//	{{jdate .CreatedAt | jdigits}}       ۵ دی ۱۴۰۵
//
// Each takes a time.Time, a date.Date, a [DateTime], a [Date], or a pointer to
// one, and shows nothing for a nil pointer or a zero value.
func ViewFuncs(ctx context.Context) template.FuncMap {
	return template.FuncMap{
		"jdate": func(args ...any) (string, error) {
			return viewDate("jdate", "j F Y", DateTime.Format, args)
		},
		"jwords": func(args ...any) (string, error) {
			return viewDate("jwords", "l jS F Y", DateTime.FormatWord, args)
		},
		"jago": func(value any) (string, error) {
			t, day, ok, err := viewTime(value)
			if err != nil || !ok {
				return "", err
			}
			if day {
				return t.Date().ForHumans(ctx), nil
			}
			return t.ForHumans(ctx), nil
		},
		"jdigits": func(value any) string { return ToPersianDigits(fmt.Sprint(value)) },
	}
}

func viewDate(name, layout string, format func(DateTime, string) string, args []any) (string, error) {
	if len(args) == 0 || len(args) > 2 {
		return "", fmt.Errorf("%s takes a date after an optional layout, as in {{%[1]s \"Y/m/d\" .CreatedAt}}, but has %d arguments", name, len(args))
	}
	if len(args) == 2 {
		text, ok := args[0].(string)
		if !ok {
			return "", fmt.Errorf("the layout must be a string, such as \"Y/m/d\", not %T", args[0])
		}
		layout = text
	}
	t, _, ok, err := viewTime(args[len(args)-1])
	if err != nil || !ok {
		return "", err
	}

	return format(t, layout), nil
}

// viewTime returns the moment that a view's value holds, whether it is a date
// without a time, and false for a nil or zero value.
func viewTime(value any) (t DateTime, day, ok bool, err error) {
	if v := reflect.ValueOf(value); v.Kind() == reflect.Pointer {
		if v.IsNil() {
			return DateTime{}, false, false, nil
		}
		value = v.Elem().Interface()
	}

	switch value := value.(type) {
	case nil:
		return DateTime{}, false, false, nil
	case time.Time:
		return From(value), false, !value.IsZero(), nil
	case DateTime:
		return value, false, !value.IsZero(), nil
	case Date:
		return value.StartOfDay(), true, !value.IsZero(), nil
	case date.Date:
		return FromDate(value).StartOfDay(), true, !value.IsZero(), nil
	}

	return DateTime{}, false, false, fmt.Errorf("a time.Time, date.Date, jalali.DateTime, or jalali.Date is needed, not %T", value)
}
