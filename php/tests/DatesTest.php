<?php

namespace Negahi\Jalali\Tests;

use Carbon\Carbon;
use DateTimeImmutable;
use DateTimeZone;
use InvalidArgumentException;
use Negahi\Jalali\InvalidDateException;
use Negahi\Jalali\Jalali;
use Negahi\Jalali\JalaliDate;
use Negahi\Jalali\JalaliDateTime;
use Negahi\Jalali\Locales;
use Negahi\Jalali\Period;
use Negahi\Jalali\Weekday;
use PHPUnit\Framework\Attributes\DataProvider;

final class DatesTest extends TestCase
{
    public function test_conversions(): void
    {
        $this->assertSame('2026-12-26', self::d(1405, 10, 5)->toGregorian());
        $this->assertEquals(self::d(1403, 12, 30), JalaliDate::fromGregorian('2025-03-20'));
        $this->assertSame([2026, 12, 26], Jalali::toGregorian(1405, 10, 5));
        $this->assertSame([1403, 12, 30], Jalali::toJalali(2025, 3, 20));

        // 21:00 UTC is already the next day in Tehran.
        $evening = Carbon::parse('2026-12-25 21:00:00', 'UTC');
        $this->assertEquals(self::d(1405, 10, 5), JalaliDate::from($evening));
        $this->assertEquals(self::d(1405, 10, 4), JalaliDateTime::fromLocal($evening)->date);
        $this->assertSame('1405-10-05 00:30:00', jalali($evening)->toJalali());
        $this->assertSame('2026-12-25T21:00:00+00:00', jalali($evening)->toCarbon()->toIso8601String());
        $this->assertSame($evening->getTimestamp(), jalali($evening)->timestamp());
    }

    #[DataProvider('wrongDates')]
    public function test_a_day_that_does_not_exist_is_an_error(callable $make): void
    {
        $this->expectException(InvalidDateException::class);
        $make();
    }

    public static function wrongDates(): array
    {
        return [
            [fn () => JalaliDate::of(1404, 12, 30)],
            [fn () => JalaliDate::of(1405, 0, 30)],
            [fn () => JalaliDate::of(0, 1, 1)],
            [fn () => JalaliDate::of(9378, 10, 11)],
            [fn () => JalaliDateTime::of(1405, 7, 31)],
            [fn () => JalaliDateTime::of(1405, 7, 1, 24)],
            [fn () => Jalali::toGregorian(1404, 12, 30)],
            [fn () => Jalali::toJalali(2026, 2, 30)],
            [fn () => Jalali::toJalali(621, 1, 1)],
            [fn () => Jalali::toJalali(26, 1, 1)],
            [fn () => JalaliDate::fromGregorian('2026-02-30')],
            [fn () => JalaliDate::fromGregorian('1405')],
            [fn () => JalaliDateTime::fromGregorian('tomorrow')],
            [fn () => JalaliDateTime::fromGregorian('2026-02-30 10:00:00')],
            [fn () => JalaliDate::of(9377, 10, 11)->addYears(1)],
            [fn () => JalaliDate::of(1, 1, 1)->addDays(-1)],
            [fn () => self::at('1405-10-05')->withTimeString('24:00')],
            [fn () => self::at('1405-10-05')->withTimeString('x')],
        ];
    }

    public function test_months_and_years_stop_at_the_end_of_a_shorter_month(): void
    {
        $this->assertEquals(self::d(1405, 7, 30), self::d(1405, 6, 31)->addMonths(1));
        $this->assertEquals(self::d(1405, 7, 30), self::d(1405, 6, 31)->withMonth(7));
        $this->assertEquals(self::d(1404, 12, 29), self::d(1403, 12, 30)->addYears(1));
        $this->assertEquals(self::d(1404, 12, 29), self::d(1405, 1, 31)->addMonths(-1));
        $this->assertEquals(self::d(1402, 12, 15), self::d(1405, 1, 15)->addMonths(-25));
        $this->assertEquals(self::d(1404, 12, 29), self::d(1404, 12, 1)->withDay(31));

        // The fraction of a second stays.
        $moment = jalali(new DateTimeImmutable('2026-01-01 10:00:00.123456 UTC'));
        $this->assertSame('123456', $moment->addMonths(1)->addSeconds(-5)->format('u'));
        $this->assertSame('123', $moment->format('v'));
    }

