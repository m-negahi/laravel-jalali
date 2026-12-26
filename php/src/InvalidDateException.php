<?php

namespace Negahi\Jalali;

use InvalidArgumentException;

/** Text or numbers that aren't a day of the calendar or a time of day. */
final class InvalidDateException extends InvalidArgumentException
{
    /** @internal The start of a text, because the message goes to the logs. */
    public static function shorten(string $text): string
    {
        return mb_strimwidth($text, 0, 60, '...', 'UTF-8');
    }
}
