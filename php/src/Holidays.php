<?php

namespace Negahi\Jalali;

use Closure;
use InvalidArgumentException;

/**
 * The official holidays of Iran, and what the application changed in them.
 *
 * @internal Use the methods of JalaliDate, Period, and Jalali.
 */
final class Holidays
{
    /** @var array{every_year: array<int, array{string, string}>, by_date: array<int, list<array{string, string}>>, years: array<int, true>}|null */
    private static ?array $official = null;

    /** @var array<string, string|null>|(Closure(): array<string, string|null>)|null */
    private static array|Closure|null $source = null;

    /** @var array<int, string>|null The changes by date, such as 14060205. An empty name removes a holiday. */
    private static ?array $changes = null;

    /** @param array<string, string|null>|(Closure(): array<string, string|null>)|null $source */
    public static function change(array|Closure|null $source): void
    {
        // Text that isn't a date fails here, and not in a page that shows a date.
        self::$changes = is_array($source) ? self::read($source) : null;
        self::$source = $source;
    }

    public static function name(JalaliDate $date, ?string $locale = null): ?string
    {
        $key = $date->year * 10000 + $date->month * 100 + $date->day;
        $change = (self::$changes ??= self::load())[$key] ?? null;
        if ($change !== null) {
            return $change === '' ? null : $change;
        }

        $official = self::official();
        $days = $official['by_date'][$key] ?? [];
        if (isset($official['every_year'][$key % 10000])) {
            array_unshift($days, $official['every_year'][$key % 10000]);
        }
        if ($days === []) {
            return null;
        }

        $english = ($locale ?? Settings::get()->locale) === 'en';

        return implode($english ? ', ' : '، ', array_column($days, $english ? 1 : 0));
    }

    public static function has(JalaliDate $date): bool
    {
        $key = $date->year * 10000 + $date->month * 100 + $date->day;
        $change = (self::$changes ??= self::load())[$key] ?? null;
        if ($change !== null) {
            return $change !== '';
        }

        $official = self::official();

        return isset($official['every_year'][$key % 10000]) || isset($official['by_date'][$key]);
    }

    public static function known(int $year): bool
    {
        if (isset(self::official()['years'][$year])) {
            return true;
        }
        foreach (self::$changes ??= self::load() as $key => $name) {
            if ($name !== '' && intdiv($key, 10000) === $year) {
                return true;
            }
        }

        return false;
    }

    /** @return array{every_year: array<int, array{string, string}>, by_date: array<int, list<array{string, string}>>, years: array<int, true>} */
    private static function official(): array
    {
        return self::$official ??= require dirname(__DIR__).'/resources/holidays.php';
    }

    /** @return array<int, string> */
    private static function load(): array
    {
        if (self::$source instanceof Closure) {
            return self::read((self::$source)());
        }

        $settings = Settings::get();
        // A day in the settings wins over the same day in the file.
        $changes = self::read($settings->holidays);
        if ($settings->holidaysFile !== null) {
            $changes += self::readFile($settings->holidaysFile);
        }

        return $changes;
    }

    /** @return array<int, string> */
    private static function readFile(string $path): array
    {
        $text = is_file($path) ? file_get_contents($path) : false;
        if ($text === false && function_exists('base_path')) {
            $path = base_path($path);
            $text = is_file($path) ? file_get_contents($path) : false;
        }
        if ($text === false) {
            throw new InvalidArgumentException("JALALI_HOLIDAYS names a file that can't be read: $path");
        }

        $changes = json_decode($text, true);
        if (! is_array($changes) || $changes !== [] && array_is_list($changes)) {
            throw new InvalidArgumentException("$path must be a JSON object such as {\"1406-02-05\": \"Company anniversary\"}.");
        }

        return self::read($changes);
    }

    /**
     * @param  array<array-key, mixed>  $changes
     * @return array<int, string>
     */
    private static function read(array $changes): array
    {
        $read = [];
        foreach ($changes as $day => $name) {
            $date = JalaliDate::tryParse((string) $day);
            if ($date === null) {
                throw new InvalidArgumentException("The holiday \"$day\" isn't a Jalali date.");
            }
            if ($name !== null && ! is_string($name)) {
                throw new InvalidArgumentException("The holiday \"$day\" needs a name, or null to remove it.");
            }
            $read[$date->year * 10000 + $date->month * 100 + $date->day] = $name ?? '';
        }

        return $read;
    }
}
