<?php

namespace Negahi\Jalali;

use Closure;
use Illuminate\Container\Container;

/** Conversions, digits, and the settings of the package. The dates are JalaliDate and JalaliDateTime. */
final class Jalali
{
    /**
     * Converts a Jalali date to the year, month, and day of a Gregorian one.
     *
     * @return array{int, int, int}
     *
     * @throws InvalidDateException when the date isn't a real day.
     */
    public static function toGregorian(int $year, int $month, int $day): array
    {
        [$year, $month, $day] = explode('-', JalaliDate::of($year, $month, $day)->toGregorian());

        return [(int) $year, (int) $month, (int) $day];
    }

    /**
     * Converts a Gregorian date to the year, month, and day of a Jalali one.
     *
     * @return array{int, int, int}
     *
     * @throws InvalidDateException when the date isn't a real day.
     */
    public static function toJalali(int $year, int $month, int $day): array
    {
        return Calendar::fromDays(Calendar::gregorianToDays($year, $month, $day) ?? throw new InvalidDateException(
            sprintf("%04d-%02d-%02d isn't a Gregorian date.", $year, $month, $day),
        ));
    }

    /**
     * Whether Esfand has 30 days. Leap years follow the 33-year cycle, which matches
     * the official calendar of Iran for every year up to 1501.
     */
    public static function isLeapYear(int $year): bool
    {
        return Calendar::daysInYear($year) === 366;
    }

    /** The number of days in a month, or 0 when the month isn't from 1 to 12. */
    public static function daysInMonth(int $year, int $month): int
    {
        return Calendar::daysInMonth($year, $month);
    }

    public static function daysInYear(int $year): int
    {
        return Calendar::daysInYear($year);
    }

    /** Whether a Jalali date is a real day, so 30 Esfand is valid only in a leap year. */
    public static function isValidDate(int $year, int $month, int $day): bool
    {
        return Calendar::isValid($year, $month, $day);
    }

    public static function isValidTime(int $hour, int $minute, int $second): bool
    {
        return $hour >= 0 && $hour <= 23 && $minute >= 0 && $minute <= 59 && $second >= 0 && $second <= 59;
    }

    /** Replaces Latin and Arabic digits, so "1405/10/05" becomes "۱۴۰۵/۱۰/۰۵". */
    public static function toPersianDigits(string|int|float $text): string
    {
        return Words::toPersianDigits((string) $text);
    }

    /** Replaces Latin and Persian digits with Arabic ones, such as "٤" and "٥". */
    public static function toArabicDigits(string|int|float $text): string
    {
        return Words::toArabicDigits((string) $text);
    }

    /** Replaces Persian and Arabic digits. Everything in the package that reads a date does so by itself. */
    public static function toLatinDigits(string $text): string
    {
        return Words::toLatinDigits($text);
    }

    /** Writes a number in words, such as "یک هزار و چهارصد و پنج". English writes English words, and every other language Persian ones. */
    public static function numberToWords(int $number, ?string $locale = null): string
    {
        return Words::number($number, $locale ?? Settings::get()->locale);
    }

    /**
     * Changes the official holidays: a name adds a day off, and null removes one.
     *
     *     Jalali::setHolidays(['1406-02-05' => 'سالگرد شرکت', '1406-01-14' => null]);
     *
     * Days that aren't in the list stay as the package has them. Each call replaces the
     * changes before it and those of the settings. A closure runs when a date first asks
     * for a holiday, so a list in the database costs other requests nothing. Null brings
     * back the changes of the settings.
     *
     * @param  array<string, string|null>|(Closure(): array<string, string|null>)|null  $changes
     */
    public static function setHolidays(array|Closure|null $changes): void
    {
        Holidays::change($changes);
    }

    /**
     * Whether the year's lunar holidays, such as Eid al-Fitr, are known. In other years,
     * only the holidays on a fixed Jalali day are.
     */
    public static function holidaysKnown(int $year): bool
    {
        return Holidays::known($year);
    }

    /**
     * Changes the settings of a program that isn't a Laravel application. The keys are
     * those of config/jalali.php, and a missing one keeps its default.
     *
     * @param  array<string, mixed>  $config
     */
    public static function configure(array $config): void
    {
        Settings::use(static fn (): array => $config);
        Settings::get();
    }

    /**
     * Adds a language, or replaces the words of one. Start from messages().
     *
     * @param  array<string, mixed>  $messages
     */
    public static function registerLocale(string $locale, array $messages): void
    {
        Locales::register($locale, $messages);
    }

    /**
     * The words of a language, to change some of them and pass them to registerLocale().
     *
     * @return array<string, string|list<string>>
     */
    public static function messages(string $locale): array
    {
        return Locales::messages($locale);
    }

    /**
     * The language of the current request, for format() on a site in several languages.
     * When the package doesn't have it, it is the package's own.
     */
    public static function currentLocale(): string
    {
        $app = class_exists(Container::class, false) ? Container::getInstance() : null;
        if ($app !== null && method_exists($app, 'getLocale') && $app->bound('config')) {
            $locale = strtr((string) $app->getLocale(), '-', '_');
            foreach ([$locale, strstr($locale, '_', true)] as $name) {
                if ($name !== false && Locales::has($name)) {
                    return $name;
                }
            }
        }

        return Settings::get()->locale;
    }
}
