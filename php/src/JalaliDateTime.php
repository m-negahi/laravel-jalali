<?php

namespace Negahi\Jalali;

use Carbon\Carbon;
use Carbon\CarbonImmutable;
use DateTimeImmutable;
use DateTimeInterface;
use DateTimeZone;
use Illuminate\Contracts\Database\Eloquent\Castable;
use Illuminate\Contracts\Database\Query\Expression;
use Illuminate\Contracts\Support\Htmlable;
use Illuminate\Database\Grammar;
use JsonSerializable;
use Negahi\Jalali\Casts\DateTimeCast;
use Stringable;

/**
 * A moment shown in the Jalali calendar, such as when an order was paid:
 *
 *     protected $casts = ['paid_at' => JalaliDateTime::class];
 *
 * The column keeps holding the Gregorian time that Laravel writes, and the moment
 * is Jalali in the model, in JSON, and in views ("1405-10-05 14:30:00"), in the
 * package's time zone. It never changes in place. Compare moments with equals()
 * rather than ==, which also compares their time zones.
 */
final class JalaliDateTime implements Castable, Expression, Htmlable, JsonSerializable, Stringable
{
    private readonly DateTimeImmutable $time;

    /** The Jalali date in the moment's time zone. */
    public readonly JalaliDate $date;

    public readonly int $year;

    public readonly int $month;

    public readonly int $day;

    public readonly int $hour;

    public readonly int $minute;

    public readonly int $second;

    private function __construct(DateTimeImmutable $time)
    {
        $local = $time->getTimestamp() + $time->getOffset();
        $second = $local % 86400;
        if ($second < 0) {
            $second += 86400;
        }

        $this->time = $time;
        $this->date = JalaliDate::fromDays(intdiv($local - $second, 86400));
        $this->year = $this->date->year;
        $this->month = $this->date->month;
        $this->day = $this->date->day;
        $this->hour = intdiv($second, 3600);
        $this->minute = intdiv($second % 3600, 60);
        $this->second = $second % 60;
    }

    /**
     * A moment in the package's time zone, or in another.
     *
     * @throws InvalidDateException when the date isn't a real day or the time isn't a time of day.
     */
    public static function of(
        int $year, int $month, int $day, int $hour = 0, int $minute = 0, int $second = 0, DateTimeZone|string|null $timezone = null,
    ): self {
        self::checkTime($hour, $minute, $second);

        return self::at(JalaliDate::of($year, $month, $day), $hour, $minute, $second, 0, self::zone($timezone));
    }

    private static function checkTime(int $hour, int $minute, int $second): void
    {
        if (! Jalali::isValidTime($hour, $minute, $second)) {
            throw new InvalidDateException(sprintf("%02d:%02d:%02d isn't a time of day.", $hour, $minute, $second));
        }
    }

    private static function zone(DateTimeZone|string|null $timezone): DateTimeZone
    {
        return $timezone === null ? Settings::get()->timezone : Settings::timezone($timezone);
    }

    /**
     * Reads a Jalali date and time, such as "1405-10-05 14:30:00", "1405/10/05 14:30",
     * "1405-10-05T14:30:00+03:30", or "5 دی 1405 14:30". Text without a time is midnight,
     * and text without an offset is in the package's time zone, or the one you give.
     *
     * @throws InvalidDateException
     */
    public static function parse(string $text, DateTimeZone|string|null $timezone = null): self
    {
        return self::tryParse($text, $timezone) ?? throw new InvalidDateException(
            '"'.InvalidDateException::shorten($text)."\" isn't a Jalali date and time written as 1405-10-05 14:30:00. JalaliDateTime::fromGregorian() reads a Gregorian one.",
        );
    }

    /** As parse(), but null for text that isn't a date and time. */
    public static function tryParse(string $text, DateTimeZone|string|null $timezone = null): ?self
    {
        $timezone = $timezone === null ? null : Settings::timezone($timezone);
        $time = Parser::read($text, $timezone);

        return $time instanceof JalaliDate ? self::at($time, 0, 0, 0, 0, self::zone($timezone)) : $time;
    }

