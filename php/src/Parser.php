<?php

namespace Negahi\Jalali;

use DateTimeZone;

/**
 * Reads dates from text. Every method returns null for text that isn't a date.
 *
 * @internal Use the parse() methods of the dates.
 *
 * @phpstan-import-type Messages from Locales
 */
final class Parser
{
    /**
     * The last year that text may hold. A later one is a Gregorian date in a field
     * for a Jalali one, such as what a browser's date input sends.
     */
    public const LAST_YEAR = 1699;

    /**
     * The time after a date. Digits are [0-9], because \d has those of every script in a
     * pattern for UTF-8. The groups are 1 for the hour, 2 the minute, 3 the second, 4 its
     * fraction, and 5 the offset.
     */
    private const TIME = '(?:(?:[ Tt,\-]|،)(?:[ \-,]|،)*([0-9]{1,2}):([0-9][0-9])(?::([0-9][0-9])(?:\.([0-9]{1,9}))?)?(?: ?([Zz]|[+-][0-9][0-9](?::?[0-9][0-9](?::?[0-9][0-9])?)?))?)?\z/';

    private const SPACES = '/[\x{9}-\x{d}\x{20}\x{85}\x{a0}\x{1680}\x{2000}-\x{200a}\x{200c}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}]+/u';

    /** @var array<string, array<string, array{string, array<string, int>}>> By the default language. */
    private static array $names = [];

    /** @var array<string, array{string, list<string>}|null> */
    private static array $layouts = [];

    public static function forgetNames(): void
    {
        self::$names = self::$layouts = [];
    }

    /** Reads a date, or a date and time when the text has one. */
    public static function read(string $text, ?DateTimeZone $timezone = null): JalaliDate|JalaliDateTime|null
    {
        // Most text is plain, such as 1405/10/05 14:30, and needs no other form.
        $latin = preg_match('/^[\x20-\x7e]*\z/', $text) === 1 ? $text : Words::toLatinDigits($text);
        if (preg_match('/^([0-9]{4})([-\/.])([0-9]{1,2})\2([0-9]{1,2})'.self::TIME, $latin, $match) === 1) {
            return self::build((int) $match[1], (int) $match[3], (int) $match[4], array_slice($match, 5), $timezone);
        }

        $text = self::normalize($latin);
        if ($text === null || $text === '') {
            return null;
        }

        [$weekday] = self::names('weekdays');
        [$month, $months] = self::names('months');
        $pattern = "/^(?>$weekday(?:،|,)? ?)?+"
            ."(?|([0-9]{4})(?|([-\/.])([0-9]{1,2})\\2| ?()($month)(?: ?ماه)? ?)([0-9]{1,2})|([0-9]{1,2}+) ?()($month)(?: ?ماه)? ?([0-9]{4}))"
            .self::TIME.'u';
        if (preg_match($pattern, $text, $match) !== 1) {
            return null;
        }

        [$year, $day] = strlen($match[1]) === 4 ? [$match[1], $match[4]] : [$match[4], $match[1]];
        $month = $match[2] === '' ? $months[self::lower($match[3])] ?? 0 : (int) $match[3];

        return self::build((int) $year, $month, (int) $day, array_values(array_slice($match, 5)), $timezone);
    }

    /**
     * Reads the text of a form or JSON, which may be in the format of the settings, such as
     * "05/10/1405" for "d/m/Y".
     */
    public static function field(string $text): JalaliDate|JalaliDateTime|null
    {
        $settings = Settings::get();
        foreach ([$settings->dateFormat => 'Y-m-d', $settings->dateTimeFormat => 'Y-m-d H:i:s'] as $layout => $usual) {
            if ($layout !== $usual && ($time = self::format($layout, $text)) !== null) {
                return Formatter::hasClock($layout) ? $time : $time->date;
            }
        }

        return self::read($text);
    }

    /** @param list<string> $clock The groups of TIME. */
    private static function build(int $year, int $month, int $day, array $clock, ?DateTimeZone $timezone): JalaliDate|JalaliDateTime|null
    {
        if ($year > self::LAST_YEAR || ! Calendar::isValid($year, $month, $day)) {
            return null;
        }
        $date = JalaliDate::fromDays(Calendar::toDays($year, $month, $day));
        if ($clock === []) {
            return $date;
        }

        $offset = self::offset($clock[4] ?? '');

        return $offset === false ? null : self::at(
            $date, (int) $clock[0], (int) $clock[1], (int) ($clock[2] ?? 0), self::microseconds($clock[3] ?? ''), $offset, $timezone,
        );
    }

    private static function at(JalaliDate $date, int $hour, int $minute, int $second, int $microsecond, ?int $offset, ?DateTimeZone $timezone): ?JalaliDateTime
    {
        if ($hour > 23 || $minute > 59 || $second > 59) {
            return null;
        }

        $timezone ??= Settings::get()->timezone;
        if ($offset === null) {
            return JalaliDateTime::at($date, $hour, $minute, $second, $microsecond, $timezone);
        }

        return self::moment($date->toDays() * 86400 + $hour * 3600 + $minute * 60 + $second - $offset, $microsecond, $timezone);
    }

