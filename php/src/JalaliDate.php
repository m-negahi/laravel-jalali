<?php

namespace Negahi\Jalali;

use DateTimeInterface;
use Illuminate\Contracts\Database\Eloquent\Castable;
use Illuminate\Contracts\Database\Query\Expression;
use Illuminate\Contracts\Support\Htmlable;
use Illuminate\Database\Grammar;
use JsonSerializable;
use Negahi\Jalali\Casts\DateCast;
use Stringable;

/**
 * A day of the Jalali calendar without a time of day, such as a birthday:
 *
 *     protected $casts = ['birthday' => JalaliDate::class];
 *
 * The column keeps holding the Gregorian date, and the date is Jalali in the
 * model, in JSON, and in views ("1370-05-12"). It never changes in place. Compare
 * dates with ==, <, and >, or with the methods.
 */
final class JalaliDate implements Castable, Expression, Htmlable, JsonSerializable, Stringable
{
    private function __construct(
        public readonly int $year,
        public readonly int $month,
        public readonly int $day,
    ) {}

    /** @throws InvalidDateException when the date isn't a real day, such as 30 Esfand of a common year. */
    public static function of(int $year, int $month, int $day): self
    {
        if (! Calendar::isValid($year, $month, $day)) {
            throw new InvalidDateException(sprintf("%04d-%02d-%02d isn't a Jalali date.", $year, $month, $day));
        }

        return new self($year, $month, $day);
    }

    /**
     * Reads a Jalali date from text such as "1405/10/05", "1405-10-5", "۱۴۰۵/۱۰/۰۵", or
     * "5 دی 1405".
     *
     * @throws InvalidDateException for a day that isn't in the calendar, and for a year past 1699, which is a Gregorian date.
     */
    public static function parse(string $text): self
    {
        return self::tryParse($text) ?? throw new InvalidDateException(
            '"'.InvalidDateException::shorten($text)."\" isn't a Jalali date written as 1405-10-05. JalaliDate::fromGregorian() reads a Gregorian date.",
        );
    }

    /** As parse(), but null for text that isn't a date. */
    public static function tryParse(string $text): ?self
    {
        $date = Parser::read($text);

        return $date instanceof self ? $date : null;
    }

    /**
     * Reads text in exactly one layout, such as "d/m/Y".
     *
     * @throws InvalidDateException
     */
    public static function parseFormat(string $layout, string $text): self
    {
        return JalaliDateTime::parseFormat($layout, $text)->date;
    }

    /** Converts a date and time by the day it falls on in the package's time zone, or reads Jalali text. */
    public static function from(DateTimeInterface|JalaliDateTime|self|string $value): self
    {
        return match (true) {
            $value instanceof self => $value,
            $value instanceof JalaliDateTime => $value->date,
            is_string($value) => self::parse($value),
            default => JalaliDateTime::from($value)->date,
        };
    }

    /**
     * Converts a Gregorian date, such as "2026-12-26". A time after it changes nothing.
     *
     * @throws InvalidDateException
     */
    public static function fromGregorian(string $date): self
    {
        $days = preg_match('/^(\d{4})-(\d\d)-(\d\d)(?:[ T]\d\d:\d\d.*)?\z/', $date, $match) === 1
            ? Calendar::gregorianToDays((int) $match[1], (int) $match[2], (int) $match[3])
            : null;

        return $days === null
            ? throw new InvalidDateException('"'.InvalidDateException::shorten($date)."\" isn't a Gregorian date written as 2026-12-26.")
            : self::fromDays($days);
    }

    /** @internal The date that is a number of days after 1 January 1970. */
    public static function fromDays(int $days): self
    {
        [$year, $month, $day] = Calendar::fromDays($days);

        return new self($year, $month, $day);
    }

    /** @internal The days from 1 January 1970. */
    public function toDays(): int
    {
        return Calendar::toDays($this->year, $this->month, $this->day);
    }

    /** Today in the package's time zone, from the application's clock. */
    public static function today(): self
    {
        return JalaliDateTime::now()->date;
    }

    public static function tomorrow(): self
    {
        return self::today()->addDays(1);
    }

    public static function yesterday(): self
    {
        return self::today()->addDays(-1);
    }

