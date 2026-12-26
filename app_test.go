package jalali_test

import (
	"context"
	"net/url"
	"os"
	"strings"
	"testing"
	"testing/fstest"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/lang"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/routing"
	"go.laravel.com/schema"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	jalali "github.com/m-negahi/laravel-jalali"
	"github.com/m-negahi/laravel-jalali/jrule"
)

type Booking struct {
	model.Model

	ID        int64            `json:"id"`
	StartsOn  jalali.Date      `json:"starts_on"`
	EndsOn    *jalali.Date     `json:"ends_on"`
	PaidAt    jalali.DateTime  `json:"paid_at"`
	SentAt    *jalali.DateTime `json:"sent_at"`
	CreatedAt time.Time        `json:"created_at"`
	UpdatedAt time.Time        `json:"updated_at"`
}

// Raw reads the same rows with Laravel's own types.
type Raw struct {
	model.Model

	ID       int64
	StartsOn date.Date
	PaidAt   time.Time
}

func (Raw) TableName() string { return "bookings" }

type storeBooking struct {
	StartsOn jalali.Date     `json:"starts_on"`
	EndsOn   *jalali.Date    `json:"ends_on"`
	PaidAt   jalali.DateTime `json:"paid_at"`
}

func (f *storeBooking) Rules() validation.Rules {
	return validation.For(f,
		jrule.Field(&f.StartsOn, rule.Required, jrule.TodayOrAfter),
		jrule.Field(&f.EndsOn, jrule.AfterOrEqual(&f.StartsOn)),
		jrule.Field(&f.PaidAt, rule.Required),
	)
}

func options() laravel.Options {
	return laravel.Options{
		Packages: []laravel.Package{jalali.New()},
		Drivers:  []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Views: fstest.MapFS{"booking.html": {Data: []byte(
			`{{jdate .StartsOn}}|{{jdate "Y/m/d H:i" .CreatedAt}}|{{jago .CreatedAt}}|{{jwords "jS F" .StartsOn}}|{{jdate .EndsOn}}|{{jdate .StartsOn | jdigits}}`)}},
		Migrations: []db.Migration{{Name: "2026_01_01_000000_create_bookings_table", Run: func(ctx context.Context) error {
			return schema.Create(ctx, "bookings", func(table *schema.Blueprint) {
				table.ID()
				table.Date("starts_on")
				table.Date("ends_on").Nullable()
				table.Timestamp("paid_at")
				table.Timestamp("sent_at").Nullable()
				table.Timestamps()
			})
		}}},
		Routes: laravel.Routes{API: func(route *routing.Router, _ *config.Config) {
			route.Post("/bookings", func(r *web.Request) *web.Response {
				form, err := r.Validate[storeBooking]()
				if err != nil {
					return web.Fail(err)
				}
				b := Booking{StartsOn: form.StartsOn, EndsOn: form.EndsOn, PaidAt: form.PaidAt}
				if err := model.Create(r, &b); err != nil {
					return web.Fail(err)
				}
				return web.JSON(b)
			})
			route.Get("/bookings/{id}", func(r *web.Request) *web.Response {
				b, err := model.Find[Booking](r, r.PathValue("id"))
				if err != nil {
					return web.Fail(err)
				}
				return web.View("booking", b)
			})
		}},
	}
}

// eachDatabase runs test on SQLite, and on the databases in
// JALALI_TEST_POSTGRES_URL and JALALI_TEST_MYSQL_URL when they are set.
func eachDatabase(t *testing.T, test func(t *testing.T, client *laraveltest.Client)) {
	t.Helper()

	for name, url := range map[string]string{
		"sqlite":   "sqlite://:memory:",
		"postgres": os.Getenv("JALALI_TEST_POSTGRES_URL"),
		"mysql":    os.Getenv("JALALI_TEST_MYSQL_URL"),
	} {
		t.Run(name, func(t *testing.T) {
			if url == "" {
				t.Skip("no database URL is set")
			}
			test(t, laraveltest.New(t, options(), laraveltest.RefreshDatabase,
				laraveltest.Env(map[string]string{"DATABASE_URL": url, "APP_LOCALE": "fa"})))
		})
	}
}