    /**
     * Reads text in exactly one layout, with the letters that format() writes, such
     * as "d/m/Y H:i". A layout needs a year. The month, the day, and the time may be
     * missing, and are then the first.
     *
     * @throws InvalidDateException
     */
    public static function parseFormat(string $layout, string $text, DateTimeZone|string|null $timezone = null): self
    {
        return self::tryParseFormat($layout, $text, $timezone)
            ?? throw new InvalidDateException('"'.InvalidDateException::shorten($text)."\" isn't a Jalali date written as \"$layout\".");
    }

    /** As parseFormat(), but null for text that isn't in the layout. */
    public static function tryParseFormat(string $layout, string $text, DateTimeZone|string|null $timezone = null): ?self
    {
        return Parser::format($layout, $text, $timezone === null ? null : Settings::timezone($timezone));
    }

    /**
     * Converts a Carbon or another date and time, a Jalali date at midnight, a Unix
     * time, or Jalali text to the package's time zone, or to another.
     */
    public static function from(DateTimeInterface|self|JalaliDate|int|string $value, DateTimeZone|string|null $timezone = null): self
    {
        return match (true) {
            is_int($value) => self::moment($value, 0, self::zone($timezone)),
            is_string($value) => self::parse($value, $timezone),
            $value instanceof JalaliDate => self::at($value, 0, 0, 0, 0, self::zone($timezone)),
            $value instanceof self => new self($value->time->setTimezone(self::zone($timezone))),
            default => new self(self::immutable($value)->setTimezone(self::zone($timezone))),
        };
    }

    /** Converts a date and time and keeps its own time zone. */
    public static function fromLocal(DateTimeInterface $value): self
    {
        return new self(self::immutable($value));
    }

    private static function immutable(DateTimeInterface $value): DateTimeImmutable
    {
        return $value::class === DateTimeImmutable::class ? $value : DateTimeImmutable::createFromInterface($value);
    }

    /**
     * Reads a Gregorian date and time, such as "2026-12-26 10:00:00". Text without an
     * offset is in the application's time zone, as in Laravel's database columns.
     *
     * @throws InvalidDateException
     */
    public static function fromGregorian(string $text): self
    {
        if (preg_match('/^(\d{4})-(\d\d)-(\d\d)(?:[ T]([01]\d|2[0-3]):[0-5]\d(?::[0-5]\d(?:\.\d+)?)? ?(?:Z|[+-]\d\d(?::?\d\d)?)?)?\z/', $text, $match) !== 1
            || ! checkdate((int) $match[2], (int) $match[3], (int) $match[1])) {
            throw new InvalidDateException('"'.InvalidDateException::shorten($text)."\" isn't a Gregorian date and time written as 2026-12-26 10:00:00.");
        }

        return self::from(new DateTimeImmutable($text));
    }

    /** The current time in the package's time zone, from the application's clock, so time travel in tests moves it. */
    public static function now(DateTimeZone|string|null $timezone = null): self
    {
        // Only a Carbon that is in use can have another time.
        $now = class_exists(Carbon::class, false) && Carbon::hasTestNow() ? Carbon::now() : new DateTimeImmutable;

        return self::from($now, $timezone);
    }

    /**
     * The moment at a Unix time. It never uses setTimestamp(), which returns another
     * moment in PHP when a zone's clock moves back without a change of its summer time.
     *
     * @internal
     */
    public static function moment(int $seconds, int $microsecond, DateTimeZone $timezone): self
    {
        // The whole calendar, with room for the offset.
        if ($seconds < -42600000000 || $seconds > 253500000000) {
            throw new InvalidDateException("The Unix time $seconds is outside the calendar, which runs from 0001-01-01 to 9378-10-10.");
        }

        return new self(self::native($seconds, $microsecond, $timezone));
    }

    private static function native(int $seconds, int $microsecond, DateTimeZone $timezone): DateTimeImmutable
    {
        $time = $microsecond === 0
            ? new DateTimeImmutable("@$seconds")
            : DateTimeImmutable::createFromFormat('U.u', sprintf('%d.%06d', $seconds, $microsecond));
        assert($time !== false);

        return $time->setTimezone($timezone);
    }

    /**
     * A time of day on a date. When the clock moves back and shows that time twice, it
     * is the first one. When the clock skips it, as Iran's did at midnight each spring
     * until 2022, it is the first one after it.
     *
     * @internal
     */
    public static function at(JalaliDate $date, int $hour, int $minute, int $second, int $microsecond, DateTimeZone $timezone): self
    {
        return new self(self::resolve($date->toDays() * 86400 + $hour * 3600 + $minute * 60 + $second, $microsecond, $timezone));
    }

