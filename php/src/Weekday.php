<?php

namespace Negahi\Jalali;

/** A day of the Iranian week, which starts on Saturday. */
enum Weekday: int
{
    case Saturday = 0;
    case Sunday = 1;
    case Monday = 2;
    case Tuesday = 3;
    case Wednesday = 4;
    case Thursday = 5;
    case Friday = 6;

    /** The day's name in a language, such as "شنبه". */
    public function label(?string $locale = null): string
    {
        return Locales::messages($locale)['weekdays'][$this->value];
    }

    /** The day as PHP and Carbon count it, from 0 for Sunday to 6 for Saturday. */
    public function toDayOfWeek(): int
    {
        return ($this->value + 6) % 7;
    }
}