    /** The same day in the Gregorian calendar, such as "2026-12-26". */
    public function toGregorian(): string
    {
        return gmdate('Y-m-d', $this->toDays() * 86400);
    }

    /** The date at a time of day in the package's time zone. */
    public function at(int $hour, int $minute = 0, int $second = 0): JalaliDateTime
    {
        return JalaliDateTime::of($this->year, $this->month, $this->day, $hour, $minute, $second);
    }

    /** The first instant of the date in the package's time zone. */
    public function startOfDay(): JalaliDateTime
    {
        return JalaliDateTime::at($this, 0, 0, 0, 0, Settings::get()->timezone);
    }

    /** The last microsecond of the date in the package's time zone. */
    public function endOfDay(): JalaliDateTime
    {
        return $this->startOfDay()->endOfDay();
    }

    /** The month's name, such as "دی". */
    public function monthName(?string $locale = null): string
    {
        return Locales::messages($locale)['months'][$this->month - 1];
    }

    public function weekday(): Weekday
    {
        // 1 January 1970 was a Thursday.
        $day = ($this->toDays() + 5) % 7;

        return Weekday::from($day < 0 ? $day + 7 : $day);
    }

    /** The day of the year, from 1 to 366. */
    public function dayOfYear(): int
    {
        return $this->day + ($this->month <= 7 ? 31 * ($this->month - 1) : 30 * ($this->month - 1) + 6);
    }

    /** The week of the year, from 1 to 54. Weeks start on Saturday, and 1 Farvardin is in the first one. */
    public function weekOfYear(): int
    {
        return intdiv($this->dayOfYear() + $this->startOfYear()->weekday()->value + 6, 7);
    }

    /** The season, from 1 for spring to 4 for winter. */
    public function quarter(): int
    {
        return intdiv($this->month + 2, 3);
    }

    public function daysInMonth(): int
    {
        return Calendar::daysInMonth($this->year, $this->month);
    }

    public function isLeapYear(): bool
    {
        return Calendar::daysInYear($this->year) === 366;
    }

    /** The date in another year. 30 Esfand becomes 29 Esfand in a common year. */
    public function withYear(int $year): self
    {
        return self::clamped($year, $this->month, $this->day);
    }

    /** The date in another month, on its last day when it is shorter. A month past 12 or before 1 moves the year. */
    public function withMonth(int $month): self
    {
        return $this->addMonths(self::bounded($month) - $this->month);
    }

    /** Another day of the month. A day past its end is the last day. */
    public function withDay(int $day): self
    {
        return self::clamped($this->year, $this->month, max($day, 1));
    }

    private static function clamped(int $year, int $month, int $day): self
    {
        if ($day > 29 && $year >= Calendar::MIN_YEAR && $year <= Calendar::MAX_YEAR + 1) {
            $day = min($day, Calendar::daysInMonth($year, $month));
        }

        return self::of($year, $month, $day);
    }

    /** Keeps a number that would overflow the arithmetic, which is outside the calendar in any unit. */
    private static function bounded(int $count): int
    {
        return max(-10000000, min(10000000, $count));
    }

    /** The date a number of days later, or earlier when it is negative, as for every add method. */
    public function addDays(int $days): self
    {
        return self::fromDays($this->toDays() + self::bounded($days));
    }

    public function addWeeks(int $weeks): self
    {
        return $this->addDays(7 * self::bounded($weeks));
    }

    /** Stops at the end of a shorter month, so a month after 31 Shahrivar is 30 Mehr. */
    public function addMonths(int $months): self
    {
        $months = self::bounded($months) + $this->year * 12 + $this->month - 1;
        $year = Calendar::floorDiv($months, 12);

        return self::clamped($year, $months - 12 * $year + 1, $this->day);
    }

    /** A year after 30 Esfand is 29 Esfand. */
    public function addYears(int $years): self
    {
        return self::clamped($this->year + self::bounded($years), $this->month, $this->day);
    }

    /** The Saturday that starts the week. */
    public function startOfWeek(): self
    {
        return $this->addDays(-$this->weekday()->value);
    }

    /** The Friday that ends the week. */
    public function endOfWeek(): self
    {
        return $this->addDays(6 - $this->weekday()->value);
    }