    public function test_midnights_that_the_clock_skips_or_repeats(): void
    {
        $skipped = self::d(1401, 1, 2);
        $this->assertSame('1401-01-02 01:00 +04:30', $skipped->startOfDay()->format('Y-m-d H:i P'));
        $this->assertSame('1401-01-02T00:00:00+03:30 1647894600', $skipped->format('c U'));
        $this->assertSame('1401-01-01 23:59:59 +03:30', $skipped->addDays(-1)->endOfDay()->format('Y-m-d H:i:s P'));
        $this->assertEquals($skipped, self::at('1401-01-01 00:00')->addDays(1)->date);
        $this->assertSame(2, self::at('1401-01-01 12:00')->diffInDays(self::at('1401-01-03 12:00')));

        $repeated = self::d(1401, 6, 30);
        $this->assertSame('23:30 +04:30', $repeated->at(23, 30)->format('H:i P'));
        $this->assertSame('1401-06-30 23:59:59 +03:30', $repeated->endOfDay()->format('Y-m-d H:i:s P'));
        $this->assertSame('999999', $repeated->endOfDay()->format('u'));
    }

    public function test_differences_count_whole_units(): void
    {
        $from = self::d(1405, 7, 30);
        $this->assertSame(0, $from->diffInMonths(self::d(1405, 8, 1)));
        $this->assertSame(1, $from->diffInMonths(self::d(1405, 8, 30)));
        $this->assertSame(0, $from->diffInMonths(self::d(1405, 7, 1)));
        $this->assertSame(-1, $from->diffInMonths(self::d(1405, 6, 30)));
        $this->assertSame(1, $from->diffInYears(self::d(1407, 7, 29)));
        $this->assertSame(-2, $from->diffInDays(self::d(1405, 7, 28)));
        $this->assertSame(1, self::at('1405-10-05 14:00')->diffInDays(self::at('1405-10-07 13:59')));
        $this->assertSame(0, self::at('1405-10-05 14:00')->diffInMonths(self::at('1405-11-05 13:59')));

        $late = jalali(new DateTimeImmutable('2026-01-01 10:00:00.9'));
        $early = jalali(new DateTimeImmutable('2026-01-01 10:00:02.1'));
        $this->assertSame(1, $late->diffInSeconds($early));
        $this->assertSame(-1, $early->diffInSeconds($late));
        $this->assertSame(0, $late->diffInSeconds(jalali(new DateTimeImmutable('2026-01-01 10:00:01.1'))));
    }

    public function test_comparisons(): void
    {
        $a = self::d(1405, 9, 30);
        $b = self::d(1405, 10, 5);
        $this->assertTrue($a < $b && $a != $b && $a->isBefore($b) && $b->isAfter($a) && ! $a->equals($b));
        $this->assertTrue($a == self::d(1405, 9, 30));
        $this->assertTrue($a->isBetween($b, $a) && ! $a->isBetween($b, $b));

        $early = self::at('1405-10-05 10:00');
        $late = self::at('1405-10-05 14:00');
        $this->assertTrue($early < $late);
        $this->assertTrue($early->inTimezone('UTC')->equals($early));
        $this->assertTrue($early->isSameDay($late) && $early->isSameAs('Y-m', $late));
        $this->assertSame($early, $early->min($late));
        $this->assertSame($late, $early->max($late));
        $this->assertSame($late, $late->addHours(1)->closest($early, $late));
        $this->assertSame($early, $late->addHours(1)->farthest($early, $late));
    }

    public function test_a_date_never_changes(): void
    {
        $carbon = Carbon::parse('2026-12-26 10:00:00');
        $date = jalali($carbon);
        $date->addDays(5)->startOfMonth();
        $carbon->addYear();
        $this->assertSame('1405-10-05 13:30:00', $date->toJalali());
        $this->assertEquals($date, unserialize(serialize($date)));
        $this->assertEquals($date->date, unserialize(serialize($date->date)));
    }