    /** The moment when a clock shows a number of seconds after 1 January 1970. */
    private static function resolve(int $local, int $microsecond, DateTimeZone $timezone): DateTimeImmutable
    {
        $before = $timezone->getOffset(new DateTimeImmutable('@'.($local - 86400)));
        $time = self::native($local - $before, $microsecond, $timezone);
        $after = $time->getOffset();
        if ($after !== $before) {
            $second = self::native($local - $after, $microsecond, $timezone);
            if ($second->getOffset() === $after) {
                return $second;
            }
        }

        return $time;
    }

    /**
     * The moment as PHP's own type. It is in the application's time zone, because Laravel
     * writes a date and time to the database without converting it.
     */
    public function toDateTime(): DateTimeImmutable
    {
        return $this->time->setTimezone(Settings::timezone(date_default_timezone_get()));
    }

    /** The moment as a Carbon, in the application's time zone as toDateTime() is. */
    public function toCarbon(): CarbonImmutable
    {
        return CarbonImmutable::instance($this->toDateTime());
    }

    /** The seconds since 1 January 1970 UTC. */
    public function timestamp(): int
    {
        return $this->time->getTimestamp();
    }

    public function timezone(): DateTimeZone
    {
        return $this->time->getTimezone();
    }

    /** The same moment in another time zone. */
    public function inTimezone(DateTimeZone|string $timezone): self
    {
        return new self($this->time->setTimezone(Settings::timezone($timezone)));
    }

    public function microsecond(): int
    {
        return (int) $this->time->format('u');
    }

    public function monthName(?string $locale = null): string
    {
        return $this->date->monthName($locale);
    }

    public function weekday(): Weekday
    {
        return $this->date->weekday();
    }

    /** The day of the year, from 1 to 366. */
    public function dayOfYear(): int
    {
        return $this->date->dayOfYear();
    }

    /** The week of the year, as JalaliDate counts it. */
    public function weekOfYear(): int
    {
        return $this->date->weekOfYear();
    }

    /** The season, from 1 for spring to 4 for winter. */
    public function quarter(): int
    {
        return $this->date->quarter();
    }

    public function daysInMonth(): int
    {
        return $this->date->daysInMonth();
    }

    public function isLeapYear(): bool
    {
        return $this->date->isLeapYear();
    }

    /** The same time of day on another date. */
    public function withDate(JalaliDate $date): self
    {
        return $date->equals($this->date)
            ? $this
            : self::at($date, $this->hour, $this->minute, $this->second, $this->microsecond(), $this->timezone());
    }

    /**
     * Another time of day on the same date.
     *
     * @throws InvalidDateException
     */
    public function withTime(int $hour, int $minute = 0, int $second = 0): self
    {
        self::checkTime($hour, $minute, $second);

        return self::at($this->date, $hour, $minute, $second, 0, $this->timezone());
    }

    /**
     * The time of day that text writes, such as "14:30" or "14:30:05", on the same date.
     *
     * @throws InvalidDateException
     */
    public function withTimeString(string $text): self
    {
        if (preg_match('/^(\d{1,2})(?::(\d{1,2})(?::(\d{1,2}))?)?\z/', Parser::normalize($text) ?? '', $match) !== 1) {
            throw new InvalidDateException('"'.InvalidDateException::shorten($text)."\" isn't a time of day written as 14:30:05.");
        }

        return $this->withTime((int) $match[1], (int) ($match[2] ?? 0), (int) ($match[3] ?? 0));
    }

    public function withYear(int $year): self
    {
        return $this->withDate($this->date->withYear($year));
    }

    public function withMonth(int $month): self
    {
        return $this->withDate($this->date->withMonth($month));
    }

    public function withDay(int $day): self
    {
        return $this->withDate($this->date->withDay($day));
    }

    /** Another time of day with the same fraction of a second. */
    private function withClock(int $hour, int $minute, int $second): self
    {
        self::checkTime($hour, $minute, $second);

        return self::at($this->date, $hour, $minute, $second, $this->microsecond(), $this->timezone());
    }

