use laravel::db::{self, Builder, Condition, Expr, IntoExpr, Value};
use laravel::model::{Column, Model};
use laravel::time::{SignedDuration, Timestamp, civil};

use crate::{JalaliDate, JalaliDateTime, calendar};

/// A run of days, such as a Jalali month, that a query or a report covers. Both days are included.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Period {
    /// The first day.
    pub from: JalaliDate,
    /// The last day.
    pub to: JalaliDate,
}

impl Period {
    /// Returns the days from `from` to `to`.
    #[must_use]
    pub const fn new(from: JalaliDate, to: JalaliDate) -> Self {
        Self { from, to }
    }

    /// Returns one day.
    #[must_use]
    pub const fn day(date: JalaliDate) -> Self {
        Self::new(date, date)
    }

    /// Returns the week, from Saturday to Friday, that `date` is in.
    #[must_use]
    pub const fn week(date: JalaliDate) -> Self {
        Self::new(date.start_of_week(), date.end_of_week())
    }

    /// Returns a month of a year, such as `Period::month(1405, 7)` for Mehr. A month past 12 or
    /// before 1 moves the year.
    #[must_use]
    pub fn month(year: i16, month: i8) -> Self {
        let from = JalaliDate::MIN.with_year(year).add_months(i64::from(month) - 1);

        Self::new(from, from.end_of_month())
    }

    /// Returns a season of a year, from 1 for spring to 4 for winter.
    #[must_use]
    pub fn quarter(year: i16, quarter: i8) -> Self {
        let from = JalaliDate::MIN.with_year(year).add_months(3 * (i64::from(quarter) - 1));

        Self::new(from, from.end_of_quarter())
    }

    /// Returns a whole year.
    #[must_use]
    pub fn year(year: i16) -> Self {
        let from = JalaliDate::MIN.with_year(year);

        Self::new(from, from.end_of_year())
    }

    /// Returns the period's first instant in the default time zone.
    #[must_use]
    pub fn start(self) -> JalaliDateTime {
        self.from.start_of_day()
    }

    /// Returns the first instant after the period in the default time zone.
    #[must_use]
    pub fn until(self) -> JalaliDateTime {
        self.to.end_of_day() + SignedDuration::from_nanos(1)
    }

    /// Returns whether `date` is in the period.
    #[must_use]
    pub fn contains(self, date: JalaliDate) -> bool {
        date >= self.from && date <= self.to
    }

    /// Returns the number of days in the period.
    #[must_use]
    pub const fn days(self) -> i64 {
        self.from.diff_in_days(self.to) + 1
    }

    /// Splits the period at the start of each Jalali month, for a chart or a monthly report. The
    /// first and last parts may be shorter than their months.
    #[must_use]
    pub fn months(self) -> Vec<Self> {
        let mut months = Vec::new();
        let mut from = self.from;
        while from <= self.to {
            let to = from.end_of_month().min(self.to);
            months.push(Self::new(from, to));
            if to == self.to {
                // In the last month of the calendar, a month later is the same day.
                break;
            }
            from = from.start_of_month().add_months(1);
        }

        months
    }

    /// Returns the condition that a column is in the period:
    ///
    /// ```
    /// use laravel::time::Timestamp;
    /// use laravel_jalali::Period;
    ///
    /// #[laravel::model::model]
    /// pub struct Order {
    ///     pub id: i64,
    ///     pub created_at: Timestamp,
    ///     pub updated_at: Timestamp,
    /// }
    ///
    /// async fn sold_in_mehr() -> laravel::Result<Vec<Order>> {
    ///     Order::query()
    ///         .filter(Period::month(1405, 7).within(Order::created_at))
    ///         .get()
    ///         .await
    /// }
    /// ```
    ///
    /// The column's type says how to compare: a [`JalaliDate`] or a [`civil::Date`] is a `DATE`
    /// column, and a [`JalaliDateTime`] or a [`Timestamp`] is a timestamp, whose days start at
    /// midnight in the default time zone. A column by name, such as `col("orders.created_at")`, is
    /// a timestamp too.
    pub fn within(self, column: impl PeriodColumn) -> Condition {
        let (from, until) = (column.first(self), column.end(self));
        let column = column.into_expr();

        column.clone().ge(from) & column.lt(until)
    }
}

