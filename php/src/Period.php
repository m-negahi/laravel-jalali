<?php

namespace Negahi\Jalali;

use Closure;
use Illuminate\Database\Eloquent\Builder as EloquentBuilder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\Relation;
use Illuminate\Database\Query\Builder;

/** A run of days, such as a Jalali month, that a query or a report covers. Both days are included. */
final class Period
{
    /** The month of a value in a year, by the ends of its first 11 months. */
    private const MONTH = 'case when jalali_at < ? then 1 when jalali_at < ? then 2 when jalali_at < ? then 3'
        .' when jalali_at < ? then 4 when jalali_at < ? then 5 when jalali_at < ? then 6 when jalali_at < ? then 7'
        .' when jalali_at < ? then 8 when jalali_at < ? then 9 when jalali_at < ? then 10 when jalali_at < ? then 11 else 12 end';

    public function __construct(
        public readonly JalaliDate $from,
        public readonly JalaliDate $to,
    ) {}

    public static function day(JalaliDate $date): self
    {
        return new self($date, $date);
    }

    /** The week, from Saturday to Friday, that a date is in. */
    public static function week(JalaliDate $date): self
    {
        return new self($date->startOfWeek(), $date->endOfWeek());
    }

    /** A month of a year, such as month(1405, 7) for Mehr. A month past 12 or before 1 moves the year. */
    public static function month(int $year, int $month): self
    {
        $from = JalaliDate::of($year, 1, 1)->addMonths($month - 1);

        return new self($from, $from->endOfMonth());
    }

    /** A season of a year, from 1 for spring to 4 for winter. */
    public static function quarter(int $year, int $quarter): self
    {
        $from = JalaliDate::of($year, 1, 1)->addMonths(3 * ($quarter - 1));

        return new self($from, $from->endOfQuarter());
    }

    public static function year(int $year): self
    {
        $from = JalaliDate::of($year, 1, 1);

        return new self($from, $from->endOfYear());
    }

    /** The first instant of the period in the package's time zone. */
    public function start(): JalaliDateTime
    {
        return $this->from->startOfDay();
    }

    /** The first instant after the period in the package's time zone. */
    public function until(): JalaliDateTime
    {
        return $this->to->addDays(1)->startOfDay();
    }

    public function contains(JalaliDate $date): bool
    {
        return ! $date->isBefore($this->from) && ! $date->isAfter($this->to);
    }

    /** The number of days. */
    public function days(): int
    {
        return $this->from->diffInDays($this->to) + 1;
    }

    /**
     * Splits the period at the start of each Jalali month, for a chart or a report. The
     * first and last parts may be shorter than their months.
     *
     * @return list<self>
     */
    public function months(): array
    {
        $months = [];
        for ($from = $this->from; ! $from->isAfter($this->to); $from = $to->addDays(1)) {
            $to = $from->endOfMonth();
            if (! $to->isBefore($this->to)) {
                $months[] = new self($from, $this->to);
                break;
            }
            $months[] = new self($from, $to);
        }

        return $months;
    }

    /**
     * The holidays in the period, by their date, such as "1405-01-01".
     *
     * @return array<string, string>
     */
    public function holidays(?string $locale = null): array
    {
        $holidays = [];
        for ($day = $this->from->toDays(), $last = $this->to->toDays(); $day <= $last; $day++) {
            $date = JalaliDate::fromDays($day);
            if (($name = $date->holiday($locale)) !== null) {
                $holidays[$date->format('Y-m-d')] = $name;
            }
        }

        return $holidays;
    }

    /** The number of days that are neither in the weekend nor holidays. */
    public function workingDays(): int
    {
        $days = 0;
        for ($day = $this->from->toDays(), $last = $this->to->toDays(); $day <= $last; $day++) {
            if (JalaliDate::fromDays($day)->isWorkingDay()) {
                $days++;
            }
        }

        return $days;
    }

    /**
     * Keeps a query's rows whose column is in the period:
     *
     *     Order::query()->tap(Period::month(1405, 7)->within('created_at'))->get();
     *
     * It compares the column with two values, so the column's index is used. The model's
     * cast says how: a date is a DATE column, and any other is a timestamp, whose days
     * start at midnight in the package's time zone. For a DATE column that no cast tells,
     * such as in a query without a model, set $date.
     *
     * @return Closure(Builder|EloquentBuilder<covariant Model>|Relation<covariant Model, covariant Model, mixed>): void
     */
    public function within(string $column, ?bool $date = null): Closure
    {
        return function (Builder|EloquentBuilder|Relation $query) use ($column, $date): void {
            [$from, $until] = $this->bounds($date ?? self::isDate($query, $column));
            $query->where($column, '>=', $from)->where($column, '<', $until);
        };
    }