    public function withHour(int $hour): self
    {
        return $this->withClock($hour, $this->minute, $this->second);
    }

    public function withMinute(int $minute): self
    {
        return $this->withClock($this->hour, $minute, $this->second);
    }

    public function withSecond(int $second): self
    {
        return $this->withClock($this->hour, $this->minute, $second);
    }

    /** Keeps a number that would overflow the arithmetic, which is outside the calendar in any unit. */
    private static function bounded(int $count): int
    {
        return max(-1000000000000, min(1000000000000, $count));
    }

    /** The moment a number of seconds later, or earlier when it is negative, as for every add method. */
    public function addSeconds(int $seconds): self
    {
        return self::moment($this->timestamp() + self::bounded($seconds), $this->microsecond(), $this->timezone());
    }

    public function addMinutes(int $minutes): self
    {
        return $this->addSeconds(60 * self::bounded($minutes));
    }

    public function addHours(int $hours): self
    {
        return $this->addSeconds(3600 * self::bounded($hours));
    }

    /** The same time of day a number of days later. */
    public function addDays(int $days): self
    {
        return $this->withDate($this->date->addDays($days));
    }

    public function addWeeks(int $weeks): self
    {
        return $this->addDays(7 * self::bounded($weeks));
    }

    /** Stops at the end of a shorter month, so a month after 31 Shahrivar is 30 Mehr. */
    public function addMonths(int $months): self
    {
        return $this->withDate($this->date->addMonths($months));
    }

    /** A year after 30 Esfand is 29 Esfand. */
    public function addYears(int $years): self
    {
        return $this->withDate($this->date->addYears($years));
    }

    /** The same time of day a number of working days later. */
    public function addWorkingDays(int $days): self
    {
        return $this->withDate($this->date->addWorkingDays($days));
    }

    private function startOf(JalaliDate $date): self
    {
        return self::at($date, 0, 0, 0, 0, $this->timezone());
    }

    /** The microsecond before the next date starts, which may be past the last year. */
    private function endOf(JalaliDate $date): self
    {
        $next = self::resolve(($date->toDays() + 1) * 86400, 0, $this->timezone());

        return self::moment($next->getTimestamp() - 1, 999999, $this->timezone());
    }

    public function startOfMinute(): self
    {
        return self::moment($this->timestamp() - $this->second, 0, $this->timezone());
    }

    public function endOfMinute(): self
    {
        return self::moment($this->timestamp() - $this->second + 59, 999999, $this->timezone());
    }

    public function startOfHour(): self
    {
        $start = self::moment($this->timestamp() - $this->second - 60 * $this->minute, 0, $this->timezone());

        // The clock may have moved to the middle of the hour.
        return $start->hour === $this->hour ? $start : self::at($this->date, $this->hour, 0, 0, 0, $this->timezone());
    }

    public function endOfHour(): self
    {
        return self::moment($this->timestamp() - $this->second - 60 * $this->minute + 3599, 999999, $this->timezone());
    }

    public function startOfDay(): self
    {
        return $this->startOf($this->date);
    }

    public function endOfDay(): self
    {
        return $this->endOf($this->date);
    }

    /** The first instant of the week's Saturday. */
    public function startOfWeek(): self
    {
        return $this->startOf($this->date->startOfWeek());
    }

    /** The last microsecond of the week's Friday. */
    public function endOfWeek(): self
    {
        return $this->endOf($this->date->endOfWeek());
    }

    public function startOfMonth(): self
    {
        return $this->startOf($this->date->startOfMonth());
    }

    public function endOfMonth(): self
    {
        return $this->endOf($this->date->endOfMonth());
    }

    public function startOfQuarter(): self
    {
        return $this->startOf($this->date->startOfQuarter());
    }

    public function endOfQuarter(): self
    {
        return $this->endOf($this->date->endOfQuarter());
    }

    public function startOfYear(): self
    {
        return $this->startOf($this->date->startOfYear());
    }

    public function endOfYear(): self
    {
        return $this->endOf($this->date->endOfYear());
    }

    /** -1 when the moment is before the other, 1 when it is after, and 0 when they are the same. */
    public function compare(self $other): int
    {
        return $this->time <=> $other->time;
    }

    /** Whether both are the same moment, in any time zone. */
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