func TestModelsKeepGregorianColumns(t *testing.T) {
	eachDatabase(t, func(t *testing.T, client *laraveltest.Client) {
		ctx := client.Context()
		ends := jalali.D(1405, 12, 29)
		sent := at(t, "1405-10-05 01:15:30")
		b := Booking{StartsOn: jalali.D(1405, 10, 5), EndsOn: &ends, PaidAt: at(t, "1405-10-05 00:30"), SentAt: &sent}
		if err := model.Create(ctx, &b); err != nil {
			t.Fatal(err)
		}
		if err := model.Create(ctx, &Booking{StartsOn: jalali.D(1405, 11, 1), PaidAt: at(t, "1405-11-01 00:00")}); err != nil {
			t.Fatal(err)
		}

		raw := client.Find[Raw](b.ID)
		equal(t, raw.StartsOn, date.Date{Year: 2026, Month: 12, Day: 26})
		equal(t, raw.PaidAt.UTC().Format(time.DateTime), "2026-12-25 21:00:00")

		read := client.Find[Booking](b.ID)
		equal(t, read.StartsOn, b.StartsOn)
		equal(t, *read.EndsOn, ends)
		equal(t, read.PaidAt.String(), "1405-10-05 00:30:00")
		equal(t, read.SentAt.String(), "1405-10-05 01:15:30")
		equal(t, read.StartsOn.Format("l j F Y"), "شنبه 5 دی 1405")

		second := client.Find[Booking](b.ID + 1)
		if second.EndsOn != nil || second.SentAt != nil {
			t.Errorf("NULL columns read as %v and %v", second.EndsOn, second.SentAt)
		}

		// Changing a date saves it.
		read.StartsOn = read.StartsOn.AddMonths(1)
		read.EndsOn = nil
		if err := model.Save(ctx, &read); err != nil {
			t.Fatal(err)
		}
		client.AssertDatabaseHas("bookings", db.Values{"id": b.ID, "starts_on": jalali.D(1405, 11, 5), "ends_on": nil})

		count := func(q *model.Builder[Booking]) int {
			t.Helper()
			rows, err := q.Get(ctx)
			if err != nil {
				t.Fatal(err)
			}
			return len(rows)
		}
		dey, bahman := jalali.MonthPeriod(1405, 10), jalali.MonthPeriod(1405, 11)
		equal(t, count(model.Query[Booking]().Scope(jalali.Within[Booking]("paid_at", dey))), 1)
		equal(t, count(model.Query[Booking]().Scope(jalali.Within[Booking]("paid_at", bahman))), 1)
		equal(t, count(model.Query[Booking]().Scope(jalali.Within[Booking]("starts_on", dey))), 0)
		equal(t, count(model.Query[Booking]().Scope(jalali.Within[Booking]("starts_on", bahman))), 2)
		equal(t, count(model.Query[Booking]().Where("starts_on", ">", jalali.D(1405, 11, 1))), 1)
		equal(t, count(model.Query[Booking]().Where("paid_at", "=", at(t, "1405-10-05 00:30"))), 1)
		equal(t, count(model.Query[Booking]().Where("paid_at", "<=", at(t, "1405-10-05 00:29:59"))), 0)
	})
}