    public function test_format(): void
    {
        $moment = self::at('1405-10-05 14:30:09');
        foreach ([
            'Y/m/d H:i' => '1405/10/05 14:30',
            'l j F Y' => 'شنبه 5 دی 1405',
            '\Y Y' => 'Y 1405',
            '%d %B %Y' => '05 دی 1405',
            '%H:%M %z 100%' => '14:30 +0330 100%',
            '%% %!' => '% %!',
            'c' => '1405-10-05T14:30:09+03:30',
            'r' => 'ش، 5 دی 1405 14:30:09 +03:30',
            'g:i a' => '2:30 ب ظ',
            'j F سال Y، ساعت H:i' => '5 دی سال 1405، ساعت 14:30',
            '' => '',
        ] as $layout => $text) {
            $this->assertSame($text, $moment->format($layout));
        }
        $this->assertSame('Saturday 5th Dey 1405 2:30 pm', $moment->format('l jS F Y g:i a', 'en'));
        $this->assertSame('Sat, Dey 5', $moment->format('D, M j', 'en'));
        $this->assertSame('5 جدی', $moment->format('j F', 'fa_AF'));
        $this->assertSame('5 جدی', $moment->format('j F', 'fa-AF'));
        $this->assertSame('شنبه پنجم دی یک هزار و چهارصد و پنج', $moment->formatWord('l jS F Y'));
        $this->assertSame('سوم خرداد', self::d(1405, 3, 3)->formatWord('jS F'));
        $this->assertSame('سی‌ام خرداد', self::d(1405, 3, 30)->formatWord('jS F'));
        $this->assertSame('twenty-first Dey', $moment->withDay(21)->formatWord('jS F', 'en'));
        $this->assertSame('23rd', $moment->withDay(23)->format('jS', 'en'));
        $this->assertSame('13th', $moment->withDay(13)->format('jS', 'en'));
        $this->assertSame('2026-12-26 14:30:09', $moment->formatGregorian('Y-m-d H:i:s'));
        $this->assertSame('دی', $moment->monthName());
        $this->assertSame('شنبه', $moment->weekday()->label());
        $this->assertSame(Weekday::Saturday, $moment->weekday());
        $this->assertSame(6, $moment->weekday()->toDayOfWeek());
        $this->assertSame('+0330 Asia/Tehran 12600', self::d(1405, 10, 5)->format('T e Z'));
    }

    public function test_numbers_in_words_and_digits(): void
    {
        $this->assertSame('صفر', Jalali::numberToWords(0));
        $this->assertSame('دوازده میلیون و پانصد هزار', Jalali::numberToWords(12_500_000));
        $this->assertSame('minus one million twenty-one', Jalali::numberToWords(-1_000_021, 'en'));
        $this->assertStringStartsWith('minus nine quintillion two hundred', Jalali::numberToWords(PHP_INT_MIN, 'en'));
        $this->assertStringEndsWith('eight hundred eight', Jalali::numberToWords(PHP_INT_MIN, 'en'));
        $this->assertSame('۱۴۰۵/۱۰', Jalali::toPersianDigits('1405/١٠'));
        $this->assertSame('١٤٠٥', Jalali::toArabicDigits(1405));
        $this->assertSame('1405/10/5', Jalali::toLatinDigits('۱۴۰۵/١٠/5'));
    }