    /**
     * How many of a query's rows have the column in each month of a Jalali year, from 1
     * for Farvardin to 12 for Esfand, in one query. The column is as in within().
     *
     * @param  Builder|EloquentBuilder<covariant Model>|Relation<covariant Model, covariant Model, mixed>  $query
     * @return array<int, int>
     */
    public static function countByMonth(Builder|EloquentBuilder|Relation $query, string $column, int $year, ?bool $date = null): array
    {
        $counts = array_fill(1, 12, 0);
        if ($year < Calendar::MIN_YEAR || $year > Calendar::MAX_YEAR) {
            return $counts;
        }

        $date ??= self::isDate($query, $column);
        $period = self::year($year);
        $rows = $period->rows($query, $column, $date);

        $ends = [];
        foreach (array_slice($period->months(), 0, 11) as $month) {
            $end = $month->bounds($date)[1];
            $ends[] = $end instanceof JalaliDate ? $end->toGregorian() : $end->toDatabase($rows->getGrammar()->getDateFormat());
        }

        $totals = $rows->newQuery()
            ->fromSub($rows, 'jalali_rows')
            ->selectRaw(self::MONTH.' as jalali_month, count(*) as total', $ends)
            ->groupBy('jalali_month')
            ->get();
        foreach ($totals as $row) {
            $counts[(int) $row->jalali_month] = (int) $row->total;
        }

        return $counts;
    }

    /**
     * A query's rows in the period, with the column as jalali_at.
     *
     * @param  Builder|EloquentBuilder<covariant Model>|Relation<covariant Model, covariant Model, mixed>  $query
     */
    private function rows(Builder|EloquentBuilder|Relation $query, string $column, bool $date, bool $whole = false): Builder
    {
        $rows = clone ($query instanceof Relation ? $query->getQuery() : $query);
        if ($rows instanceof EloquentBuilder) {
            $rows = $rows->toBase();
        }

        // The period limits every condition before it, also those with an "or".
        $conditions = $rows->forNestedWhere();
        $conditions->wheres = $rows->wheres;
        $conditions->setBindings($rows->getRawBindings()['where'], 'where');
        $rows->wheres = [];
        $rows->setBindings([], 'where')->addNestedWhereQuery($conditions);
        $this->within($column, $date)($rows);

        // It limits every query of a union too.
        $unions = [];
        $bindings = [];
        foreach ($rows->unions ?? [] as $union) {
            $union['query'] = $this->rows($union['query'], $column, $date, true);
            $unions[] = $union;
            array_push($bindings, ...$union['query']->getBindings());
        }
        if ($unions !== []) {
            $rows->unions = $unions;
            $rows->setBindings($bindings, 'union');
        }

        // Equal rows of a distinct query or a union count once, by all the columns it selects.
        $whole = $whole || $rows->distinct || $unions !== [];

        return $rows->select([...($whole ? $rows->columns ?? ['*'] : []), "$column as jalali_at"]);
    }

    /** @return array{JalaliDate, JalaliDate}|array{JalaliDateTime, JalaliDateTime} The first value, and the first after the period. */
    private function bounds(bool $date): array
    {
        return $date ? [$this->from, $this->to->addDays(1)] : [$this->start(), $this->until()];
    }

    /** @param Builder|EloquentBuilder<covariant Model>|Relation<covariant Model, covariant Model, mixed> $query */
    private static function isDate(Builder|EloquentBuilder|Relation $query, string $column): bool
    {
        if ($query instanceof Builder) {
            return false;
        }

        $dot = strrpos($column, '.');
        $model = $query->getModel();
        // A column of a joined table may have the name of one of the model's.
        if ($dot !== false && substr($column, 0, $dot) !== $model->getTable()) {
            return false;
        }
        $cast = $model->getCasts()[$dot === false ? $column : substr($column, $dot + 1)] ?? '';

        return explode(':', $cast)[0] === JalaliDate::class || preg_match('/^(immutable_)?date(:|\z)/', $cast) === 1;
    }
}
