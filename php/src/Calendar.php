<?php

namespace Negahi\Jalali;

/**
 * The arithmetic of the calendar, on days counted from 1 January 1970.
 *
 * @internal
 */
final class Calendar
{
    public const MIN_YEAR = 1;

    /** The last whole year. The calendar ends in the next one, on 9378-10-10. */
    public const MAX_YEAR = 9377;

    /** The days from 1 January 1970 to 9999-12-31, the last date that databases keep. */
    public const LAST_DAY = 2932896;

    /** The days from 1 Farvardin of the year 1 to 1 January 1970. */
    private const EPOCH = 492268;

    /** The days from the start of the calendar to 1 Farvardin of a year. */
    public static function yearDays(int $year): int
    {
        return 365 * ($year - 1) + intdiv(8 * $year + 21, 33);
    }

    public static function daysInYear(int $year): int
    {
        return self::yearDays($year + 1) - self::yearDays($year);
    }

    public static function daysInMonth(int $year, int $month): int
    {
        return match (true) {
            $month < 1 || $month > 12 => 0,
            $month <= 6 => 31,
            $month <= 11 => 30,
            default => self::daysInYear($year) - 336,
        };
    }

    public static function isValid(int $year, int $month, int $day): bool
    {
        return $year >= self::MIN_YEAR && $year <= self::MAX_YEAR + 1 && $day >= 1
            && ($day <= 29 && $month >= 1 && $month <= 12 || $day <= self::daysInMonth($year, $month))
            && ($year <= self::MAX_YEAR || self::toDays($year, $month, $day) <= self::LAST_DAY);
    }

    /** The days from 1 January 1970 to a Jalali date. */
    public static function toDays(int $year, int $month, int $day): int
    {
        return 365 * ($year - 1) + intdiv(8 * $year + 21, 33) - self::EPOCH + $day - 1
            + ($month <= 7 ? 31 * ($month - 1) : 30 * ($month - 1) + 6);
    }

    /**
     * The Jalali date that is a number of days after 1 January 1970.
     *
     * @return array{int, int, int}
     */
    public static function fromDays(int $days): array
    {
        if ($days < -self::EPOCH || $days > self::LAST_DAY) {
            throw new InvalidDateException('Jalali dates run from 0001-01-01 to 9378-10-10.');
        }

        $rest = $days + self::EPOCH;
        $year = 1 + intdiv(33 * $rest + 3, 12053);
        $start = 365 * ($year - 1) + intdiv(8 * $year + 21, 33);
        if ($start > $rest) {
            $year--;
            $start = self::yearDays($year);
        } elseif ($rest - $start >= 365 && $rest >= self::yearDays($year + 1)) {
            $year++;
            $start = self::yearDays($year);
        }

        $rest -= $start;

        return $rest < 186
            ? [$year, intdiv($rest, 31) + 1, $rest % 31 + 1]
            : [$year, intdiv($rest - 186, 30) + 7, ($rest - 186) % 30 + 1];
    }

    /** The days from 1 January 1970 to a Gregorian date, or null when it isn't a real day. */
    public static function gregorianToDays(int $year, int $month, int $day): ?int
    {
        // gmmktime moves a year before 100 to this century. The Jalali calendar starts in 622.
        return $year >= 100 && checkdate($month, $day, $year)
            ? intdiv((int) gmmktime(12, 0, 0, $month, $day, $year) - 43200, 86400)
            : null;
    }

    public static function floorDiv(int $a, int $b): int
    {
        return intdiv($a, $b) - ($a % $b < 0 ? 1 : 0);
    }
}
