<?php

namespace Negahi\Jalali\Tests;

use Negahi\Jalali\Calendar;
use Negahi\Jalali\Jalali;
use Negahi\Jalali\JalaliDate;
use Negahi\Jalali\JalaliDateTime;
use Negahi\Jalali\Locales;
use Negahi\Jalali\Period;

/** Compares the package with the data that its Go and Rust versions are tested with. */
final class ReferenceTest extends TestCase
{
    private const ROOT = __DIR__.'/../..';

    private const LEAP_YEARS = [
        1300, 1304, 1309, 1313, 1317, 1321, 1325, 1329, 1333, 1337, 1342, 1346, 1350, 1354, 1358, 1362, 1366, 1370,
        1375, 1379, 1383, 1387, 1391, 1395, 1399, 1403, 1408, 1412, 1416, 1420, 1424, 1428, 1432, 1436, 1441, 1445, 1449,
    ];

    private static function reference(): array
    {
        return json_decode(file_get_contents(self::ROOT.'/testdata/reference.json'), true);
    }

    public function test_years(): void
    {
        foreach (self::reference()['years'] as [$year, $first, $leap]) {
            $this->assertSame($first, implode('-', Jalali::toGregorian($year, 1, 1)));
            $this->assertSame($leap, Jalali::isLeapYear($year));
        }
        foreach (file(self::ROOT.'/testdata/nowruz.csv', FILE_IGNORE_NEW_LINES) as $line) {
            [$year, $first, $days] = explode(',', $line);
            $this->assertSame($first, JalaliDate::of((int) $year, 1, 1)->toGregorian());
            $this->assertSame((int) $days, Jalali::daysInYear((int) $year));
        }
    }

    public function test_samples(): void
    {
        $reference = self::reference();
        $show = static fn (JalaliDateTime $time): string => $time->format('Y-m-d H:i:s');

        foreach ($reference['samples'] as $sample) {
            $at = JalaliDateTime::from($sample['timestamp']);
            $other = JalaliDateTime::from($sample['other']);
            $this->assertSame([
                $sample['format'], $sample['word'], $sample['add_months'][1], $sample['add_days'][1],
                $sample['start_of'], $sample['end_of'], $sample['diff'], $sample['weekend'],
            ], [
                $at->format($reference['layout']),
                $at->formatWord('l j F Y'),
                $show($at->addMonths($sample['add_months'][0])),
                $show($at->addDays($sample['add_days'][0])),
                array_map($show, [
                    $at->startOfMinute(), $at->startOfHour(), $at->startOfDay(), $at->startOfWeek(),
                    $at->startOfMonth(), $at->startOfQuarter(), $at->startOfYear(),
                ]),
                array_map($show, [
                    $at->endOfMinute(), $at->endOfHour(), $at->endOfDay(), $at->endOfWeek(),
                    $at->endOfMonth(), $at->endOfQuarter(), $at->endOfYear(),
                ]),
                array_map('abs', [
                    $at->diffInDays($other), $at->diffInWeeks($other), $at->diffInHours($other),
                    $at->diffInMinutes($other), $at->diffInSeconds($other),
                ]),
                $at->isWeekend(),
            ], (string) $sample['timestamp']);
        }
    }

    public function test_parse_format(): void
    {
        foreach (self::reference()['parse'] as [$layout, $text, $date]) {
            // The reference can't read a month's name.
            $date = $text === '5 دی 1405' ? '1405-10-05 00:00:00' : $date;
            $parsed = JalaliDateTime::tryParseFormat($layout, $text);
            $this->assertSame($date, $parsed === null ? null : $parsed->toJalali(), $text);
        }
    }

    public function test_every_day_converts_both_ways(): void
    {
        $year = $month = $day = 1;
        $days = Calendar::toDays(1, 1, 1);
        $last = Calendar::toDays(9377, 1, 1) + Jalali::daysInYear(9377);
        for (; $days < $last; $days++) {
            if (Calendar::toDays($year, $month, $day) !== $days || Calendar::fromDays($days) !== [$year, $month, $day]) {
                $this->fail("$year-$month-$day is day $days");
            }
            if ($days % 97 === 0) {
                $gregorian = gmdate('Y-m-d', $days * 86400);
                $this->assertEquals(JalaliDate::of($year, $month, $day), JalaliDate::fromGregorian($gregorian));
                $this->assertSame($gregorian, JalaliDate::of($year, $month, $day)->toGregorian());
            }
            if (++$day > Jalali::daysInMonth($year, $month)) {
                $day = 1;
                if (++$month > 12) {
                    $month = 1;
                    $year++;
                }
            }
        }
        $this->assertSame([9378, 1, 1], [$year, $month, $day]);
    }