    /** The moment, or null when it is outside the calendar. */
    private static function moment(int $seconds, int $microsecond, DateTimeZone $timezone): ?JalaliDateTime
    {
        try {
            return JalaliDateTime::moment($seconds, $microsecond, $timezone);
        } catch (InvalidDateException) {
            return null;
        }
    }

    private static function microseconds(string $fraction): int
    {
        return $fraction === '' ? 0 : (int) substr(str_pad($fraction, 6, '0'), 0, 6);
    }

    /** Reads Z, +03:30, +0330, +03, or +03:25:44 as seconds: null for no offset, and false for a wrong one. */
    private static function offset(string $text): int|false|null
    {
        if ($text === '') {
            return null;
        }
        if ($text === 'Z' || $text === 'z') {
            return 0;
        }

        [$hours, $minutes, $seconds] = array_map(intval(...), str_split(str_replace(':', '', substr($text, 1)), 2)) + [0, 0, 0];
        if ($hours > 14 || $minutes > 59 || $seconds > 59) {
            return false;
        }

        return ($text[0] === '-' ? -1 : 1) * ($hours * 3600 + $minutes * 60 + $seconds);
    }

    /** Reads text in exactly one layout. */
    public static function format(string $layout, string $text, ?DateTimeZone $timezone = null): ?JalaliDateTime
    {
        if (count(self::$layouts) > 128) {
            self::$layouts = [];
        }
        $compiled = array_key_exists($layout, self::$layouts)
            ? self::$layouts[$layout]
            : self::$layouts[$layout] = self::compile($layout);
        $text = $compiled === null ? null : self::normalize($text);
        if ($compiled === null || $text === null || preg_match($compiled[0], $text, $match) !== 1) {
            return null;
        }

        $year = $hour = $minute = $second = $microsecond = 0;
        $month = $day = 1;
        $twelve = false;
        $afternoon = $offset = null;
        foreach ($compiled[1] as $i => $letter) {
            $value = $match[$i + 1] ?? '';
            switch ($letter) {
                case 'Y':
                case 'o':
                    $year = (int) $value;
                    break;
                case 'y':
                    $year = (int) $value + ((int) $value >= 50 ? 1300 : 1400);
                    break;
                case 'm':
                case 'n':
                    $month = (int) $value;
                    break;
                case 'F':
                    $month = self::names('months')[1][self::lower($value)] ?? 0;
                    break;
                case 'M':
                    $month = self::names('short_months')[1][self::lower($value)] ?? 0;
                    break;
                case 'd':
                case 'j':
                    $day = (int) $value;
                    break;
                case 'h':
                case 'g':
                    $twelve = true;
                    $hour = (int) $value;
                    if ($hour < 1 || $hour > 12) {
                        return null;
                    }
                    break;
                case 'H':
                case 'G':
                    $hour = (int) $value;
                    break;
                case 'i':
                    $minute = (int) $value;
                    break;
                case 's':
                    $second = (int) $value;
                    break;
                case 'u':
                case 'v':
                    $microsecond = self::microseconds($value);
                    break;
                case 'a':
                case 'A':
                    $half = self::names('meridiem')[1][self::lower($value)] ?? 0;
                    if ($half === 0) {
                        return null;
                    }
                    $afternoon = $half === 2;
                    break;
                case 'P':
                case 'O':
                    $offset = self::offset($value);
                    if ($offset === false) {
                        return null;
                    }
                    break;
                case 'U':
                    $seconds = filter_var(preg_replace('/^([+-]?)0+(?=[0-9])/', '$1', $value), FILTER_VALIDATE_INT);

                    return $seconds === false ? null : self::moment($seconds, 0, $timezone ?? Settings::get()->timezone);
            }
        }

        if ($twelve) {
            if ($afternoon === null) {
                return null;
            }
            $hour = $hour % 12 + ($afternoon ? 12 : 0);
        }
        if ($year > self::LAST_YEAR || ! Calendar::isValid($year, $month, $day)) {
            return null;
        }

        return self::at(
            JalaliDate::fromDays(Calendar::toDays($year, $month, $day)), $hour, $minute, $second, $microsecond, $offset, $timezone,
        );
    }