    /** Whether the moment is from one to another, both included, in either order. */
    public function isBetween(self $a, self $b): bool
    {
        return $this->compare($a) * $this->compare($b) <= 0;
    }

    /** The earlier of the two. */
    public function min(self $other): self
    {
        return $other->isBefore($this) ? $other : $this;
    }

    /** The later of the two. */
    public function max(self $other): self
    {
        return $other->isAfter($this) ? $other : $this;
    }

    /** Whichever of the two is closer to the moment. */
    public function closest(self $a, self $b): self
    {
        return $this->distance($b) < $this->distance($a) ? $b : $a;
    }

    /** Whichever of the two is farther from the moment. */
    public function farthest(self $a, self $b): self
    {
        return $this->distance($b) > $this->distance($a) ? $b : $a;
    }

    private function distance(self $other): int
    {
        return abs(($other->timestamp() - $this->timestamp()) * 1000000 + $other->microsecond() - $this->microsecond());
    }

    /** The whole seconds to another moment, negative when it is earlier, as for every diff method. */
    public function diffInSeconds(self $other): int
    {
        $seconds = $other->time->getTimestamp() - $this->time->getTimestamp();
        if ($seconds === 0) {
            return 0;
        }

        $fraction = $other->microsecond() <=> $this->microsecond();

        return match (true) {
            $seconds > 0 && $fraction < 0 => $seconds - 1,
            $seconds < 0 && $fraction > 0 => $seconds + 1,
            default => $seconds,
        };
    }

    public function diffInMinutes(self $other): int
    {
        return intdiv($this->diffInSeconds($other), 60);
    }

    public function diffInHours(self $other): int
    {
        return intdiv($this->diffInSeconds($other), 3600);
    }

    /** A day ends at the same time of day, even when it is 23 or 25 hours long. */
    public function diffInDays(self $other): int
    {
        $days = $this->date->diffInDays($this->dateOf($other));

        return $this->whole($other, $days, $days === 0 ? $this : $this->addDays($days));
    }

    public function diffInWeeks(self $other): int
    {
        return intdiv($this->diffInDays($other), 7);
    }

    /** The whole Jalali months to another moment. */
    public function diffInMonths(self $other): int
    {
        $date = $this->dateOf($other);
        $months = ($date->year - $this->year) * 12 + $date->month - $this->month;

        return $this->whole($other, $months, $months === 0 ? $this : $this->addMonths($months));
    }

    public function diffInYears(self $other): int
    {
        return intdiv($this->diffInMonths($other), 12);
    }

    /** The other's date in this moment's time zone. */
    private function dateOf(self $other): JalaliDate
    {
        return $other->timezone()->getName() === $this->timezone()->getName()
            ? $other->date
            : (new self($other->time->setTimezone($this->timezone())))->date;
    }

    /** Drops a unit that isn't complete before the other moment. */
    private function whole(self $other, int $count, self $reached): int
    {
        return match (true) {
            $count > 0 && $reached->isAfter($other) => $count - 1,
            $count < 0 && $reached->isBefore($other) => $count + 1,
            default => $count,
        };
    }

    public function isPast(): bool
    {
        return $this->isBefore(self::now());
    }

    public function isFuture(): bool
    {
        return $this->isAfter(self::now());
    }

    /** Whether the moment is today in its own time zone. For other checks, such as isCurrentMonth(), use $date. */
    public function isToday(): bool
    {
        return $this->date->equals(self::now($this->timezone())->date);
    }

    public function isTomorrow(): bool
    {
        return $this->date->equals(self::now($this->timezone())->date->addDays(1));
    }

    public function isYesterday(): bool
    {
        return $this->date->equals(self::now($this->timezone())->date->addDays(-1));
    }

    public function isWeekend(): bool
    {
        return $this->date->isWeekend();
    }

    public function isWeekday(): bool
    {
        return ! $this->date->isWeekend();
    }

    public function isHoliday(): bool
    {
        return $this->date->isHoliday();
    }

    public function isWorkingDay(): bool
    {
        return $this->date->isWorkingDay();
    }

    /** Whether both are on the same date, in this moment's time zone. */
    public function isSameDay(self $other): bool
    {
        return $this->date->equals($this->dateOf($other));
    }