/// A column that [`Period::within`] and [`count_by_month`] take: a date or a timestamp of a model,
/// or an [`Expr`] that is a timestamp.
pub trait PeriodColumn: IntoExpr {
    /// The first value in the period.
    #[doc(hidden)]
    fn first(&self, period: Period) -> Value<'static>;
    /// The first value after the period.
    #[doc(hidden)]
    fn end(&self, period: Period) -> Value<'static>;
}

impl PeriodColumn for Expr {
    fn first(&self, period: Period) -> Value<'static> {
        JalaliDateTime::first(period)
    }

    fn end(&self, period: Period) -> Value<'static> {
        JalaliDateTime::end(period)
    }
}

impl<M, T: PeriodValue> PeriodColumn for Column<M, T> {
    fn first(&self, period: Period) -> Value<'static> {
        T::first(period)
    }

    fn end(&self, period: Period) -> Value<'static> {
        T::end(period)
    }
}

/// The type of a [`PeriodColumn`].
#[doc(hidden)]
pub trait PeriodValue {
    fn first(period: Period) -> Value<'static>;
    fn end(period: Period) -> Value<'static>;
}

macro_rules! period_values {
    ($first:expr, $end:expr => $($type:ty),+) => {$(
        impl PeriodValue for $type {
            fn first(period: Period) -> Value<'static> {
                $first(period).into()
            }

            fn end(period: Period) -> Value<'static> {
                $end(period).into()
            }
        }
    )+};
}

period_values!(|period: Period| period.from, |period: Period| period.to.add_days(1) => JalaliDate, civil::Date);
period_values!(Period::start, Period::until => JalaliDateTime, Timestamp);

impl<T: PeriodValue> PeriodValue for Option<T> {
    fn first(period: Period) -> Value<'static> {
        T::first(period)
    }

    fn end(period: Period) -> Value<'static> {
        T::end(period)
    }
}

/// Returns how many of the query's models have the column in each month of a Jalali year, from
/// Farvardin to Esfand, in one query:
///
/// ```
/// # use laravel::time::Timestamp;
/// use laravel_jalali::count_by_month;
///
/// # #[laravel::model::model]
/// # pub struct Order {
/// #     pub id: i64,
/// #     pub created_at: Timestamp,
/// #     pub updated_at: Timestamp,
/// # }
/// async fn sales() -> laravel::Result<[i64; 12]> {
///     count_by_month(Order::query(), Order::created_at, 1405).await
/// }
/// ```
///
/// The column is as in [`Period::within`]. A year outside of the calendar has no models.
///
/// # Errors
///
/// Returns an error when the query fails.
pub async fn count_by_month<M: Model>(
    query: Builder<M>,
    column: impl PeriodColumn + Copy,
    year: i16,
) -> laravel::Result<[i64; 12]> {
    if i64::from(year) < calendar::MIN_YEAR || i64::from(year) >= calendar::MAX_YEAR {
        return Ok([0; 12]);
    }
    let year = Period::year(year);
    let ends: Vec<_> = year.months().into_iter().map(|month| column.end(month)).collect();
    let [e1, e2, e3, e4, e5, e6, e7, e8, e9, e10, e11, _] =
        <[_; 12]>::try_from(ends).expect("a year should have 12 months");
    let dates = query
        .filter(year.within(column))
        .select_column(column.into_expr())
        // Without the key, a distinct query would merge the models of the same moment.
        .select([
            column.into_expr().alias("jalali_at"),
            M::META.key.into_expr().alias("jalali_key"),
        ]);

    let rows: Vec<(i64, i64)> = db::table(db::sub(dates, "jalali_rows"))
        .select([
            db::raw!(
                "case when jalali_at < {e1} then 1 when jalali_at < {e2} then 2 when jalali_at < {e3} then 3 \
                 when jalali_at < {e4} then 4 when jalali_at < {e5} then 5 when jalali_at < {e6} then 6 \
                 when jalali_at < {e7} then 7 when jalali_at < {e8} then 8 when jalali_at < {e9} then 9 \
                 when jalali_at < {e10} then 10 when jalali_at < {e11} then 11 else 12 end"
            )
            .alias("jalali_month"),
            db::raw!("count(*)").alias("total"),
        ])
        .group_by(["jalali_month"])
        .get()
        .await?;

    let mut counts = [0; 12];
    for (month, total) in rows {
        counts[usize::try_from(month - 1).expect("the query should name a month")] = total;
    }

    Ok(counts)
}