    /**
     * Turns a layout into a pattern and the letters of its groups. No letter gives
     * back text that it has read.
     *
     * @return array{string, list<string>}|null
     */
    private static function compile(string $layout): ?array
    {
        $pattern = '';
        $letters = [];
        $tokens = Formatter::tokens($layout);
        $last = count($tokens) - 1;
        foreach ($tokens as $i => $token) {
            if ($token[0] === "\0") {
                $literal = self::collapse(substr($token, 1));
                if ($literal === null) {
                    return null;
                }
                // The text is trimmed too.
                $literal = $i === 0 ? ltrim($literal, ' ') : $literal;
                $literal = $i === $last ? rtrim($literal, ' ') : $literal;
                $pattern .= '(?i:'.preg_quote($literal, '/').')';

                continue;
            }

            $group = match ($token) {
                'Y', 'o' => '[0-9]{4}',
                'y', 'i', 's' => '[0-9][0-9]',
                'm', 'n', 'd', 'j', 'H', 'G', 'h', 'g' => '[0-9]{1,2}+',
                'u', 'v' => '[0-9]{1,9}+',
                'F' => self::names('months')[0],
                'M' => self::names('short_months')[0],
                'l' => self::names('weekdays')[0],
                'D' => self::names('short_weekdays')[0],
                'a', 'A' => self::names('meridiem')[0],
                'S' => '(?:'.self::names('ordinal')[0].')?+',
                'P', 'O' => '[Zz]|[+-][0-9][0-9](?>(?::?[0-9][0-9]){1,2}|\z)',
                'U' => '[+-]?[0-9]++\z',
                default => null,
            };
            if ($group === null) {
                return null;
            }
            $pattern .= "($group)";
            $letters[] = $token;
        }

        return ["/^$pattern\\z/u", $letters];
    }

    /**
     * A pattern of the names that any language writes, the longest first, and the
     * position of each from 1. A name of different months is the one of the default
     * language, or 0 when that language doesn't have it or has it twice.
     *
     * @return array{string, array<string, int>}
     */
    private static function names(string $kind): array
    {
        $default = Settings::get()->locale;
        if (isset(self::$names[$default][$kind])) {
            return self::$names[$default][$kind];
        }

        $positions = self::positions(Locales::messages($default), $kind);
        $own = $positions;
        foreach (Locales::all() as $messages) {
            foreach (self::positions($messages, $kind) as $name => $position) {
                if (! isset($own[$name])) {
                    $positions[$name] = ($positions[$name] ?? $position) === $position ? $position : 0;
                }
            }
        }
        uksort($positions, static fn (int|string $a, int|string $b): int => strlen((string) $b) <=> strlen((string) $a));
        $names = array_map(static fn (int|string $name): string => preg_quote((string) $name, '/'), array_keys($positions));

        return self::$names[$default][$kind] = ['(?>(?i:'.implode('|', $names).'))', $positions];
    }

    /**
     * The names of one language as normalize() leaves them, and the position of each, or 0 for a name that it has twice.
     *
     * @param  Messages  $messages
     * @return array<string, int>
     */
    private static function positions(array $messages, string $kind): array
    {
        $positions = [];
        foreach (self::namesOf($messages, $kind) as $i => $name) {
            $name = self::lower((string) self::normalize($name, false));
            // People write "پنج شنبه" and "پنجشنبه" alike.
            $spellings = $kind === 'weekdays' && preg_match('/^(.+?) ?شنبه\z/u', $name, $match) === 1
                ? ["$match[1] شنبه", "$match[1]شنبه"]
                : [$name];
            foreach ($spellings as $spelling) {
                if ($spelling !== '') {
                    $position = $kind === 'meridiem' ? $i % 2 + 1 : $i + 1;
                    $positions[$spelling] = ($positions[$spelling] ?? $position) === $position ? $position : 0;
                }
            }
        }

        return $positions;
    }

    /**
     * @param  Messages  $messages
     * @return list<string>
     */
    private static function namesOf(array $messages, string $kind): array
    {
        return match ($kind) {
            'months' => $messages['months'],
            'short_months' => $messages['short_months'],
            'weekdays' => $messages['weekdays'],
            'short_weekdays' => $messages['short_weekdays'],
            'ordinal' => [$messages['ordinal'], 'st', 'nd', 'rd', 'th'],
            // Before and after noon in turn.
            default => [$messages['am'], $messages['pm'], $messages['ante_meridiem'], $messages['post_meridiem'], 'am', 'pm'],
        };
    }

    private static function lower(string $text): string
    {
        return mb_strtolower($text, 'UTF-8');
    }

    /**
     * Makes the ways to type the same text equal: digits, the Arabic letters that some
     * keyboards type for ی and ک, half-spaces, runs of spaces, vowel marks, and the
     * marks of a direction that copied text has. It
     * returns null for text that isn't UTF-8.
     */
    public static function normalize(string $text, bool $trim = true): ?string
    {
        $text = self::collapse($text);

        return $text !== null && $trim ? trim($text, ' ') : $text;
    }

    private static function collapse(string $text): ?string
    {
        if (preg_match('/[^\x20-\x7e]/', $text) === 1) {
            $text = str_replace(['ي', 'ى', 'ك', 'آ', 'İ'], ['ی', 'ی', 'ک', 'ا', 'i'], Words::toLatinDigits($text));
            $text = preg_replace('/[\p{Mn}\x{61c}\x{200e}\x{200f}\x{202a}-\x{202e}\x{2066}-\x{2069}\x{feff}]+/u', '', $text);
            if ($text === null) {
                return null;
            }

            return preg_replace(self::SPACES, ' ', $text);
        }

        return str_contains($text, '  ') ? preg_replace('/ +/', ' ', $text) : $text;
    }
}
