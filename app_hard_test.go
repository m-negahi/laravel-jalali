package jalali_test

import (
	"context"
	"encoding/json"
	"net/url"
	"os"
	"slices"
	"strings"
	"testing"
	"testing/fstest"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/date"
	"go.laravel.com/db"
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

// Shop has a timestamp named day, and Invoice a DATE named day.
type Shop struct {
	model.Model

	ID       int64           `json:"id"`
	Name     string          `json:"name"`
	Day      jalali.DateTime `json:"day"`
	Invoices []Invoice       `json:"invoices,omitzero" model:"has_many"`

	LastPaid *jalali.DateTime `json:"last_paid" model:"max=invoices.paid_at"`
	FirstDay *jalali.Date     `json:"first_day" model:"min=invoices.day"`
}

type Invoice struct {
	model.Model

	ID        int64            `json:"id"`
	ShopID    *int64           `json:"shop_id"`
	Day       jalali.Date      `json:"day"`
	Until     *jalali.Date     `json:"until"`
	PaidAt    jalali.DateTime  `json:"paid_at"`
	SeenAt    *jalali.DateTime `json:"seen_at"`
	CreatedAt time.Time        `json:"created_at"`
	UpdatedAt time.Time        `json:"updated_at"`
	Shop      *Shop            `json:"shop,omitzero" model:"belongs_to"`
}

type NativeInvoice struct {
	model.Model

	ID     int64
	Day    date.Date
	PaidAt time.Time
	SeenAt *time.Time

	CreatedAt time.Time
	UpdatedAt time.Time
}

func (NativeInvoice) TableName() string { return "invoices" }

func hardOptions(routes func(route *routing.Router)) laravel.Options {
	o := options()
	o.Views = fstest.MapFS{}
	o.Migrations = []db.Migration{{Name: "2026_01_01_000000_create_invoices_table", Run: func(ctx context.Context) error {
		if err := schema.Create(ctx, "shops", func(table *schema.Blueprint) {
			table.ID()
			table.String("name")
			table.Timestamp("day")
		}); err != nil {
			return err
		}
		return schema.Create(ctx, "invoices", func(table *schema.Blueprint) {
			table.ID()
			table.BigInteger("shop_id").Nullable()
			table.Date("day")
			table.Date("until").Nullable()
			table.Timestamp("paid_at")
			table.TimestampTZ("seen_at").Nullable()
			table.Timestamps()
		})
	}}}
	o.Routes = laravel.Routes{API: func(route *routing.Router, _ *config.Config) {
		if routes != nil {
			routes(route)
		}
	}}
	return o
}

// databases are the URLs that each hard test runs on. An empty one is skipped.
func databases() map[string]string {
	return map[string]string{
		"sqlite":   "sqlite://:memory:",
		"postgres": os.Getenv("JALALI_TEST_POSTGRES_URL"),
		"mysql":    os.Getenv("JALALI_TEST_MYSQL_URL"),
	}
}

// ownDatabase returns the URL with another database's name. Laravel migrates each
// test database once, and app_test.go has other migrations.
func ownDatabase(t *testing.T, address string) string {
	t.Helper()

	u, err := url.Parse(address)
	if err != nil {
		t.Fatal(err)
	}
	if u.Scheme != "sqlite" {
		u.Path += "_hard"
	}

	return u.String()
}

func eachHardDatabase(t *testing.T, routes func(*routing.Router), test func(t *testing.T, client *laraveltest.Client)) {
	t.Helper()

	for name, address := range databases() {
		t.Run(name, func(t *testing.T) {
			if address == "" {
				t.Skip("no database URL is set")
			}
			test(t, laraveltest.New(t, hardOptions(routes), laraveltest.RefreshDatabase,
				laraveltest.Env(map[string]string{"DATABASE_URL": ownDatabase(t, address), "APP_LOCALE": "en"})))
		})
	}
}

// createInvoices stores one invoice for each moment, all of one shop, whose own
// day is 01:00 on 1 Farvardin 1405. It returns their IDs, which don't start at 1
// on a database that an earlier test used.
func createInvoices(t *testing.T, client *laraveltest.Client, moments ...string) []int64 {
	t.Helper()

	shop := Shop{Name: "a", Day: at(t, "1405-01-01 01:00")}
	if err := model.Create(client.Context(), &shop); err != nil {
		t.Fatal(err)
	}
	until := jalali.D(1405, 2, 1)
	var ids []int64
	for _, moment := range moments {
		m := at(t, moment)
		invoice := Invoice{ShopID: &shop.ID, Day: m.Date(), Until: &until, PaidAt: m, SeenAt: &m}
		if err := model.Create(client.Context(), &invoice); err != nil {
			t.Fatal(err)
		}
		ids = append(ids, invoice.ID)
	}

	return ids
}

// edges are the first and last moments of months of 1405, and one on each side
// of the year.
var edges = []string{
	"1404-12-29 23:59:59.999999", "1405-01-01 00:00", "1405-01-31 23:59:59.999999",
	"1405-02-01 00:00", "1405-12-29 23:59:59.999999", "1406-01-01 00:00",
}

func joinShops() *model.Builder[Invoice] {
	return model.Query[Invoice]().Join("shops", "shops.id", "=", "invoices.shop_id")
}

func countInvoices(t *testing.T, client *laraveltest.Client, q *model.Builder[Invoice]) int {
	t.Helper()
	rows, err := q.Get(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	return len(rows)
}

func TestHardQueriesAtTheEdgesOfAPeriod(t *testing.T) {
	eachHardDatabase(t, nil, func(t *testing.T, client *laraveltest.Client) {
		ids := createInvoices(t, client, edges...)
		first, last := ids[0], ids[len(ids)-1]
		farvardin := jalali.MonthPeriod(1405, 1)
		for i, moment := range edges {
			read := client.Find[Invoice](ids[i])
			equal(t, read.PaidAt.Equal(at(t, moment)) && read.SeenAt.Equal(at(t, moment)), true)
			equal(t, read.Day, at(t, moment).Date())
		}

		for name, test := range map[string]struct {
			query *model.Builder[Invoice]
			rows  int
		}{
			"timestamp":   {model.Query[Invoice]().Scope(jalali.Within[Invoice]("paid_at", farvardin)), 2},
			"timestamptz": {model.Query[Invoice]().Scope(jalali.Within[Invoice]("seen_at", farvardin)), 2},
			"date":        {model.Query[Invoice]().Scope(jalali.Within[Invoice]("day", farvardin)), 2},
			"joined date": {joinShops().Scope(jalali.Within[Invoice]("day", farvardin)), 2},
			"last day":    {model.Query[Invoice]().Scope(jalali.Within[Invoice]("paid_at", jalali.DayPeriod(jalali.D(1405, 1, 31)))), 1},
			"empty":       {model.Query[Invoice]().Scope(jalali.Within[Invoice]("paid_at", jalali.YearPeriod(1410))), 0},
			"after or":    {model.Query[Invoice]().Where("id", "=", first).OrWhere("id", "=", last).Scope(jalali.Within[Invoice]("paid_at", farvardin)), 0},
			"before or":   {model.Query[Invoice]().Scope(jalali.Within[Invoice]("paid_at", farvardin)).OrWhere("id", "=", last), 3},
			"or group":    {model.Query[Invoice]().Where("id", "=", last).OrWhereGroup(jalali.Within[Invoice]("paid_at", farvardin)), 3},
			"in":          {model.Query[Invoice]().WhereIn("day", []jalali.Date{jalali.D(1405, 1, 1), jalali.D(1300, 1, 1)}), 1},
			"between":     {model.Query[Invoice]().WhereBetween("day", jalali.D(1405, 1, 1), jalali.D(1405, 1, 31)), 2},
		} {
			if got := countInvoices(t, client, test.query); got != test.rows {
				t.Errorf("%s has %d rows, want %d", name, got, test.rows)
			}
		}

		counts, err := jalali.CountByMonth(client.Context(), model.Query[Invoice]().With("shop").OrderBy("day"), "paid_at", 1405)
		if err != nil {
			t.Fatal(err)
		}
		equal(t, counts, [12]int{0: 2, 1: 1, 11: 1})
	})
}

func TestHardMonthsInOtherTimeZones(t *testing.T) {
	t.Cleanup(func() { _ = jalali.Configure(jalali.Config{}) })
	eachHardDatabase(t, nil, func(t *testing.T, client *laraveltest.Client) {
		// Clocks in Tehran moved at midnight on 2 Farvardin until 1401.
		var last int64
		for i, zone := range []string{"Asia/Tehran", "UTC", "America/New_York"} {
			if err := jalali.Configure(jalali.Config{Timezone: zone}); err != nil {
				t.Fatal(err)
			}
			year := 1399 + i
			newest := last
			for _, month := range jalali.YearPeriod(year).Months() {
				for _, moment := range []jalali.DateTime{month.Start(), month.Until().Add(-time.Microsecond)} {
					invoice := Invoice{Day: moment.Date(), PaidAt: moment}
					if err := model.Create(client.Context(), &invoice); err != nil {
						t.Fatal(err)
					}
					newest = invoice.ID
				}
			}
			for _, column := range []string{"day", "paid_at"} {
				q := model.Query[Invoice]().Where("id", ">", last)
				got, err := jalali.CountByMonth(client.Context(), q, column, year)
				if err != nil {
					t.Fatal(err)
				}
				if got != [12]int{2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2} {
					t.Errorf("the months of %d by %s in %s have %v", year, column, zone, got)
				}
			}
			last = newest
		}
	})
}

func TestHardAggregatesAndRelations(t *testing.T) {
	eachHardDatabase(t, nil, func(t *testing.T, client *laraveltest.Client) {
		ctx := client.Context()
		createInvoices(t, client, edges...)

		last, err := model.Query[Invoice]().Max[jalali.DateTime](ctx, "paid_at")
		if err != nil {
			t.Fatal(err)
		}
		equal(t, last.String(), "1406-01-01 00:00:00")
		none, err := model.Query[Invoice]().Where("id", "=", 99).Max[*jalali.Date](ctx, "day")
		if none != nil || err != nil {
			t.Errorf("the largest of no rows is %v, %v", none, err)
		}
		days, err := model.Query[Invoice]().OrderByDesc("day").Limit(2).Pluck[jalali.Date](ctx, "day")
		if err != nil || !slices.Equal(days, []jalali.Date{jalali.D(1406, 1, 1), jalali.D(1405, 12, 29)}) {
			t.Errorf("the last days are %v, %v", days, err)
		}
		raw, err := db.Table("invoices").SelectRaw("max(until) as last_day, min(paid_at) as first_paid").Get[struct {
			LastDay   *jalali.Date
			FirstPaid jalali.DateTime
		}](ctx)
		if err != nil {
			t.Fatal(err)
		}
		equal(t, *raw[0].LastDay, jalali.D(1405, 2, 1))
		equal(t, raw[0].FirstPaid.String(), "1404-12-29 23:59:59")

		shops, err := model.Query[Shop]().With("invoices").WithMax("invoices", "paid_at").WithMin("invoices", "day").Get(ctx)
		if err != nil {
			t.Fatal(err)
		}
		equal(t, shops[0].LastPaid.String(), "1406-01-01 00:00:00")
		equal(t, *shops[0].FirstDay, jalali.D(1404, 12, 29))
		text, err := json.Marshal(shops)
		if err != nil {
			t.Fatal(err)
		}
		var back []Shop
		if err := json.Unmarshal(text, &back); err != nil {
			t.Fatal(err)
		}
		equal(t, back[0].Invoices[1].Day, shops[0].Invoices[1].Day)
		equal(t, back[0].Invoices[1].PaidAt.Equal(shops[0].Invoices[1].PaidAt), true)
	})
}

func TestHardCountByMonthAfterAJoin(t *testing.T) {
	eachHardDatabase(t, nil, func(t *testing.T, client *laraveltest.Client) {
		createInvoices(t, client, edges...)
		for _, column := range []string{"day", "invoices.day"} {
			got, err := jalali.CountByMonth(client.Context(), joinShops(), column, 1405)
			if err != nil {
				t.Errorf("%s: %.120s", column, err)
				continue
			}
			equal(t, got, [12]int{0: 2, 1: 1, 11: 1})
		}
	})
}

// Within says that a column of a joined table is a timestamp, also when the
// model has a DATE column of the same name.
func TestHardWithinAJoinedColumnOfTheSameName(t *testing.T) {
	eachHardDatabase(t, nil, func(t *testing.T, client *laraveltest.Client) {
		createInvoices(t, client, edges...)
		equal(t, countInvoices(t, client, joinShops().Scope(jalali.Within[Invoice]("shops.day", jalali.MonthPeriod(1405, 1)))), len(edges))
	})
}

func TestHardCountByMonthOfDistinctAndUnitedRows(t *testing.T) {
	eachHardDatabase(t, nil, func(t *testing.T, client *laraveltest.Client) {
		ctx := client.Context()
		ids := createInvoices(t, client, edges...)
		last := ids[len(ids)-1]

		distinct := model.Query[Invoice]().Distinct()
		total, err := distinct.Count(ctx)
		if err != nil {
			t.Fatal(err)
		}
		equal(t, total, len(edges))
		got, err := jalali.CountByMonth(ctx, distinct, "until", 1405)
		if err != nil {
			t.Fatal(err)
		}
		equal(t, got, [12]int{1: total})

		united := model.Query[Invoice]().Where("id", "=", last).Union(model.Query[Invoice]().Where("id", "<", last))
		got, err = jalali.CountByMonth(ctx, united, "paid_at", 1405)
		if err != nil {
			t.Fatal(err)
		}
		equal(t, got, [12]int{0: 2, 1: 1, 11: 1})
	})
}

func TestHardTheSameMomentIsNoChange(t *testing.T) {
	eachHardDatabase(t, nil, func(t *testing.T, client *laraveltest.Client) {
		client.TravelTo(at(t, "1405-10-05 14:00").Time())
		ids := createInvoices(t, client, "1405-10-05 01:30")
		client.Travel(time.Hour)

		invoice := client.Find[Invoice](ids[0])
		before := invoice.UpdatedAt
		if err := model.Update(client.Context(), &invoice, db.Values{"paid_at": at(t, "1405-10-05 01:30")}); err != nil {
			t.Fatal(err)
		}
		equal(t, invoice.UpdatedAt.Equal(before), true)
	})
}

type typedForm struct {
	Day    jalali.Date      `json:"day"`
	End    *jalali.Date     `json:"end"`
	At     jalali.DateTime  `json:"at"`
	Past   *jalali.DateTime `json:"past"`
	Strict *jalali.DateTime `json:"strict"`
	Later  *jalali.DateTime `json:"later"`
	Fixed  *jalali.DateTime `json:"fixed"`
}

func (f *typedForm) Rules() validation.Rules {
	return validation.For(f,
		jrule.Field(&f.Day, rule.Required, jrule.TodayOrAfter),
		jrule.Field(&f.End, jrule.AfterOrEqual(&f.Day)),
		jrule.Field(&f.At, rule.Required),
		jrule.Field(&f.Past, jrule.Past),
		jrule.Field(&f.Strict, jrule.DateTime),
		jrule.Field(&f.Later, jrule.AfterOrEqual(&f.At)),
		jrule.Field(&f.Fixed, jrule.Equal(jalali.D(1405, 10, 5).At(9, 0, 0))),
	)
}

type textForm struct {
	D     string `json:"d"`
	DT    string `json:"dt"`
	Birth string `json:"birth"`
	After string `json:"after"`
	Other string `json:"other"`
	Range string `json:"range"`
}

func (f *textForm) Rules() validation.Rules {
	return validation.For(f,
		jrule.Field(&f.D, jrule.Date),
		jrule.Field(&f.DT, jrule.DateTime),
		jrule.Field(&f.Birth, jrule.Format("d/m/Y"), jrule.MinAge(18).Layout("d/m/Y")),
		jrule.Field(&f.After, jrule.After(&f.D)),
		jrule.Field(&f.Other, jrule.NotEqual(&f.D)),
		jrule.Field(&f.Range, jrule.Between("1405/01/01", "1405/12/29")),
	)
}

type nestedItem struct {
	From jalali.Date  `json:"from"`
	To   *jalali.Date `json:"to"`
}

func (f *nestedItem) Rules() validation.Rules {
	return validation.For(f, jrule.Field(&f.From, rule.Required), jrule.Field(&f.To, jrule.AfterOrEqual(&f.From)))
}

type nestedForm struct {
	Items []nestedItem  `json:"items"`
	Days  []jalali.Date `json:"days"`
}

func (f *nestedForm) Rules() validation.Rules {
	return validation.For(f, jrule.Field(&f.Days, rule.Each(rule.Required, jrule.TodayOrAfter)))
}

type patchForm struct {
	Day validation.Sometimes[jalali.Date] `json:"day"`
}

func (f *patchForm) Rules() validation.Rules {
	return validation.For(f, jrule.Field(&f.Day, rule.Required, jrule.TodayOrAfter))
}

type uniqueForm struct {
	Day    jalali.Date     `json:"day"`
	PaidAt jalali.DateTime `json:"paid_at"`
	Seen   *jalali.Date    `json:"seen"`
}

func (f *uniqueForm) Rules() validation.Rules {
	return validation.For(f, jrule.Field(&f.Day, model.Unique[Invoice]()), jrule.Field(&f.PaidAt, model.Unique[Invoice]()), jrule.Field(&f.Seen, model.Exists[Invoice]("day")))
}

func accept[T any](r *web.Request) *web.Response {
	form, err := r.Validate[T]()
	if err != nil {
		return web.Fail(err)
	}
	return web.JSON(form)
}

type birthForm struct {
	AtLeast *jalali.Date `json:"at_least"`
	AtMost  *jalali.Date `json:"at_most"`
}

func (f *birthForm) Rules() validation.Rules {
	return validation.For(f, jrule.Field(&f.AtLeast, jrule.MinAge(18)), jrule.Field(&f.AtMost, jrule.MaxAge(18)))
}

type listQuery struct {
	Until jalali.Date `json:"until"`
}

func (f *listQuery) Rules() validation.Rules {
	return validation.For(f, jrule.Field(&f.Until, jrule.TodayOrAfter))
}

func formRoutes(route *routing.Router) {
	route.Post("/typed", accept[typedForm])
	route.Post("/text", accept[textForm])
	route.Post("/nested", accept[nestedForm])
	route.Post("/patch", accept[patchForm])
	route.Post("/birth", accept[birthForm])
	route.Post("/unique", accept[uniqueForm])
	route.Get("/list", func(r *web.Request) *web.Response {
		query := listQuery{Until: jalali.D(1405, 12, 1)}
		if err := r.QueryInto(&query); err != nil {
			return web.Fail(err)
		}
		return web.JSON(query)
	})
	route.Get("/cursor/{by}", func(r *web.Request) *web.Response {
		page, err := model.Query[Invoice]().OrderBy(r.PathValue("by")).OrderBy("id").CursorPaginate(r, r.Page(2))
		if err != nil {
			return web.Fail(err)
		}
		return web.JSON(page)
	})
}

// rejected returns the fields that the response has errors for, sorted.
func rejected(t *testing.T, body string) string {
	t.Helper()
	var answer struct {
		Errors map[string][]string `json:"errors"`
	}
	if err := json.Unmarshal([]byte(body), &answer); err != nil {
		t.Fatal(err)
	}
	var fields []string
	for field := range answer.Errors {
		fields = append(fields, field)
	}
	slices.Sort(fields)

	return strings.Join(fields, " ")
}

// hardRequests are the requests that rust/tests/app_hard.rs sends too, with the
// fields that each must have errors for, on 5 Dey 1405 at 14:00.
var hardRequests = [][3]string{
	{"typed", `{}`, "at day"},
	{"typed", `{"day":null,"at":"  "}`, "at day"},
	{"typed", `{"day":14051005,"at":{"a":1}}`, "at day"},
	{"typed", `{"day":["1405-10-05"],"at":false}`, "at day"},
	{"typed", `{"day":" ۱۴۰۵/۱۰/۰۵ ","at":"٠٥ دي ١٤٠٥ ١٤:٣٠"}`, ""},
	{"typed", `{"day":"1404-12-30","at":"1405-10-05 24:00"}`, "at day"},
	{"typed", `{"day":"2026-12-26","at":"2026-12-26T10:00:00Z"}`, "at day"},
	{"typed", `{"day":"1405-10-05 10:00","at":"1405-10-05"}`, "day"},
	{"typed", `{"day":"1405-10-05","at":"1405-10-05 10:00","end":""}`, ""},
	{"typed", `{"day":"1405-10-05","at":"1405-10-05 10:00","end":"1405-10-05"}`, ""},
	{"typed", `{"day":"1405-10-05","at":"1405-10-05 10:00","end":"1405-10-04"}`, "end"},
	{"typed", `{"day":"bad","at":"1405-10-05 10:00","end":"1405-10-06"}`, "day end"},
	{"typed", `{"day":"1405-10-05","at":"1405-10-04T22:00:00Z","later":"1405-10-05 01:30:00.5"}`, ""},
	{"typed", `{"day":"1405-10-05","at":"1405-10-05 10:00","later":"1405-10-05 09:59:59"}`, "later"},
	{"text", `{}`, ""},
	{"text", `{"d":"1405/10/05 10:00","dt":"1405/10/05","birth":"06/10/1387"}`, "birth d dt"},
	{"text", `{"d":"1405/10/05","dt":"1405/10/05 10:00","birth":"۰۵/۱۰/۱۳۸۷"}`, ""},
	{"text", `{"d":123,"dt":["x"],"birth":"1387/10/05"}`, "birth d dt"},
	{"text", `{"d":"1405/10/05","after":"1405/10/05"}`, "after"},
	{"text", `{"d":"1405/10/05","after":"1405/10/06"}`, ""},
	{"text", `{"range":"1405/12/29 23:59"}`, ""},
	{"text", `{"range":"1406/01/01"}`, "range"},
	{"nested", `{"items":[{"from":"1405-10-05","to":"1405-10-04"},{"from":"1405-10-05","to":"1405-10-05"},{"from":"1404-12-30"}],"days":["1405-10-05","1405-10-04","x",null]}`, "days.1 days.2 days.3 items.0.to items.2.from"},
	{"patch", `{}`, ""},
	{"patch", `{"day":null}`, "day"},
	{"patch", `{"day":"1405-10-04"}`, "day"},
	{"patch", `{"day":"1405-10-05"}`, ""},
}

func TestHardRequests(t *testing.T) {
	client := laraveltest.New(t, hardOptions(formRoutes))
	client.TravelTo(at(t, "1405-10-05 14:00").Time())
	for _, request := range hardRequests {
		res := client.PostJSON("/api/"+request[0], json.RawMessage(request[1]))
		if got := rejected(t, res.Body); got != request[2] {
			t.Errorf("%s %s has errors for %q, want %q", request[0], request[1], got, request[2])
		}
	}
}

func TestHardAgesOfSomeoneBornOnALeapDay(t *testing.T) {
	client := laraveltest.New(t, hardOptions(formRoutes))
	for today, want := range map[string]string{
		"1405-12-28": "at_least", "1405-12-29": "", "1406-12-28": "", "1406-12-29": "at_most",
	} {
		client.TravelTo(at(t, today+" 00:00").Time())
		res := client.PostJSON("/api/birth", map[string]string{"at_least": "1387-12-30", "at_most": "1387-12-30"})
		if got := rejected(t, res.Body); got != want {
			t.Errorf("on %s the errors are for %q, want %q", today, got, want)
		}
	}
}

func TestHardDatabaseRulesAndPages(t *testing.T) {
	eachHardDatabase(t, formRoutes, func(t *testing.T, client *laraveltest.Client) {
		ids := createInvoices(t, client, "1405-10-05 10:00", "1405-10-06 00:00", "1405-10-06 00:00:00.5")
		equal(t, rejected(t, client.PostJSON("/api/unique", map[string]string{"day": "1405-10-05", "paid_at": "1405-10-05 10:00", "seen": "1405-10-07"}).Body), "day paid_at seen")
		equal(t, rejected(t, client.PostJSON("/api/unique", map[string]string{"day": "1405-10-07", "paid_at": "1405-10-05 10:01", "seen": "1405-10-05"}).Body), "")

		for _, by := range []string{"day", "paid_at"} {
			var page struct {
				Data []Invoice `json:"data"`
				Next string    `json:"next_page_url"`
			}
			if err := json.Unmarshal([]byte(client.Get("/api/cursor/"+by).Body), &page); err != nil {
				t.Fatal(err)
			}
			equal(t, len(page.Data), 2)
			if err := json.Unmarshal([]byte(client.Get(page.Next).Body), &page); err != nil {
				t.Fatal(err)
			}
			if len(page.Data) != 1 || page.Data[0].ID != ids[2] {
				t.Errorf("the second page by %s is %v", by, page.Data)
			}
		}
	})
}

func TestHardQueryDefaults(t *testing.T) {
	client := laraveltest.New(t, hardOptions(formRoutes))
	client.TravelTo(at(t, "1405-10-05 14:00").Time())
	for query, want := range map[string]string{
		"": "1405-12-01", "?until=": "1405-12-01", "?until=x": "1405-12-01", "?until=1405-01-01": "1405-12-01", "?until=1405-11-01": "1405-11-01",
	} {
		client.Get("/api/list"+query).AssertOK().AssertJSONPath("until", want)
	}
}

// A jalali.Date field reads the format of the settings, and so does a string
// field in Rust.
func TestHardTextFieldsReadTheDefaultFormat(t *testing.T) {
	t.Cleanup(func() { _ = jalali.Configure(jalali.Config{}) })
	client := laraveltest.New(t, hardOptions(formRoutes), laraveltest.Env(map[string]string{
		"JALALI_DATE_FORMAT": "d/m/Y", "JALALI_DATETIME_FORMAT": "d/m/Y H:i:s",
	}))
	client.TravelTo(at(t, "1405-10-05 14:00").Time())
	equal(t, rejected(t, client.PostJSON("/api/typed", json.RawMessage(`{"day":"05/10/1405","at":"05/10/1405 10:00:00"}`)).Body), "")
	equal(t, rejected(t, client.PostJSON("/api/text", json.RawMessage(`{"d":"05/10/1405","dt":"05/10/1405 10:00:00","after":"06/10/1405"}`)).Body), "")
}

func TestHardValidatingAFormWithoutARequest(t *testing.T) {
	client := laraveltest.New(t, hardOptions(nil))
	client.TravelTo(at(t, "1405-10-05 14:00").Time())
	end, fixed := jalali.D(1405, 10, 6), at(t, "1405-10-05 09:00")
	errs, err := validation.Validator{}.Validate(client.Context(), validation.Input{
		Target: &typedForm{Day: jalali.D(1405, 10, 5), End: &end, At: fixed, Fixed: &fixed},
	})
	if len(errs) > 0 || err != nil {
		t.Errorf("a valid form has %v, %v", errs, err)
	}

	// The rules skip a blank field, as Laravel's skip a zero date.Date.
	errs, err = validation.Validator{}.Validate(client.Context(), validation.Input{Target: &listQuery{}})
	if len(errs) > 0 || err != nil {
		t.Errorf("a blank date has %v, %v", errs, err)
	}
}

func TestHardViews(t *testing.T) {
	t.Cleanup(func() { _ = jalali.Configure(jalali.Config{}) })
	var value any
	o := hardOptions(func(route *routing.Router) {
		route.Get("/view", func(*web.Request) *web.Response { return web.View("date", map[string]any{"V": value}) })
	})
	o.Views = fstest.MapFS{"date.html": {Data: []byte(`{{jdate "Y/m/d H:i:s" .V}}|{{jago .V}}`)}}
	client := laraveltest.New(t, o, laraveltest.Env(map[string]string{"JALALI_DATETIME_FORMAT": "Y/m/d H:i"}))
	client.TravelTo(at(t, "1405-10-05 14:30:45").Time())

	moment := at(t, "1405-10-05 14:30:15")
	native := moment.Time()
	const paid = "1405/10/05 14:30:15|30 ثانیه قبل"
	for _, test := range []struct {
		value any
		want  string
	}{
		{moment, paid}, {&moment, paid}, {native, paid}, {native.UTC(), paid}, {&native, paid},
		{moment.Date(), "1405/10/05 00:00:00|امروز"}, {moment.Date().Gregorian(), "1405/10/05 00:00:00|امروز"},
		{nil, "|"}, {(*time.Time)(nil), "|"}, {(*jalali.Date)(nil), "|"}, {jalali.Date{}, "|"}, {time.Time{}, "|"}, {date.Date{}, "|"},
	} {
		value = test.value
		if got := client.Get("/api/view").AssertOK().Body; got != test.want {
			t.Errorf("%T shows %q, want %q", test.value, got, test.want)
		}
	}
}
