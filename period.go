package jalali

import (
	"context"
	"fmt"
	"reflect"
	"strings"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"
)

// Period is a run of days, such as a Jalali month, that a query or a report
// covers. Both days are included.
type Period struct {
	From Date
	To   Date
}

// DayPeriod is one day.
func DayPeriod(d Date) Period { return Period{d, d} }

// WeekPeriod is the week, from Saturday to Friday, that d is in.
func WeekPeriod(d Date) Period { return Period{d.StartOfWeek(), d.EndOfWeek()} }

// MonthPeriod is a month of a year, such as MonthPeriod(1405, 7) for Mehr. A
// month past 12 or before 1 moves the year.
func MonthPeriod(year, month int) Period {
	d := Date{year, 1, 1}.AddMonths(month - 1)

	return Period{d, d.EndOfMonth()}
}

// QuarterPeriod is a season of a year, from 1 for spring to 4 for winter.
func QuarterPeriod(year, quarter int) Period {
	d := Date{year, 1, 1}.AddMonths(3 * (quarter - 1))

	return Period{d, d.EndOfQuarter()}
}

// YearPeriod is a whole year.
func YearPeriod(year int) Period {
	return Period{Date{year, 1, 1}, Date{year, 1, 1}.EndOfYear()}
}

// Start returns the period's first instant in the default time zone.
func (p Period) Start() DateTime { return p.From.StartOfDay() }

// Until returns the first instant after the period in the default time zone.
func (p Period) Until() DateTime { return p.To.AddDays(1).StartOfDay() }

// Contains reports whether d is in the period.
func (p Period) Contains(d Date) bool { return !d.Before(p.From) && !d.After(p.To) }

// Days returns the number of days in the period.
func (p Period) Days() int { return p.From.DiffInDays(p.To) + 1 }

// Months splits the period at the start of each Jalali month, for a chart or a
// monthly report. The first and last parts may be shorter than their months.
func (p Period) Months() []Period {
	var months []Period
	for from := p.From; !from.After(p.To); from = from.StartOfMonth().AddMonths(1) {
		to := from.EndOfMonth()
		if to.After(p.To) {
			to = p.To
		}
		months = append(months, Period{from, to})
	}

	return months
}

// Within returns a scope that keeps the models whose column is in the period:
//
//	orders, err := model.Query[models.Order]().
//		Scope(jalali.Within[models.Order]("created_at", jalali.MonthPeriod(1405, 7))).
//		Get(r)
//
// The model's field says how to compare: a [Date] or a [date.Date] field is a
// DATE column, and any other is a timestamp, whose days start at midnight in the
// default time zone. A column that isn't in the model, such as one of a joined
// table, is a timestamp too.
func Within[M any](column string, p Period) func(*model.Builder[M]) *model.Builder[M] {
	from, until := bounds[M](column, p)

	return func(q *model.Builder[M]) *model.Builder[M] {
		return q.Where(column, ">=", from).Where(column, "<", until)
	}
}

// CountByMonth returns how many of the query's models have the column in each
// month of a Jalali year, from Farvardin to Esfand, in one query:
//
//	sales, err := jalali.CountByMonth(r, model.Query[models.Order](), "created_at", 1405)
//
// The column is as in [Within].
func CountByMonth[M any](ctx context.Context, q *model.Builder[M], column string, year int) ([12]int, error) {
	var counts [12]int
	var months strings.Builder
	var ends []any
	for i, month := range YearPeriod(year).Months()[:11] {
		_, end := bounds[M](column, month)
		fmt.Fprintf(&months, " when jalali_at < ? then %d", i+1)
		ends = append(ends, end)
	}

	rows, err := db.TableSub(q.Scope(Within[M](column, YearPeriod(year))).Select().Reselect(column+" as jalali_at"), "jalali_rows").
		SelectRaw("case"+months.String()+" else 12 end as jalali_month, count(*) as total", ends...).
		GroupBy("jalali_month").
		Get[struct{ JalaliMonth, Total int }](ctx)
	if err != nil {
		return counts, err
	}
	for _, row := range rows {
		counts[row.JalaliMonth-1] = row.Total
	}

	return counts, nil
}

// bounds returns the period's first value and the first one after it, for the
// type of the model's column.
func bounds[M any](column string, p Period) (from, until any) {
	name := column[strings.LastIndex(column, ".")+1:]
	for _, field := range db.Fields(reflect.TypeFor[M]()) {
		if field.Column != name {
			continue
		}
		t := reflect.TypeFor[M]().FieldByIndex(field.Index).Type
		if t.Kind() == reflect.Pointer {
			t = t.Elem()
		}
		if t == reflect.TypeFor[Date]() || t == reflect.TypeFor[date.Date]() {
			return p.From, p.To.AddDays(1)
		}
	}

	return p.Start().Time(), p.Until().Time()
}
