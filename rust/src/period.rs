use laravel::db::{Condition, IntoExpr};

use crate::{JalaliDate, JalaliDateTime};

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
        self.to.add_days(1).start_of_day()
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
            months.push(Self::new(from, from.end_of_month().min(self.to)));
            from = from.start_of_month().add_months(1);
        }

        months
    }

    /// Returns the condition that a timestamp column is in the period:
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
    /// For a `DATE` column, use [`within_dates`](Self::within_dates).
    pub fn within(self, column: impl IntoExpr) -> Condition {
        let column = column.into_expr();

        column.clone().ge(self.start().timestamp()) & column.lt(self.until().timestamp())
    }

    /// Returns the condition that a `DATE` column, such as a birthday, is in the period.
    pub fn within_dates(self, column: impl IntoExpr) -> Condition {
        let column = column.into_expr();

        column.clone().ge(self.from.gregorian()) & column.le(self.to.gregorian())
    }
}
