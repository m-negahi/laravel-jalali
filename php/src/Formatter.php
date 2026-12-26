<?php

namespace Negahi\Jalali;

/**
 * Writes dates in a layout with the letters of PHP's date().
 *
 * @internal Use the format() methods of the dates.
 *
 * @phpstan-import-type Messages from Locales
 */
final class Formatter
{
    private const LETTERS = 'YyomnFMdjSlDwNzWtLQqHGhgisvuAaBeTIPOZcrU';

    /** The letters that show a time of day. */
    private const CLOCK = 'HGhgisvuAaBcrU';

    /** The letters that show the time zone. */
    private const ZONE = 'eTIPOZ';

    private const NUMERIC = 'YyomndjwNzWtLqHGhgisvuBUIZ';

    /** strftime's directives, as layouts. */
    private const DIRECTIVES = [
        'a' => 'D', 'A' => 'l', 'd' => 'd', 'e' => 'j', 'j' => 'z', 'u' => 'N', 'w' => 'w',
        'U' => 'W', 'V' => 'W', 'W' => 'W', 'b' => 'M', 'B' => 'F', 'h' => 'M', 'm' => 'm',
        'g' => 'y', 'G' => 'Y', 'y' => 'y', 'Y' => 'Y',
        'H' => 'H', 'I' => 'h', 'k' => 'G', 'l' => 'g', 'M' => 'i', 'p' => 'A', 'P' => 'a', 'S' => 's',
        'r' => 'h:i:s A', 'R' => 'H:i', 'T' => 'H:i:s', 'X' => 'H:i:s', 'z' => 'O', 'Z' => 'T',
        'c' => 'D j M H:i:s', 'D' => 'd/m/y', 'F' => 'Y-m-d', 's' => 'U', 'x' => 'd/m/y',
        'q' => 'q', 'Q' => 'Q', 'n' => "\n", 't' => "\t",
    ];

    /** How many layouts to keep, in case an application makes them from input. */
    private const KEPT = 128;

    /** @var array<string, list<string>> */
    private static array $tokens = [];

    /** @var array<string, bool> */
    private static array $timed = [];

    /**
     * Splits a layout into its letters and the text between them, which starts
     * with a null byte.
     *
     * @return list<string>
     */
    public static function tokens(string $layout): array
    {
        if (isset(self::$tokens[$layout])) {
            return self::$tokens[$layout];
        }
        if (count(self::$tokens) >= self::KEPT) {
            self::$tokens = self::$timed = [];
        }

        $tokens = [];
        $text = '';
        for ($i = 0, $length = strlen($layout); $i < $length; $i++) {
            $char = $layout[$i];
            $next = $layout[$i + 1] ?? '';
            $letters = [];
            if ($char === '\\' && $next !== '') {
                $text .= $next;
                $i++;
            } elseif ($char === '%' && $next === '%') {
                $text .= '%';
                $i++;
            } elseif ($char === '%' && isset(self::DIRECTIVES[$next])) {
                $letters = self::tokens(self::DIRECTIVES[$next]);
                $i++;
            } elseif (str_contains(self::LETTERS, $char)) {
                $letters = [$char];
            } else {
                $text .= $char;
            }

            foreach ($letters as $token) {
                if ($token[0] === "\0") {
                    $text .= substr($token, 1);

                    continue;
                }
                if ($text !== '') {
                    $tokens[] = "\0".$text;
                    $text = '';
                }
                $tokens[] = $token;
            }
        }
        if ($text !== '') {
            $tokens[] = "\0".$text;
        }

        return self::$tokens[$layout] = $tokens;
    }

    /** Whether a layout shows a time of day. */
    public static function hasClock(string $layout): bool
    {
        return self::shows($layout, self::CLOCK);
    }

    private static function shows(string $layout, string $letters): bool
    {
        foreach (self::tokens($layout) as $token) {
            if ($token[0] !== "\0" && str_contains($letters, $token)) {
                return true;
            }
        }

        return false;
    }

    public static function date(JalaliDate $date, string $layout, ?string $locale, bool $words = false): string
    {
        $tokens = self::tokens($layout);
        if (self::$timed[$layout] ??= self::shows($layout, self::CLOCK.self::ZONE)) {
            return self::write($tokens, $date, $date->startOfDay(), $locale, $words, midnight: true);
        }

        return self::write($tokens, $date, null, $locale, $words);
    }

    public static function dateTime(JalaliDateTime $time, string $layout, ?string $locale, bool $words = false): string
    {
        return self::write(self::tokens($layout), $time->date, $time, $locale, $words);
    }

    /** @param list<string> $tokens */
    private static function write(array $tokens, JalaliDate $date, ?JalaliDateTime $time, ?string $locale, bool $words, bool $midnight = false): string
    {
        $locale ??= Settings::get()->locale;
        $messages = Locales::messages($locale);
        if (! $words) {
            return self::letters($tokens, $date, $time, $messages, $locale, $midnight);
        }

        $text = '';
        foreach ($tokens as $i => $token) {
            if ($token === 'S') {
                // In words, the number before S already is an ordinal.
                if ($i > 0 && self::isNumeric($tokens[$i - 1])) {
                    continue;
                }
            }
            $part = self::letters([$token], $date, $time, $messages, $locale, $midnight);
            if (self::isNumeric($token)) {
                $part = Words::number((int) $part, $locale);
                if (($tokens[$i + 1] ?? '') === 'S') {
                    $part = Words::ordinal($part, $locale);
                }
            }
            $text .= $part;
        }

        return $text;
    }