func TestModelsAcrossTheEndOfALeapYear(t *testing.T) {
	eachDatabase(t, func(t *testing.T, client *laraveltest.Client) {
		ctx := client.Context()
		for _, moment := range []string{
			"1402-12-29 23:59:59", "1403-01-01 00:00:00",
			"1403-12-29 12:00:00", "1403-12-30 00:00:00", "1403-12-30 23:59:59", "1404-01-01 00:00:00",
			"1404-12-29 23:59:59", "1405-01-01 00:00:00", "1408-12-30 12:00:00",
		} {
			b := Booking{StartsOn: at(t, moment).Date(), PaidAt: at(t, moment)}
			if err := model.Create(ctx, &b); err != nil {
				t.Fatal(err)
			}
			read := client.Find[Booking](b.ID)
			equal(t, read.StartsOn, at(t, moment).Date())
			equal(t, read.PaidAt.String(), moment)
		}

		for name, test := range map[string]struct {
			period jalali.Period
			rows   int
		}{
			"1402":        {jalali.YearPeriod(1402), 1},
			"1403":        {jalali.YearPeriod(1403), 4},
			"1404":        {jalali.YearPeriod(1404), 2},
			"Esfand 1403": {jalali.MonthPeriod(1403, 12), 3},
			"Winter 1403": {jalali.QuarterPeriod(1403, 4), 3},
			"30 Esfand":   {jalali.DayPeriod(jalali.D(1403, 12, 30)), 2},
			"Esfand 1408": {jalali.MonthPeriod(1408, 12), 1},
		} {
			for column, scope := range map[string]func(*model.Builder[Booking]) *model.Builder[Booking]{
				"paid_at":   jalali.Within[Booking]("paid_at", test.period),
				"starts_on": jalali.Within[Booking]("starts_on", test.period),
			} {
				rows, err := model.Query[Booking]().Scope(scope).Get(ctx)
				if err != nil {
					t.Fatal(err)
				}
				if len(rows) != test.rows {
					t.Errorf("%s has %d rows by %s, want %d", name, len(rows), column, test.rows)
				}
			}
		}
	})
}

func TestCountByMonth(t *testing.T) {
	eachDatabase(t, func(t *testing.T, client *laraveltest.Client) {
		ctx := client.Context()
		for _, moment := range []string{
			"1402-12-29 23:59:59", "1403-01-01 00:00:00", "1403-01-31 23:59:59", "1403-02-01 00:00:00",
			"1403-07-30 23:59:59", "1403-12-30 23:59:59", "1404-01-01 00:00:00",
		} {
			day := at(t, moment).Date()
			if err := model.Create(ctx, &Booking{StartsOn: day, EndsOn: &day, PaidAt: at(t, moment)}); err != nil {
				t.Fatal(err)
			}
		}

		check := func(q *model.Builder[Booking], column string, year int, want [12]int) {
			t.Helper()
			got, err := jalali.CountByMonth(ctx, q, column, year)
			if err != nil {
				t.Fatal(err)
			}
			equal(t, got, want)
		}
		want := [12]int{2, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1}
		for _, column := range []string{"paid_at", "starts_on", "ends_on", "bookings.paid_at"} {
			check(model.Query[Booking]().Latest("id"), column, 1403, want)
		}
		check(model.Query[Booking]().Where("paid_at", "<", at(t, "1403-02-01 00:00")), "paid_at", 1403, [12]int{2})
		check(model.Query[Booking](), "paid_at", 1410, [12]int{})

		raw, err := jalali.CountByMonth(ctx, model.Query[Raw](), "starts_on", 1403)
		if err != nil {
			t.Fatal(err)
		}
		equal(t, raw, want)
	})
}

func TestARequestStoresAndShowsJalaliDates(t *testing.T) {
	eachDatabase(t, func(t *testing.T, client *laraveltest.Client) {
		client.TravelTo(at(t, "1405-10-01 12:00").Time())

		res := client.Post("/api/bookings", url.Values{"starts_on": {"۱۴۰۵/۱۰/۰۵"}, "ends_on": {""}, "paid_at": {"1405/10/01 14:30"}}).AssertSuccessful()
		if !strings.Contains(res.Body, `"starts_on":"1405-10-05","ends_on":null,"paid_at":"1405-10-01 14:30:00"`) {
			t.Error(res.Body)
		}

		client.PostJSON("/api/bookings", map[string]any{"starts_on": "1404-12-30", "paid_at": "2026-12-26 10:00"}).
			AssertJSONPath("errors.starts_on.0", "starts on یک تاریخ شمسی معتبر نیست.").
			AssertJSONPath("errors.paid_at.0", "paid at یک تاریخ و زمان شمسی معتبر نیست.")
		client.PostJSON("/api/bookings", map[string]any{"starts_on": "1405-09-30", "ends_on": "1405-09-29", "paid_at": "1405-10-01"}).
			AssertJSONPath("errors.starts_on.0", "starts on باید امروز یا بعد از آن باشد.").
			AssertJSONPath("errors.ends_on.0", "ends on باید برابر با starts on یا بعد از آن باشد.")
		client.AssertDatabaseCount("bookings", 1)
	})
}