    public function test_parse(): void
    {
        foreach ([
            '1405-10-05' => '1405-10-05 00:00:00',
            '1405/10/5 9:05' => '1405-10-05 09:05:00',
            '  1405/10/5   9:05 ' => '1405-10-05 09:05:00',
            '۱۴۰۵/۱۰/۰۵ ۱۴:۳۰:۰۹' => '1405-10-05 14:30:09',
            '١٤٠٥.١٠.٠٥' => '1405-10-05 00:00:00',
            '1405-10-05T14:30:00+03:30' => '1405-10-05 14:30:00',
            '1405-10-05T14:30:00+0330' => '1405-10-05 14:30:00',
            '1405-10-05T11:00:00Z' => '1405-10-05 14:30:00',
            '1405-10-05 14:00 +03' => '1405-10-05 14:30:00',
            '5 دی 1405' => '1405-10-05 00:00:00',
            'شنبه، ۵ دي ۱۴۰۵ - ۱۴:۳۰' => '1405-10-05 14:30:00',
            'یکشنبه 6 دی 1405' => '1405-10-06 00:00:00',
            'سه‌شنبه 8 دی 1405' => '1405-10-08 00:00:00',
            '1405 دی 5' => '1405-10-05 00:00:00',
            '5 Dey 1405' => '1405-10-05 00:00:00',
            '5 DEY 1405' => '1405-10-05 00:00:00',
            '5 جدی 1405' => '1405-10-05 00:00:00',
            'پنجشنبه 10 دی 1405' => '1405-10-10 00:00:00',
            'پنج شنبه 10 دی 1405' => '1405-10-10 00:00:00',
            'یک‌شنبه 6 دی 1405' => '1405-10-06 00:00:00',
            'چهار شنبه 9 دی 1405' => '1405-10-09 00:00:00',
            '5 دی ماه 1405' => '1405-10-05 00:00:00',
            '5 اذر 1405' => '1405-09-05 00:00:00',
            '5 آبان 1405' => '1405-08-05 00:00:00',
            "\u{200f}1405/10/05\u{202c}" => '1405-10-05 00:00:00',
            "\u{feff}\u{2066}۵ دی ۱۴۰۵\u{2069}" => '1405-10-05 00:00:00',
            '1405-10-05t14:30:00z' => '1405-10-05 18:00:00',
            '1405-10-05 14:30:00+03:30:30' => '1405-10-05 14:29:30',
        ] as $text => $date) {
            $this->assertSame($date, self::at($text)->toJalali(), $text);
        }
        $this->assertSame('123456', self::at('1405-10-05 14:30:00.1234569')->format('u'));
        $this->assertSame('1405-10-05 14:30 +0000', JalaliDateTime::parse('1405-10-05 14:30', 'UTC')->format('Y-m-d H:i O'));

        foreach ([
            '', ' ', 'abc', '1405', '1405-10', '1405-13-01', '1404-12-30', '1405-07-31', '1405/10-05', '1405-10-05 25:00',
            '1405-10-05 14', '1405-10-05 14:3', '1405-10-05x', '1405-10-0514:30', '05-10-1405', "1405-10-05\n14",
            '1405-10-05 14:30+15:00', '1405-10-05 14:30+03:60', '1405-10-05 14:30+03:30:60', '99999-01-01', '1405-10-05 23:59:60', '1405-10-05 14:30+03:', "\xff", "1405-10-05 \xff", '5 دی 05',
            // Digits of another script, which must not cut the number short.
            '1405-10-1५', '1405-1２-08', '1405-10-05 1५:30',
            // Outside the calendar once the offset is taken off.
            '0001-01-01 00:00+14:00',
            // A Gregorian date, as a browser's date input sends.
            '2026-12-26',
        ] as $text) {
            $this->assertNull(JalaliDateTime::tryParse($text), $text);
            $this->assertNull(JalaliDate::tryParse($text), $text);
        }
        $this->assertNull(JalaliDate::tryParse('1405-10-05 14:30'));
    }

    #[DataProvider('layouts')]
    public function test_parse_format(string $layout, string $text, ?string $date): void
    {
        $parsed = JalaliDateTime::tryParseFormat($layout, $text);
        $this->assertSame($date, $parsed === null ? null : $parsed->toJalali());
    }