    private static function isNumeric(string $token): bool
    {
        return $token[0] !== "\0" && str_contains(self::NUMERIC, $token);
    }

    /**
     * @param  list<string>  $tokens
     * @param  Messages  $messages
     * @param  bool  $midnight  Whether the clock shows 00:00 also on a day that skips it. The offset is then the one before the skip.
     */
    private static function letters(array $tokens, JalaliDate $date, ?JalaliDateTime $time, array $messages, string $locale, bool $midnight): string
    {
        $hour = $minute = $second = 0;
        if ($time !== null && ! $midnight) {
            $hour = $time->hour;
            $minute = $time->minute;
            $second = $time->second;
        }

        $text = '';
        foreach ($tokens as $token) {
            switch ($token) {
                case 'Y':
                case 'o':
                    $text .= $date->year > 999 ? $date->year : sprintf('%04d', $date->year);
                    break;
                case 'm':
                    $text .= $date->month < 10 ? '0'.$date->month : $date->month;
                    break;
                case 'd':
                    $text .= $date->day < 10 ? '0'.$date->day : $date->day;
                    break;
                case 'H':
                    $text .= $hour < 10 ? '0'.$hour : $hour;
                    break;
                case 'i':
                    $text .= $minute < 10 ? '0'.$minute : $minute;
                    break;
                case 's':
                    $text .= $second < 10 ? '0'.$second : $second;
                    break;
                case 'j':
                    $text .= $date->day;
                    break;
                case 'F':
                    $text .= $messages['months'][$date->month - 1];
                    break;
                case 'l':
                    $text .= $messages['weekdays'][$date->weekday()->value];
                    break;
                case 'n':
                    $text .= $date->month;
                    break;
                case 'y':
                    $text .= sprintf('%02d', $date->year % 100);
                    break;
                case 'M':
                    $text .= $messages['short_months'][$date->month - 1];
                    break;
                case 'D':
                    $text .= $messages['short_weekdays'][$date->weekday()->value];
                    break;
                case 'S':
                    $text .= self::ordinalSuffix($messages, $locale, $date->day);
                    break;
                case 'w':
                    $text .= $date->weekday()->value;
                    break;
                case 'N':
                    $text .= $date->weekday()->value + 1;
                    break;
                case 'z':
                    $text .= $date->dayOfYear();
                    break;
                case 'W':
                    $text .= $date->weekOfYear();
                    break;
                case 't':
                    $text .= $date->daysInMonth();
                    break;
                case 'L':
                    $text .= $date->isLeapYear() ? '1' : '0';
                    break;
                case 'q':
                    $text .= $date->quarter();
                    break;
                case 'Q':
                    $text .= $messages['seasons'][$date->quarter() - 1];
                    break;
                case 'G':
                    $text .= $hour;
                    break;
                case 'h':
                    $text .= sprintf('%02d', ($hour + 11) % 12 + 1);
                    break;
                case 'g':
                    $text .= ($hour + 11) % 12 + 1;
                    break;
                case 'a':
                    $text .= $messages[$hour >= 12 ? 'pm' : 'am'];
                    break;
                case 'A':
                    $text .= $messages[$hour >= 12 ? 'post_meridiem' : 'ante_meridiem'];
                    break;
                case 'u':
                case 'v':
                case 'B':
                case 'e':
                case 'T':
                case 'I':
                case 'U':
                    $text .= $time?->formatGregorian($token);
                    break;
                case 'Z':
                    $text .= self::seconds($date, $time, $midnight);
                    break;
                case 'P':
                    $text .= self::offset(self::seconds($date, $time, $midnight), ':');
                    break;
                case 'O':
                    $text .= self::offset(self::seconds($date, $time, $midnight), '');
                    break;
                case 'c':
                    $text .= sprintf('%04d-%02d-%02dT%02d:%02d:%02d', $date->year, $date->month, $date->day, $hour, $minute, $second)
                        .self::offset(self::seconds($date, $time, $midnight), ':');
                    break;
                case 'r':
                    $text .= $messages['short_weekdays'][$date->weekday()->value].'، '.$date->day.' '.$messages['months'][$date->month - 1]
                        .sprintf(' %04d %02d:%02d:%02d ', $date->year, $hour, $minute, $second).self::offset(self::seconds($date, $time, $midnight), ':');
                    break;
                default:
                    $text .= substr($token, 1);
            }
        }

        return $text;
    }

    private static function seconds(JalaliDate $date, ?JalaliDateTime $time, bool $midnight): int
    {
        return $midnight && $time !== null
            ? $date->toDays() * 86400 - $time->timestamp()
            : (int) $time?->formatGregorian('Z');
    }

    /** The offset from UTC, with the seconds that clocks had before zones, such as +03:25:44. */
    private static function offset(int $offset, string $separator): string
    {
        $seconds = abs($offset);
        $text = ($offset < 0 ? '-' : '+').sprintf('%02d', intdiv($seconds, 3600)).$separator.sprintf('%02d', intdiv($seconds, 60) % 60);

        return $seconds % 60 === 0 ? $text : $text.$separator.sprintf('%02d', $seconds % 60);
    }

    /** @param Messages $messages */
    private static function ordinalSuffix(array $messages, string $locale, int $day): string
    {
        if ($locale === 'en' && intdiv($day, 10) !== 1) {
            return [1 => 'st', 2 => 'nd', 3 => 'rd'][$day % 10] ?? $messages['ordinal'];
        }

        return $messages['ordinal'];
    }
}
