<?php

use Negahi\Jalali\JalaliDate;
use Negahi\Jalali\JalaliDateTime;
use Negahi\Jalali\Words;

if (! function_exists('jalali')) {
    /**
     * Converts a Carbon, a Unix time, or Jalali text, as in jalali($order->created_at)->format('Y/m/d').
     * It is the current time without an argument, and null for null.
     */
    function jalali(DateTimeInterface|JalaliDateTime|JalaliDate|int|string|null $value = null): ?JalaliDateTime
    {
        return match (true) {
            $value !== null => JalaliDateTime::from($value),
            func_num_args() === 0 => JalaliDateTime::now(),
            default => null,
        };
    }
}

if (! function_exists('jdate')) {
    /** Writes a date in a view, such as "5 دی 1405", or nothing for null. */
    function jdate(DateTimeInterface|JalaliDateTime|JalaliDate|int|string|null $value, string $layout = 'j F Y', ?string $locale = null): string
    {
        return match (true) {
            $value === null || $value === '' => '',
            $value instanceof JalaliDateTime || $value instanceof JalaliDate => $value->format($layout, $locale),
            default => JalaliDateTime::from($value)->format($layout, $locale),
        };
    }
}

if (! function_exists('jwords')) {
    /** Writes a date with its numbers in words, such as "شنبه پنجم دی یک هزار و چهارصد و پنج", or nothing for null. */
    function jwords(DateTimeInterface|JalaliDateTime|JalaliDate|int|string|null $value, string $layout = 'l jS F Y', ?string $locale = null): string
    {
        return match (true) {
            $value === null || $value === '' => '',
            $value instanceof JalaliDateTime || $value instanceof JalaliDate => $value->formatWord($layout, $locale),
            default => JalaliDateTime::from($value)->formatWord($layout, $locale),
        };
    }
}

if (! function_exists('jago')) {
    /** Describes a date relative to now, such as "3 دقیقه قبل", or nothing for null. */
    function jago(DateTimeInterface|JalaliDateTime|JalaliDate|int|string|null $value, ?string $locale = null): string
    {
        return match (true) {
            $value === null || $value === '' => '',
            $value instanceof JalaliDateTime || $value instanceof JalaliDate => $value->forHumans($locale),
            default => JalaliDateTime::from($value)->forHumans($locale),
        };
    }
}

if (! function_exists('jdigits')) {
    /** Writes the digits of a text in Persian. */
    function jdigits(Stringable|string|int|float|null $text): string
    {
        return Words::toPersianDigits((string) $text);
    }
}