    public static function layouts(): array
    {
        return [
            ['d/m/Y', '05/10/1405', '1405-10-05 00:00:00'],
            ['y/m/d', '05/10/05', '1405-10-05 00:00:00'],
            ['y/m/d', '70/05/12', '1370-05-12 00:00:00'],
            ['Y/m', '1405/10', '1405-10-01 00:00:00'],
            ['Ymd', '14051005', '1405-10-05 00:00:00'],
            ['l j F Y', 'شنبه ۵ دی ۱۴۰۵', '1405-10-05 00:00:00'],
            ['l jS F Y', 'Saturday 5th Dey 1405', '1405-10-05 00:00:00'],
            ['j M Y', '5 مهر 1405', '1405-07-05 00:00:00'],
            ['g:i a Y/m/d', '12:05 ق ظ 1405/10/05', '1405-10-05 00:05:00'],
            ['Y/m/d h:i A', '1405/10/05 02:05 بعد از ظهر', '1405-10-05 14:05:00'],
            ['%Y-%m-%d', '1405-10-05', '1405-10-05 00:00:00'],
            ['Y-m-d H:i P', '1405-10-05 11:00 Z', '1405-10-05 14:30:00'],
            ['Y.m.d', '1405.10.05', '1405-10-05 00:00:00'],
            ['Y.m.d', '1405-10-05', null],
            ['U', '1798227000', '1405-10-04 23:00:00'],
            ['U', '99999999999999999999', null],
            ['U', '9223372036854775807', null],
            ['U', '253402300800', null],
            ['Y/m/d', '1405/1２/08', null],
            ['c', '1405-10-05T14:30:00+03:30', null],
            ['H:i', '14:30', null],
            ['Y/m/d g:i', '1405/10/05 2:30', null],
            ['Y/m/d g:i a', '1405/10/05 14:30 pm', null],
            ['Y-m-d', '2026-12-26', null],
            ['Y-m-d', "1405-10-05\n", '1405-10-05 00:00:00'],
            ['Y-m-d', "\xff", null],
            [' Y-m-d ', '1405-10-05', '1405-10-05 00:00:00'],
            ['\A\D Y-m-d', 'ad 1405-10-05', '1405-10-05 00:00:00'],
            ['jS F Y', '23rd Dey 1405', '1405-10-23 00:00:00'],
            ['jS F Y', '1st Dey 1405', '1405-10-01 00:00:00'],
            ['Y-m-d H:i P', '1405-10-05 14:30 +03:30:30', '1405-10-05 14:29:30'],
        ];
    }

    public function test_periods(): void
    {
        $mehr = Period::month(1405, 7);
        $this->assertSame('2026-09-22 20:30:00', $mehr->start()->inTimezone('UTC')->formatGregorian('Y-m-d H:i:s'));
        $this->assertSame('2026-10-22 20:30:00', $mehr->until()->inTimezone('UTC')->formatGregorian('Y-m-d H:i:s'));
        $this->assertSame(30, $mehr->days());
        $this->assertTrue($mehr->contains(self::d(1405, 7, 30)) && ! $mehr->contains(self::d(1405, 8, 1)));
        $this->assertEquals(self::d(1406, 1, 1), Period::month(1405, 13)->from);
        $this->assertEquals(self::d(1403, 12, 30), Period::quarter(1403, 4)->to);
        $this->assertEquals(self::d(1405, 10, 5), Period::week(self::d(1405, 10, 7))->from);
        $this->assertCount(12, Period::year(1405)->months());

        $this->assertEquals(
            [new Period(self::d(1405, 6, 20), self::d(1405, 6, 31)), new Period(self::d(1405, 7, 1), self::d(1405, 7, 5))],
            (new Period(self::d(1405, 6, 20), self::d(1405, 7, 5)))->months(),
        );
        $this->assertSame([], (new Period(self::d(1405, 6, 20), self::d(1405, 6, 1)))->months());
        // The last day of the calendar.
        $end = self::d(9377, 1, 1)->endOfYear();
        $this->assertCount(1, Period::day($end)->months());
    }

    public function test_for_humans(): void
    {
        $now = self::at('1405-10-05 14:00');
        foreach ([
            '1405-10-05 14:00:00' => 'الان',
            '1405-10-05 13:59:30' => '30 ثانیه قبل',
            '1405-10-05 12:20' => '1 ساعت قبل',
            '1405-10-06 14:00' => '1 روز بعد',
            '1405-10-06 13:59' => '23 ساعت بعد',
            '1405-10-13 14:00' => '1 هفته بعد',
            '1405-08-20 14:00' => '1 ماه قبل',
            '1380-10-05 14:00' => '25 سال قبل',
        ] as $text => $words) {
            $this->assertSame($words, self::at($text)->forHumans(other: $now));
        }
        $this->assertSame('3 days ago', self::at('1405-10-02 14:00')->forHumans('en', $now));
        $this->assertSame('in 1 month', self::at('1405-11-05 14:00')->forHumans('en', $now));
        $this->assertSame('قبل 3 يوم', self::at('1405-10-02 14:00')->forHumans('ar', $now));
        // A day of 23 hours.
        $this->assertSame('1 روز بعد', self::at('1401-01-02 12:00')->forHumans(other: self::at('1401-01-01 12:00')));
    }