    public function test_leap_years(): void
    {
        for ($year = 1300; $year <= 1450; $year++) {
            $leap = in_array($year, self::LEAP_YEARS, true);
            $last = $leap ? 30 : 29;

            $this->assertSame($leap, Jalali::isLeapYear($year));
            $this->assertSame($last, Jalali::daysInMonth($year, 12));
            $this->assertSame($leap, Jalali::isValidDate($year, 12, 30));
            $this->assertSame($leap ? 366 : 365, Period::year($year)->days());
            $this->assertSame(60 + $last, Period::quarter($year, 4)->days());

            $end = self::d($year, 1, 1)->endOfYear();
            $this->assertEquals(self::d($year, 12, $last), $end);
            $this->assertEquals(self::d($year + 1, 1, 1), $end->addDays(1));
            $this->assertEquals($end, self::d($year + 1, 1, 1)->addDays(-1));
            $this->assertSame($leap ? '1 30 366' : '0 29 365', $end->format('L t z'));

            // Every way in accepts 30 Esfand in a leap year only.
            foreach ([
                JalaliDate::tryParse("$year-12-30"), JalaliDate::tryParse(Jalali::toPersianDigits("$year/12/30")),
                JalaliDate::tryParse("30 اسفند $year"), JalaliDateTime::tryParseFormat('d/m/Y', "30/12/$year"),
            ] as $date) {
                $this->assertSame($leap, $date !== null);
            }
        }
    }

    public function test_the_last_day_of_a_leap_year(): void
    {
        foreach (self::LEAP_YEARS as $year) {
            $last = self::d($year, 12, 30);
            $this->assertEquals(self::d($year + 1, 12, 29), $last->addYears(1));
            $this->assertEquals(self::d($year - 1, 12, 29), $last->addYears(-1));
            $this->assertEquals(self::d($year + 1, 12, 29), $last->addMonths(12));
            $this->assertEquals(self::d($year + 1, 1, 30), $last->addMonths(1));
            $this->assertEquals(self::d($year + 1, 12, 29), $last->withYear($year + 1));
            $this->assertSame(0, $last->diffInYears(self::d($year + 1, 12, 28)));
            $this->assertSame(1, $last->diffInYears(self::d($year + 1, 12, 29)));
            $this->assertTrue($last->at(23, 59, 59)->addSeconds(1)->equals(self::d($year + 1, 1, 1)->startOfDay()));
        }
    }

    public function test_every_hour_of_a_leap_year_and_the_next(): void
    {
        $moment = self::d(1403, 1, 1)->startOfDay();
        for ($hour = 0; $hour < (366 + 365) * 24; $hour++) {
            $this->assertSame($hour % 24, $moment->hour);
            $this->assertTrue($moment->equals(self::at($moment->toJalali())));
            $moment = $moment->addHours(1);
        }
        $this->assertSame('1405-01-01 00:00:00', $moment->toJalali());
    }

    public function test_the_resources_match_the_shared_files(): void
    {
        foreach (json_decode(file_get_contents(self::ROOT.'/locales.json'), true) as $locale => $messages) {
            $own = require self::ROOT.'/php/resources/locales.php';
            $this->assertSame($messages, array_intersect_key($own[$locale], $messages));
            foreach ($messages['months'] as $i => $month) {
                $this->assertSame(Locales::firstLetters($month), $own[$locale]['short_months'][$i]);
            }
        }

        $file = json_decode(file_get_contents(self::ROOT.'/holidays.json'), true);
        foreach ($file['every_year'] as ['day' => $day, 'fa' => $persian, 'en' => $english]) {
            $this->assertStringStartsWith($persian, JalaliDate::parse("1403-$day")->holiday());
            $this->assertStringStartsWith($english, JalaliDate::parse("1403-$day")->holiday('en'));
        }
        foreach ($file['by_year'] as ['days' => $days, 'fa' => $persian]) {
            foreach ($days as $day) {
                $this->assertStringContainsString($persian, JalaliDate::parse($day)->holiday());
            }
        }
    }
}
