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
 * Keeps a JalaliDate in a DATE column.
 *
 * @internal Name JalaliDate::class in the model's casts.
 *
 * @implements CastsAttributes<JalaliDate, DateTimeInterface|JalaliDate|JalaliDateTime|string>
 */
final class DateCast implements CastsAttributes, SerializesCastableAttributes
{
    /** A date never changes, so Eloquent has nothing to write back from it. */
    public bool $withoutObjectCaching = true;

    /** @param array<string, mixed> $attributes */
    public function get(Model $model, string $key, mixed $value, array $attributes): ?JalaliDate
    {
        // MySQL writes a missing date as zeros in its older modes.
        if ($value === null || $value === '' || is_string($value) && str_starts_with($value, '0000-00-00')) {
            return null;
        }

        return is_string($value) ? JalaliDate::fromGregorian($value) : JalaliDate::from(self::known($model, $key, $value));
    }

    /** @param array<string, mixed> $attributes */
    public function set(Model $model, string $key, mixed $value, array $attributes): ?string
    {
        if ($value === null || $value === '') {
            return null;
        }
        $date = is_string($value) ? Parser::field($value) : null;

        return ($date instanceof JalaliDate ? $date : JalaliDate::from(self::known($model, $key, $value)))->toGregorian();
    }

    private static function known(Model $model, string $key, mixed $value): DateTimeInterface|JalaliDate|JalaliDateTime|string
    {
        return is_string($value) || $value instanceof JalaliDate || $value instanceof JalaliDateTime || $value instanceof DateTimeInterface
            ? $value
            : throw new InvalidArgumentException($model::class."::\$$key takes a date or Jalali text, not ".get_debug_type($value).'.');
    }

    /** Whether two values of the column are the same day, for isDirty(). SQLite may hold a date with a time. */
    public function compare(Model $model, string $key, mixed $firstValue, mixed $secondValue): bool
    {
        return is_string($firstValue) && is_string($secondValue) && substr($firstValue, 0, 10) === substr($secondValue, 0, 10);
    }

    /** @param array<string, mixed> $attributes */
    public function serialize(Model $model, string $key, mixed $value, array $attributes): ?string
    {
        return $value instanceof JalaliDate ? $value->jsonSerialize() : null;
    }
}