    public function test_the_clock_follows_time_travel(): void
    {
        $this->travelToJalali('1405-01-01 00:10');

        $this->assertSame('1405-01-01 00:10:00', jalali()->toJalali());
        $this->assertNull(jalali(null));
        $this->assertEquals(self::d(1405, 1, 1), JalaliDate::today());
        $this->assertTrue(self::d(1404, 12, 29)->isYesterday());
        $this->assertFalse(self::d(1404, 1, 1)->isCurrentMonth());
        $this->assertTrue(self::d(1404, 12, 1)->isLastMonth() && self::d(1405, 2, 9)->isNextMonth());
        $this->assertTrue(self::d(1405, 1, 8)->isNextWeek() && self::d(1404, 12, 28)->isLastWeek());
        $this->assertTrue(self::d(1404, 12, 1)->isLastYear() && self::d(1406, 2, 9)->isNextYear() && self::d(1405, 9, 9)->isCurrentYear());
        $this->assertSame(34, self::d(1370, 1, 2)->age());
        $this->assertSame(35, self::d(1370, 1, 1)->age());
        $this->assertTrue(self::d(1370, 1, 1)->isBirthday(JalaliDate::today()));
        $this->assertTrue(self::d(1403, 12, 30)->isBirthday(self::d(1404, 12, 29)));
        $this->assertSame('2 روز قبل', self::d(1404, 12, 28)->forHumans());
        $this->assertSame('امروز', self::d(1405, 1, 1)->forHumans());
        $this->assertSame('فردا', self::d(1405, 1, 2)->forHumans());
        $this->assertSame('1 سال بعد', self::d(1406, 1, 2)->forHumans());
        $this->assertSame('5 دقیقه بعد', self::at('1405-01-01 00:15')->forHumans());
        $this->assertTrue(self::at('1405-01-01 00:05')->isPast() && self::at('1405-01-01 00:05')->isToday());
        // It is still yesterday in UTC.
        $this->assertTrue(self::at('1404-12-29 23:00')->inTimezone('UTC')->isToday());

        $this->app->setLocale('en-GB');
        $this->assertSame('en', Jalali::currentLocale());
        $this->app->setLocale('de');
        $this->assertSame('fa', Jalali::currentLocale());
    }

    public function test_settings(): void
    {
        config(['jalali' => [
            'timezone' => 'Asia/Kabul', 'locale' => 'fa-AF', 'date_format' => 'Y/m/d', 'datetime_format' => 'Y/m/d H:i', 'weekend' => ['Friday'],
        ]]);
        $kabul = jalali(Carbon::parse('2026-12-25 21:00:00', 'UTC'));
        $this->assertSame('1405/10/05 01:30', $kabul->toJalali());
        $this->assertSame('"1405\/10\/05"', json_encode($kabul->date));
        $this->assertSame('5 جدی', $kabul->format('j F'));
        $this->assertFalse(self::d(1405, 10, 10)->isWeekend());

        foreach (['timezone' => 'Tehran', 'locale' => 'xx', 'weekend' => ['jome']] as $key => $value) {
            try {
                Jalali::configure([$key => $value]);
                $this->fail($key);
            } catch (InvalidArgumentException $e) {
                $this->assertStringContainsString($value[0], $e->getMessage());
            }
        }
        Jalali::configure([]);
        $this->assertSame('Asia/Tehran', jalali()->timezone()->getName());
    }

    public function test_a_language_of_the_application(): void
    {
        $turkish = Jalali::messages('en');
        $turkish['months'][9] = 'Dey ayı';
        Jalali::registerLocale('tr', $turkish);
        $this->assertSame('5 Dey ayı', self::d(1405, 10, 5)->format('j F', 'tr'));
        $this->assertEquals(self::d(1405, 10, 5), JalaliDate::parse('5 dey ayı 1405'));

        $this->expectException(InvalidArgumentException::class);
        Jalali::registerLocale('tr', ['months' => ['x']]);
    }

