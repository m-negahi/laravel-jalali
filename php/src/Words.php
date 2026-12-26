<?php

namespace Negahi\Jalali;

/**
 * Digits, and numbers in words.
 *
 * @internal Use the methods of Jalali.
 */
final class Words
{
    private const LATIN = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'];

    private const PERSIAN = ['۰', '۱', '۲', '۳', '۴', '۵', '۶', '۷', '۸', '۹'];

    private const ARABIC = ['٠', '١', '٢', '٣', '٤', '٥', '٦', '٧', '٨', '٩'];

    private const TO_LATIN = [
        '۰' => '0', '۱' => '1', '۲' => '2', '۳' => '3', '۴' => '4', '۵' => '5', '۶' => '6', '۷' => '7', '۸' => '8', '۹' => '9',
        '٠' => '0', '١' => '1', '٢' => '2', '٣' => '3', '٤' => '4', '٥' => '5', '٦' => '6', '٧' => '7', '٨' => '8', '٩' => '9',
    ];

    private const FA = [
        'zero' => 'صفر', 'minus' => 'منفی', 'and' => ' و ', 'tens_join' => ' و ',
        'ones' => [
            'یک', 'دو', 'سه', 'چهار', 'پنج', 'شش', 'هفت', 'هشت', 'نه', 'ده',
            'یازده', 'دوازده', 'سیزده', 'چهارده', 'پانزده', 'شانزده', 'هفده', 'هجده', 'نوزده',
        ],
        'tens' => ['بیست', 'سی', 'چهل', 'پنجاه', 'شصت', 'هفتاد', 'هشتاد', 'نود'],
        'hundreds' => ['صد', 'دویست', 'سیصد', 'چهارصد', 'پانصد', 'ششصد', 'هفتصد', 'هشتصد', 'نهصد'],
        'scales' => ['', ' هزار', ' میلیون', ' میلیارد', ' تریلیون', ' کوادریلیون', ' کوینتیلیون'],
    ];

    private const EN = [
        'zero' => 'zero', 'minus' => 'minus', 'and' => ' ', 'tens_join' => '-',
        'ones' => [
            'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine', 'ten',
            'eleven', 'twelve', 'thirteen', 'fourteen', 'fifteen', 'sixteen', 'seventeen', 'eighteen', 'nineteen',
        ],
        'tens' => ['twenty', 'thirty', 'forty', 'fifty', 'sixty', 'seventy', 'eighty', 'ninety'],
        'hundreds' => [
            'one hundred', 'two hundred', 'three hundred', 'four hundred', 'five hundred',
            'six hundred', 'seven hundred', 'eight hundred', 'nine hundred',
        ],
        'scales' => ['', ' thousand', ' million', ' billion', ' trillion', ' quadrillion', ' quintillion'],
    ];

    public static function toPersianDigits(string $text): string
    {
        return str_replace([...self::LATIN, ...self::ARABIC], [...self::PERSIAN, ...self::PERSIAN], $text);
    }

    public static function toArabicDigits(string $text): string
    {
        return str_replace([...self::LATIN, ...self::PERSIAN], [...self::ARABIC, ...self::ARABIC], $text);
    }

    public static function toLatinDigits(string $text): string
    {
        return strtr($text, self::TO_LATIN);
    }

    public static function number(int $number, string $locale): string
    {
        $words = $locale === 'en' ? self::EN : self::FA;
        if ($number === 0) {
            return $words['zero'];
        }

        // The digits of the text, because the smallest integer has no positive one.
        $groups = [];
        foreach (array_reverse(str_split(strrev(ltrim((string) $number, '-')), 3), true) as $scale => $digits) {
            if (($group = (int) strrev($digits)) > 0) {
                $groups[] = self::group($words, $group).$words['scales'][$scale];
            }
        }

        return ($number < 0 ? $words['minus'].' ' : '').implode($words['and'], $groups);
    }

    /** @param self::FA|self::EN $words */
    private static function group(array $words, int $number): string
    {
        $parts = [];
        if ($number >= 100) {
            $parts[] = $words['hundreds'][intdiv($number, 100) - 1];
            $number %= 100;
        }
        if ($number >= 20) {
            $parts[] = $words['tens'][intdiv($number, 10) - 2]
                .($number % 10 === 0 ? '' : $words['tens_join'].$words['ones'][$number % 10 - 1]);
        } elseif ($number > 0) {
            $parts[] = $words['ones'][$number - 1];
        }

        return implode($words['and'], $parts);
    }

    /** Turns a number in words into its ordinal, such as "سوم" or "twenty-first". */
    public static function ordinal(string $words, string $locale): string
    {
        if ($locale === 'en') {
            foreach ([
                'one' => 'first', 'two' => 'second', 'three' => 'third', 'five' => 'fifth',
                'eight' => 'eighth', 'nine' => 'ninth', 'twelve' => 'twelfth', 'y' => 'ieth',
            ] as $end => $ordinal) {
                if (str_ends_with($words, $end)) {
                    return substr($words, 0, -strlen($end)).$ordinal;
                }
            }

            return $words.'th';
        }

        return match (true) {
            str_ends_with($words, 'سه') => substr($words, 0, -strlen('سه')).'سوم',
            str_ends_with($words, 'سی') => $words."\u{200c}ام",
            default => $words.'م',
        };
    }
}
