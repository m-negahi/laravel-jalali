<?php

namespace Negahi\Jalali\Casts;

use DateTimeInterface;
use Illuminate\Contracts\Database\Eloquent\CastsAttributes;
use Illuminate\Contracts\Database\Eloquent\SerializesCastableAttributes;
use Illuminate\Database\Eloquent\Model;
use InvalidArgumentException;
use Negahi\Jalali\JalaliDate;
use Negahi\Jalali\JalaliDateTime;
use Negahi\Jalali\Parser;

/**
 * Keeps a JalaliDateTime in a timestamp column, in the application's time zone as
 * Laravel does.
 *
 * @internal Name JalaliDateTime::class in the model's casts.
 *
 * @implements CastsAttributes<JalaliDateTime, DateTimeInterface|JalaliDate|JalaliDateTime|int|string>
 */
final class DateTimeCast implements CastsAttributes, SerializesCastableAttributes
{
    /** A moment never changes, so Eloquent has nothing to write back from it. */
    public bool $withoutObjectCaching = true;

    /** @param array<string, mixed> $attributes */
    public function get(Model $model, string $key, mixed $value, array $attributes): ?JalaliDateTime
    {
        // MySQL writes a missing time as zeros in its older modes.
        if ($value === null || $value === '' || is_string($value) && str_starts_with($value, '0000-00-00')) {
            return null;
        }
        // A model with the date format "U" keeps Unix time.
        if (is_int($value) || is_string($value) && preg_match('/^-?\d+\z/', $value) === 1) {
            return JalaliDateTime::from((int) $value);
        }

        return is_string($value)
            ? JalaliDateTime::fromGregorian($value)
            : JalaliDateTime::from(self::known($model, $key, $value));
    }

    /** @param array<string, mixed> $attributes */
    public function set(Model $model, string $key, mixed $value, array $attributes): ?string
    {
        if ($value === null || $value === '') {
            return null;
        }

        $time = is_string($value) && in_array($key, $model->getDates(), true)
            ? $this->ownTimestamp($model, $key, $value)
            : JalaliDateTime::from(is_string($value) ? Parser::field($value) ?? $value : self::known($model, $key, $value));

        return $time->toDatabase($model->getDateFormat());
    }

    /**
     * Reads created_at or updated_at, which Eloquent has already written as a Gregorian
     * column. It reads a Jalali date as a Gregorian one too, and moves a day such as
     * 31 Ordibehesht to another, so such a year is an error.
     */
    private function ownTimestamp(Model $model, string $key, string $value): JalaliDateTime
    {
        $time = $this->get($model, $key, $value, []);

        return $time !== null && (int) $time->formatGregorian('Y') > Parser::LAST_YEAR
            ? $time
            : throw new InvalidArgumentException($model::class."::\$$key takes a Carbon, because Eloquent reads its own timestamps first: use toCarbon().");
    }

    private static function known(Model $model, string $key, mixed $value): DateTimeInterface|JalaliDate|JalaliDateTime|int|string
    {
        return is_string($value) || is_int($value) || $value instanceof JalaliDate || $value instanceof JalaliDateTime || $value instanceof DateTimeInterface
            ? $value
            : throw new InvalidArgumentException($model::class."::\$$key takes a date and time, Unix time, or Jalali text, not ".get_debug_type($value).'.');
    }

    /** Whether two values of the column are the same moment, for isDirty(). */
    public function compare(Model $model, string $key, mixed $firstValue, mixed $secondValue): bool
    {
        $first = $this->get($model, $key, $firstValue, []);
        $second = $this->get($model, $key, $secondValue, []);

        $format = $model->getDateFormat();

        // The column may hold a fraction of a second that the model doesn't write.
        return $first !== null && $second !== null && $first->toDatabase($format) === $second->toDatabase($format);
    }

    /** @param array<string, mixed> $attributes */
    public function serialize(Model $model, string $key, mixed $value, array $attributes): ?string
    {
        return $value instanceof JalaliDateTime ? $value->jsonSerialize() : null;
    }
}