    public function test_other_time_zones(): void
    {
        // New York repeats 01:30 on 1 November 2026, and skips 02:30 on 8 March.
        $zone = new DateTimeZone('America/New_York');
        $this->assertSame('01:30 -04:00', JalaliDateTime::of(1405, 8, 10, 1, 30, 0, $zone)->format('H:i P'));
        $this->assertSame('03:30 -04:00', JalaliDateTime::of(1404, 12, 17, 2, 30, 0, $zone)->format('H:i P'));
        $this->assertSame('00:00 -05:00', JalaliDateTime::of(1405, 8, 11, 0, 0, 0, $zone)->format('H:i P'));
        $this->assertSame('1405-08-10 00:00 -04:00', JalaliDateTime::of(1405, 8, 10, 12, 0, 0, $zone)->startOfDay()->format('Y-m-d H:i P'));
    }

    /** PHP's setTimestamp() returns another moment in the hour before such a change. */
    public function test_a_clock_that_moves_back_without_summer_time(): void
    {
        $this->assertSame('23:30 +04:00', JalaliDateTime::from(279574200)->format('H:i P'));
        foreach ([279574200, 279574200 + 1800, 279574200 + 3600] as $timestamp) {
            $moment = JalaliDateTime::from($timestamp);
            $this->assertSame($timestamp, $moment->timestamp());
            $this->assertSame($timestamp, $moment->addSeconds(0)->timestamp());
            $this->assertSame($timestamp - $timestamp % 60 + 59, $moment->endOfMinute()->timestamp());
        }
        $this->assertSame(279574200, JalaliDateTime::of(1357, 8, 19, 23, 30)->timestamp());
        $this->assertSame(1509481800, JalaliDateTime::of(1396, 8, 9, 23, 30, 0, 'Africa/Khartoum')->timestamp());
        // Moscow in 2014.
        $this->assertSame('01:30 +04:00', JalaliDateTime::of(1393, 8, 4, 1, 30, 0, 'Europe/Moscow')->format('H:i P'));
    }

    public function test_the_ends_of_the_calendar(): void
    {
        $this->assertSame('9999-12-31', self::d(9378, 10, 10)->toGregorian());
        $this->assertEquals(self::d(9378, 10, 10), JalaliDate::fromGregorian('9999-12-31'));
        foreach (['endOfMonth', 'endOfQuarter', 'endOfYear'] as $end) {
            $this->assertEquals(self::d(9378, 10, 10), self::d(9378, 10, 1)->$end());
        }
        $this->assertSame('0999-01-01', self::d(999, 1, 1)->toJalali());
        $this->assertSame('0999 0999-01-01 00:00:00', self::d(999, 1, 1)->startOfDay()->format('Y ').self::d(999, 1, 1)->startOfDay()->toJalali());
        $this->assertSame('9377-12-30 23:59:59.999999', self::d(9377, 1, 1)->startOfDay()->endOfYear()->format('Y-m-d H:i:s.u'));
        $this->expectException(InvalidDateException::class);
        jalali(PHP_INT_MAX);
    }

    public function test_numbers_too_large_for_the_calendar_are_errors(): void
    {
        foreach ([self::d(1405, 10, 5), self::at('1405-10-05')] as $date) {
            $methods = ['addDays', 'addWeeks', 'addMonths', 'addYears', 'addWorkingDays', 'withYear', 'withMonth'];
            foreach ($date instanceof JalaliDateTime ? [...$methods, 'addSeconds', 'addMinutes', 'addHours'] : $methods as $method) {
                foreach ([PHP_INT_MAX, PHP_INT_MIN + 1] as $count) {
                    try {
                        $date->$method($count);
                        $this->fail("$method($count) is a date.");
                    } catch (InvalidDateException) {
                        $this->addToAssertionCount(1);
                    }
                }
            }
        }
    }

