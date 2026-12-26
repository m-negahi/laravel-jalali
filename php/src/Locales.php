<?php

namespace Negahi\Jalali;

use InvalidArgumentException;

/**
 * The words that each language writes dates with.
 *
 * @internal Use Jalali::registerLocale() and Jalali::messages().
 *
 * @phpstan-type Messages array{
 *     months: list<string>, short_months: list<string>, weekdays: list<string>, short_weekdays: list<string>,
 *     seasons: list<string>, units: list<string>, plural_units: list<string>, ago: string, later: string,
 *     now: string, today: string, tomorrow: string, yesterday: string, am: string, pm: string,
 *     ante_meridiem: string, post_meridiem: string, ordinal: string
 * }
 */
final class Locales
{
    private const LISTS = [
        'months' => 12, 'weekdays' => 7, 'short_weekdays' => 7, 'seasons' => 4, 'units' => 7,
    ];

    private const TEXTS = [
        'ago', 'later', 'now', 'today', 'tomorrow', 'yesterday', 'am', 'pm', 'ante_meridiem', 'post_meridiem', 'ordinal',
    ];

    /** @var array<string, Messages>|null */
    private static ?array $all = null;

    /** @return array<string, Messages> */
    public static function all(): array
    {
        return self::$all ??= require dirname(__DIR__).'/resources/locales.php';
    }

    /**
     * The language's words. A language the package doesn't have writes Persian's.
     *
     * @return Messages
     */
    public static function messages(?string $locale = null): array
    {
        $all = self::$all ?? self::all();
        $locale ??= Settings::get()->locale;

        return $all[$locale] ?? $all[strtr($locale, '-', '_')] ?? $all['fa'];
    }

    public static function has(string $locale): bool
    {
        return isset(self::all()[$locale]);
    }

    /** @param array<string, mixed> $messages */
    public static function register(string $locale, array $messages): void
    {
        foreach (self::LISTS as $key => $count) {
            if (! is_array($messages[$key] ?? null) || count($messages[$key]) !== $count) {
                throw new InvalidArgumentException("The language \"$locale\" needs $count texts in \"$key\".");
            }
            $messages[$key] = array_values($messages[$key]);
        }
        foreach (self::TEXTS as $key) {
            if (! is_string($messages[$key] ?? null)) {
                throw new InvalidArgumentException("The language \"$locale\" needs a text in \"$key\".");
            }
        }
        $messages['plural_units'] = array_values((array) ($messages['plural_units'] ?? [])) ?: $messages['units'];
        $messages['short_months'] = array_map(self::firstLetters(...), $messages['months']);

        self::all();
        /** @var Messages $messages */
        self::$all[strtr($locale, '-', '_')] = $messages;
        Parser::forgetNames();
    }

    /** The first three letters, which M shows. */
    public static function firstLetters(string $name): string
    {
        return preg_match('/^.{0,3}/us', $name, $match) === 1 ? $match[0] : $name;
    }

    /**
     * Writes a signed number of units before or after now.
     *
     * @param  Messages  $messages
     * @param  int  $unit  From 0 for a second to 6 for a year.
     */
    public static function relative(array $messages, int $count, int $unit): string
    {
        $number = abs($count);
        $name = $messages[$number === 1 ? 'units' : 'plural_units'][$unit];

        return str_replace(':time', "$number $name", $messages[$count < 0 ? 'ago' : 'later']);
    }
}