    public function startOfMonth(): self
    {
        return new self($this->year, $this->month, 1);
    }

    public function endOfMonth(): self
    {
        return $this->year <= Calendar::MAX_YEAR
            ? new self($this->year, $this->month, $this->daysInMonth())
            : self::fromDays(min(Calendar::toDays($this->year, $this->month, $this->daysInMonth()), Calendar::LAST_DAY));
    }

    public function startOfQuarter(): self
    {
        return new self($this->year, $this->quarter() * 3 - 2, 1);
    }

    public function endOfQuarter(): self
    {
        return (new self($this->year, $this->quarter() * 3, 1))->endOfMonth();
    }

    public function startOfYear(): self
    {
        return new self($this->year, 1, 1);
    }

    public function endOfYear(): self
    {
        return (new self($this->year, 12, 1))->endOfMonth();
    }

    /** -1 when the date is before the other, 1 when it is after, and 0 on the same day. */
    public function compare(self $other): int
    {
        return $this->year <=> $other->year ?: $this->month <=> $other->month ?: $this->day <=> $other->day;
    }

    public function equals(self $other): bool
    {
        return $this->compare($other) === 0;
    }

    public function isBefore(self $other): bool
    {
        return $this->compare($other) < 0;
    }

    public function isAfter(self $other): bool
    {
        return $this->compare($other) > 0;
    }

    /** Whether the date is from one date to another, both included, in either order. */
    public function isBetween(self $a, self $b): bool
    {
        return $this->compare($a) * $this->compare($b) <= 0;
    }

    /** The days to another date, negative when it is earlier, as for every diff method. */
    public function diffInDays(self $other): int
    {
        return $other->toDays() - $this->toDays();
    }

    public function diffInWeeks(self $other): int
    {
        return intdiv($this->diffInDays($other), 7);
    }

    /** The whole Jalali months to another date. */
    public function diffInMonths(self $other): int
    {
        $months = ($other->year - $this->year) * 12 + $other->month - $this->month;
        if ($months > 0 && $this->addMonths($months)->isAfter($other)) {
            return $months - 1;
        }
        if ($months < 0 && $this->addMonths($months)->isBefore($other)) {
            return $months + 1;
        }

        return $months;
    }

    public function diffInYears(self $other): int
    {
        return intdiv($this->diffInMonths($other), 12);
    }

    /** How many years old someone born on this date is today. */
    public function age(): int
    {
        return $this->diffInYears(self::today());
    }

    public function isToday(): bool
    {
        return $this->equals(self::today());
    }

    public function isTomorrow(): bool
    {
        return $this->equals(self::tomorrow());
    }

    public function isYesterday(): bool
    {
        return $this->equals(self::yesterday());
    }

    public function isPast(): bool
    {
        return $this->isBefore(self::today());
    }

    public function isFuture(): bool
    {
        return $this->isAfter(self::today());
    }

    public function isCurrentWeek(): bool
    {
        return $this->startOfWeek()->equals(self::today()->startOfWeek());
    }

    public function isNextWeek(): bool
    {
        return $this->startOfWeek()->equals(self::today()->addWeeks(1)->startOfWeek());
    }

    public function isLastWeek(): bool
    {
        return $this->startOfWeek()->equals(self::today()->addWeeks(-1)->startOfWeek());
    }

    public function isCurrentMonth(): bool
    {
        return $this->isSameMonth(self::today());
    }

    public function isNextMonth(): bool
    {
        return $this->isSameMonth(self::today()->addMonths(1));
    }

    public function isLastMonth(): bool
    {
        return $this->isSameMonth(self::today()->addMonths(-1));
    }

    public function isCurrentYear(): bool
    {
        return $this->year === self::today()->year;
    }

    public function isNextYear(): bool
    {
        return $this->year === self::today()->year + 1;
    }

    public function isLastYear(): bool
    {
        return $this->year === self::today()->year - 1;
    }

    /** Whether both dates are in the same month of the same year. */
    public function isSameMonth(self $other): bool
    {
        return $this->year === $other->year && $this->month === $other->month;
    }