    public function test_the_clock_of_a_moment(): void
    {
        $moment = self::at('1405-10-05 14:30:09.123456');
        $this->assertSame('05:30:09.123456', $moment->withHour(5)->format('H:i:s.u'));
        $this->assertSame('14:05:09.123456', $moment->withMinute(5)->format('H:i:s.u'));
        $this->assertSame('14:30:05.123456', $moment->withSecond(5)->format('H:i:s.u'));
        $this->assertSame('09:05:00', $moment->withTimeString('۹:۵')->format('H:i:s'));

        // 23:30 comes twice on this day, and the same date is the same moment.
        $second = JalaliDateTime::of(1401, 6, 30, 23, 30)->addHours(1);
        $this->assertSame('1401-06-30 23:30 +03:30', $second->format('Y-m-d H:i P'));
        $this->assertTrue($second->addDays(0)->equals($second));
        $this->assertTrue($second->withDate($second->date)->equals($second));

        // Lord Howe's clock moves by half an hour, from 02:00 to 02:30.
        $moved = JalaliDateTime::from(JalaliDateTime::fromGregorian('2026-10-03T15:45:00Z'), 'Australia/Lord_Howe');
        $this->assertSame('02:45 +11:00', $moved->format('H:i P'));
        $this->assertSame('02:30:00', $moved->startOfHour()->format('H:i:s'));
        $this->assertSame('02:59:59', $moved->endOfHour()->format('H:i:s'));
    }

    public function test_a_day_that_a_zone_skips(): void
    {
        // Samoa went from 29 to 31 December 2011.
        $noon = JalaliDateTime::of(1390, 10, 10, 12, 0, 0, 'Pacific/Apia');
        $this->assertSame('1390-10-10 00:00', $noon->startOfDay()->format('Y-m-d H:i'));
        $this->assertSame('1390-10-10 09:00', $noon->withTime(9)->format('Y-m-d H:i'));
        Jalali::configure(['timezone' => 'Pacific/Apia']);
        foreach (['1390-10-08', '1390-10-09', '1390-10-10'] as $day) {
            $this->assertSame("$day 00:00", JalaliDate::parse($day)->format('Y-m-d H:i'));
        }
    }

    public function test_text_in_every_language_reads_back(): void
    {
        foreach (array_keys(Locales::all()) as $locale) {
            foreach (['j F Y', 'l j F Y', 'D، j F Y', 'Y F j', 'jF Y', 'Ymd', '%A %d %B %Y', 'jS F Y', 'A Y/m/d g:i', 'Y/m/d h:i:s a'] as $layout) {
                for ($date = self::d(1403, 1, 1); $date->year === 1403; $date = $date->addDays(5)) {
                    $time = $date->at(13, 5);
                    $read = JalaliDateTime::tryParseFormat($layout, $time->format($layout, $locale));
                    $this->assertEquals([$date, true], [$read?->date, in_array($read?->hour, [0, 13], true)], "$locale $layout");
                }
            }
            // A short name that is two months is an error, or the default language's.
            foreach (range(1, 12) as $month) {
                $read = JalaliDate::of(1405, $month, 1)->format('j M Y', $locale);
                Jalali::configure(['locale' => $locale]);
                $this->assertContains(JalaliDateTime::tryParseFormat('j M Y', $read)?->month, [$month, null], "$locale $read");
                Jalali::configure([]);
                $this->assertContains(JalaliDateTime::tryParseFormat('j M Y', $read)?->month, [$month, null], "$locale $read");
            }
        }
    }

    public function test_the_time_zone_follows_the_application(): void
    {
        foreach (['UTC' => 'Asia/Tehran', 'Asia/Kabul' => 'Asia/Kabul'] as $own => $timezone) {
            date_default_timezone_set($own);
            Jalali::configure([]);
            $this->assertSame($timezone, jalali()->timezone()->getName());
        }
        // A date of the application, which Laravel reads as midnight, stays on its day.
        $this->assertSame('1405-10-05', jdate(Carbon::parse('2026-12-26'), 'Y-m-d'));
        date_default_timezone_set('UTC');
    }

    public function test_text(): void
    {
        $time = self::at('1405-10-05 14:30');
        $this->assertSame('1405-10-05 14:30:00', $time->toJalali());
        $this->assertSame('1405-10-05', $time->date->toJalali());
        // Laravel makes text of values for the database.
        $this->assertSame('2026-12-26 11:00:00', (string) $time);
        $this->assertSame('2026-12-26 11:00:00.250000', (string) self::at('1405-10-05 14:30:00.25'));
        $this->assertSame('2026-12-26', (string) $time->date);
    }
}