func TestViewFunctions(t *testing.T) {
	client := laraveltest.New(t, options(), laraveltest.RefreshDatabase, laraveltest.Env(map[string]string{"DATABASE_URL": "sqlite://:memory:"}))
	client.TravelTo(at(t, "1405-10-05 14:30").Time())
	b := Booking{StartsOn: jalali.D(1405, 10, 5), PaidAt: at(t, "1405-10-05 00:30")}
	if err := model.Create(client.Context(), &b); err != nil {
		t.Fatal(err)
	}

	client.Travel(3 * time.Hour)
	equal(t, client.Get("/api/bookings/1").AssertOK().Body, "5 دی 1405|1405/10/05 14:30|3 ساعت قبل|پنجم دی||۵ دی ۱۴۰۵")
}

func TestTheClockFollowsTimeTravel(t *testing.T) {
	client := laraveltest.New(t, options())
	client.TravelTo(at(t, "1405-01-01 00:10").Time())
	ctx := client.Context()

	equal(t, jalali.Now(ctx).String(), "1405-01-01 00:10:00")
	equal(t, jalali.Today(ctx), jalali.D(1405, 1, 1))
	equal(t, jalali.D(1404, 12, 29).IsYesterday(ctx), true)
	equal(t, jalali.D(1404, 1, 1).IsCurrentMonth(ctx), false)
	equal(t, jalali.D(1406, 1, 8).IsNextWeek(ctx), false)
	equal(t, jalali.D(1370, 1, 2).Age(ctx), 34)
	equal(t, jalali.D(1370, 1, 1).Age(ctx), 35)
	equal(t, jalali.D(1370, 1, 1).IsBirthday(jalali.Today(ctx)), true)
	equal(t, jalali.D(1404, 12, 28).ForHumans(ctx), "2 روز قبل")
	equal(t, jalali.D(1405, 1, 1).ForHumans(ctx), "امروز")
	equal(t, at(t, "1405-01-01 00:15").ForHumans(ctx), "5 دقیقه بعد")
	english := lang.WithLocale(ctx, "en-GB")
	equal(t, at(t, "1404-12-29 23:10").ForHumansIn(english, jalali.LocaleOf(english)), "1 hour ago")
	equal(t, jalali.LocaleOf(lang.WithLocale(ctx, "de")), jalali.Persian)
}

func TestSettingsComeFromTheEnvironment(t *testing.T) {
	t.Cleanup(func() { _ = jalali.Configure(jalali.Config{}) })

	laraveltest.New(t, options(), laraveltest.Env(map[string]string{
		"JALALI_TIMEZONE": "Asia/Kabul", "JALALI_LOCALE": "fa-AF", "JALALI_DATE_FORMAT": "Y/m/d", "JALALI_DATETIME_FORMAT": "Y/m/d H:i",
	}))
	kabul := jalali.From(time.Date(2026, 12, 25, 21, 0, 0, 0, time.UTC))
	equal(t, kabul.String(), "1405/10/05 01:30")
	equal(t, kabul.Format("j F"), "5 جدی")

	env := options()
	env.Env = config.NewEnv(map[string]string{"JALALI_TIMEZONE": "Tehran"})
	if _, err := laravel.New(env); err == nil || !strings.Contains(err.Error(), "JALALI_TIMEZONE") {
		t.Errorf("a wrong time zone gives %v", err)
	}
}