    /** Whether the other date is an anniversary of this one. 30 Esfand has its own on 29 Esfand in a common year. */
    public function isBirthday(self $other): bool
    {
        return $this->withYear($other->year)->equals($other);
    }

    public function isWeekend(): bool
    {
        return isset(Settings::get()->weekend[$this->weekday()->value]);
    }

    /** Whether the date isn't in the weekend. isWorkingDay() leaves out the holidays too. */
    public function isWeekday(): bool
    {
        return ! $this->isWeekend();
    }

    /** What the date is an official holiday for, or null on any other day. */
    public function holiday(?string $locale = null): ?string
    {
        return Holidays::name($this, $locale);
    }

    public function isHoliday(): bool
    {
        return Holidays::has($this);
    }

    /** Whether the date is neither in the weekend nor a holiday. */
    public function isWorkingDay(): bool
    {
        return ! $this->isWeekend() && ! $this->isHoliday();
    }

    /** The date a number of working days later, such as the day that a payment clears. */
    public function addWorkingDays(int $days): self
    {
        $step = $days < 0 ? -1 : 1;
        $date = $this;
        // The search ends when the whole week is the weekend.
        for ($left = abs($days), $idle = 0; $left > 0 && $idle < 366; $idle++) {
            $date = $date->addDays($step);
            if ($date->isWorkingDay()) {
                $left--;
                $idle = -1;
            }
        }

        return $date;
    }

    /** Writes the date in a layout with the letters of PHP's date(), such as "l j F Y". */
    public function format(string $layout, ?string $locale = null): string
    {
        return Formatter::date($this, $layout, $locale);
    }

    /** Writes the date with its numbers in words, such as "l jS F Y" for "شنبه پنجم دی یک هزار و چهارصد و پنج". */
    public function formatWord(string $layout, ?string $locale = null): string
    {
        return Formatter::date($this, $layout, $locale, words: true);
    }

    /** Writes the same day of the Gregorian calendar, as PHP's date() does. */
    public function formatGregorian(string $layout): string
    {
        return gmdate($layout, $this->toDays() * 86400);
    }

    /** Describes the date relative to today, such as "امروز", "فردا", or "3 روز قبل". */
    public function forHumans(?string $locale = null): string
    {
        $today = self::today();
        $messages = Locales::messages($locale);
        $days = $today->diffInDays($this);
        if (abs($days) <= 1) {
            return $messages[['yesterday', 'today', 'tomorrow'][$days + 1]];
        }

        $months = $today->diffInMonths($this);
        [$count, $unit] = match (true) {
            abs($months) >= 12 => [intdiv($months, 12), 6],
            $months !== 0 => [$months, 5],
            abs($days) >= 7 => [intdiv($days, 7), 4],
            default => [$days, 3],
        };

        return Locales::relative($messages, $count, $unit);
    }

    /** The date in the format of the settings, such as "1405-10-05". */
    public function toJalali(): string
    {
        $layout = Settings::get()->dateFormat;
        if ($layout === 'Y-m-d') {
            return ($this->year > 999 ? $this->year : sprintf('%04d', $this->year)).($this->month < 10 ? '-0' : '-').$this->month.($this->day < 10 ? '-0' : '-').$this->day;
        }

        return $this->format($layout);
    }

    public function jsonSerialize(): string
    {
        return $this->toJalali();
    }

    /** What {{ $date }} shows in a view, which is toJalali(). */
    public function toHtml(): string
    {
        return htmlspecialchars($this->toJalali(), ENT_QUOTES);
    }

    /**
     * The Gregorian date, because Laravel turns values into text on their way to the
     * database, as in raw bindings and Rule::unique()->where(), and "1405-10-05" is a
     * Gregorian date of another century there. For text that people read, use format()
     * or toJalali().
     */
    public function __toString(): string
    {
        return $this->toGregorian();
    }

    /** The Gregorian date for a query, so where('birthday', '>', $date) works. */
    public function getValue(Grammar $grammar): string
    {
        return "'".$this->toGregorian()."'";
    }

    /**
     * @param  array<array-key, mixed>  $arguments
     * @return class-string<DateCast>
     */
    public static function castUsing(array $arguments): string
    {
        return DateCast::class;
    }
}
