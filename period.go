package jalali

import "go.laravel.com/model"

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

// Within returns a scope that keeps the models whose timestamp column is in the
// period:
//
//	orders, err := model.Query[models.Order]().
//		Scope(jalali.Within[models.Order]("created_at", jalali.MonthPeriod(1405, 7))).
//		Get(r)
//
// For a DATE column, use [WithinDates].
func Within[M any](column string, p Period) func(*model.Builder[M]) *model.Builder[M] {
	return func(q *model.Builder[M]) *model.Builder[M] {
		return q.Where(column, ">=", p.Start().Time()).Where(column, "<", p.Until().Time())
	}
}

// WithinDates is [Within] for a DATE column, such as a birthday.
func WithinDates[M any](column string, p Period) func(*model.Builder[M]) *model.Builder[M] {
	return func(q *model.Builder[M]) *model.Builder[M] {
		return q.Where(column, ">=", p.From).Where(column, "<=", p.To)
	}
}