    /** Whether both have the same text in a layout, so isSameAs("Y-m", $other) compares their months. */
    public function isSameAs(string $layout, self $other): bool
    {
        return $this->format($layout) === $other->inTimezone($this->timezone())->format($layout);
    }

    /** Writes the moment in a layout with the letters of PHP's date(), such as "l j F Y، H:i". */
    public function format(string $layout, ?string $locale = null): string
    {
        return Formatter::dateTime($this, $layout, $locale);
    }

    /** Writes the moment with its numbers in words, such as "l jS F Y" for "شنبه پنجم دی یک هزار و چهارصد و پنج". */
    public function formatWord(string $layout, ?string $locale = null): string
    {
        return Formatter::dateTime($this, $layout, $locale, words: true);
    }

    /** Writes the moment in the Gregorian calendar, as PHP's date() does. */
    public function formatGregorian(string $layout): string
    {
        return $this->time->format($layout);
    }

    /** Describes the moment relative to now, or to another, in its largest whole unit, such as "3 دقیقه قبل". */
    public function forHumans(?string $locale = null, ?self $other = null): string
    {
        $other ??= self::now();
        $messages = Locales::messages($locale);
        $seconds = $other->diffInSeconds($this);

        // The shortest day has 23 hours or a little less.
        if (abs($seconds) >= 72000) {
            $other = $other->inTimezone($this->timezone());
            if (abs($seconds) >= 28 * 86400 && ($months = $other->diffInMonths($this)) !== 0) {
                return abs($months) >= 12
                    ? Locales::relative($messages, intdiv($months, 12), 6)
                    : Locales::relative($messages, $months, 5);
            }
            if (($days = $other->diffInDays($this)) !== 0) {
                return abs($days) >= 7
                    ? Locales::relative($messages, intdiv($days, 7), 4)
                    : Locales::relative($messages, $days, 3);
            }
        }

        return match (true) {
            abs($seconds) >= 3600 => Locales::relative($messages, intdiv($seconds, 3600), 2),
            abs($seconds) >= 60 => Locales::relative($messages, intdiv($seconds, 60), 1),
            $seconds !== 0 => Locales::relative($messages, $seconds, 0),
            default => $messages['now'],
        };
    }

    /** The date and time in the format of the settings, such as "1405-10-05 14:30:00". */
    public function toJalali(): string
    {
        $layout = Settings::get()->dateTimeFormat;
        if ($layout === 'Y-m-d H:i:s') {
            return ($this->year > 999 ? $this->year : sprintf('%04d', $this->year)).($this->month < 10 ? '-0' : '-').$this->month.($this->day < 10 ? '-0' : '-').$this->day
                .($this->hour < 10 ? ' 0' : ' ').$this->hour.($this->minute < 10 ? ':0' : ':').$this->minute
                .($this->second < 10 ? ':0' : ':').$this->second;
        }

        return $this->format($layout);
    }

    /** The text of the moment in the package's time zone. The default format leaves out fractions of a second. */
    public function jsonSerialize(): string
    {
        return ($this->timezone()->getName() === Settings::get()->timezone->getName() ? $this : self::from($this))->toJalali();
    }

    /** What {{ $time }} shows in a view, which is toJalali(). */
    public function toHtml(): string
    {
        return htmlspecialchars($this->toJalali(), ENT_QUOTES);
    }

    /**
     * The Gregorian time in the application's time zone, because Laravel turns values
     * into text on their way to the database, as in raw bindings and cursors, and
     * "1405-10-05" is a Gregorian date of another century there. For text that people
     * read, use format() or toJalali().
     */
    public function __toString(): string
    {
        return $this->toDatabase($this->microsecond() === 0 ? 'Y-m-d H:i:s' : 'Y-m-d H:i:s.u');
    }

    /** The Gregorian time in the application's time zone, as Laravel writes its columns. */
    public function toDatabase(string $format = 'Y-m-d H:i:s'): string
    {
        return $this->toDateTime()->format($format);
    }

    /** The Gregorian time for a query, so where('paid_at', '>', $time) works. */
    public function getValue(Grammar $grammar): string
    {
        return "'".$this->toDatabase($grammar->getDateFormat())."'";
    }

    /**
     * @param  array<array-key, mixed>  $arguments
     * @return class-string<DateTimeCast>
     */
    public static function castUsing(array $arguments): string
    {
        return DateTimeCast::class;
    }
}
