<?php

namespace Negahi\Jalali;

use DateTimeInterface;

/**
 * Writes a model's own dates, such as created_at, as Jalali text in JSON and arrays,
 * and leaves them as Carbon in the code:
 *
 *     class Order extends Model
 *     {
 *         use SerializesJalaliDates;
 *     }
 */
trait SerializesJalaliDates
{
    protected function serializeDate(DateTimeInterface $date): string
    {
        return JalaliDateTime::from($date)->jsonSerialize();
    }

    /** @return array<string, mixed> */
    public function attributesToArray(): array
    {
        $attributes = parent::attributesToArray();
        foreach ($this->getCasts() as $key => $cast) {
            // A date has no time to show, and no time zone that could move it.
            if (($cast === 'date' || $cast === 'immutable_date') && ! $this->hasGetMutator($key) && ! $this->hasAttributeGetMutator($key) && isset($attributes[$key]) && is_string($raw = $this->getAttributes()[$key] ?? null)) {
                $attributes[$key] = JalaliDate::fromGregorian($raw)->jsonSerialize();
            }
        }

        return $attributes;
    }
}
