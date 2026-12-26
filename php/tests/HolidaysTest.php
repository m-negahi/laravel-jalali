<?php

namespace Negahi\Jalali\Tests;

use InvalidArgumentException;
use Negahi\Jalali\Jalali;
use Negahi\Jalali\Period;

final class HolidaysTest extends TestCase
{
    public function test_official_holidays(): void
    {
        // The numbers that the official calendars of these years have.
        foreach ([1403 => 27, 1404 => 26, 1405 => 26, 1406 => 27] as $year => $days) {
            $this->assertCount($days, Period::year($year)->holidays());
            $this->assertTrue(Jalali::holidaysKnown($year));
        }
        $this->assertFalse(Jalali::holidaysKnown(1407));
        $this->assertCount(10, Period::year(1407)->holidays());
        $this->assertCount(11, Period::year(1408)->holidays());

        $this->assertSame('آغاز نوروز، عید فطر', self::d(1405, 1, 1)->holiday());
        $this->assertSame('Nowruz, Eid al-Fitr', self::d(1405, 1, 1)->holiday('en'));
        $this->assertNull(self::d(1405, 10, 5)->holiday());
        $this->assertTrue(self::d(1405, 10, 16)->at(9)->isHoliday());

        // 16 Dey 1405 is a Wednesday, before the weekend.
        $tuesday = self::d(1405, 10, 15);
        $this->assertTrue($tuesday->at(9)->isWorkingDay());
        $this->assertEquals(self::d(1405, 10, 19), $tuesday->addWorkingDays(1));
        $this->assertEquals($tuesday, self::d(1405, 10, 19)->addWorkingDays(-1));
        $this->assertEquals($tuesday, $tuesday->addWorkingDays(0));
        $this->assertEquals(self::d(1406, 1, 7), self::d(1405, 12, 28)->addWorkingDays(1));
        $this->assertSame('1405-10-19 09:00:00', $tuesday->at(9)->addWorkingDays(1)->toJalali());

        $dey = Period::month(1405, 10);
        $this->assertSame(20, $dey->workingDays());
        $this->assertSame('1405-10-02', array_key_first($dey->holidays()));
    }

    public function test_holidays_can_change(): void
    {
        $added = self::d(1406, 2, 5);
        $removed = self::d(1406, 1, 14);

        Jalali::setHolidays(['1406-02-05' => 'سالگرد شرکت', '1406/01/14' => null, '1407-01-05' => 'عید']);
        $this->assertSame('سالگرد شرکت', $added->holiday());
        $this->assertFalse($removed->isHoliday());
        $this->assertTrue(self::d(1406, 1, 1)->isHoliday());
        $this->assertTrue(Jalali::holidaysKnown(1407));

        $calls = 0;
        Jalali::setHolidays(function () use (&$calls): array {
            $calls++;

            return ['1406-02-05' => 'x'];
        });
        $this->assertSame(0, $calls);
        $this->assertTrue($added->isHoliday() && $removed->isHoliday());
        $this->assertSame(1, $calls);

        Jalali::setHolidays(null);
        $this->assertFalse($added->isHoliday());

        $this->expectException(InvalidArgumentException::class);
        Jalali::setHolidays(['1404-12-30' => 'x']);
    }

    public function test_holidays_in_a_file(): void
    {
        $file = tempnam(sys_get_temp_dir(), 'holidays');
        file_put_contents($file, '{"1406-02-05": "سالگرد شرکت", "1406-01-14": null}');

        Jalali::configure(['holidays_file' => $file]);
        $this->assertSame('سالگرد شرکت', self::d(1406, 2, 5)->holiday());
        $this->assertFalse(self::d(1406, 1, 14)->isHoliday());

        // A day in the settings wins over the file.
        Jalali::configure(['holidays_file' => $file, 'holidays' => ['1406-02-05' => null]]);
        $this->assertFalse(self::d(1406, 2, 5)->isHoliday());

        foreach (['["x"]' => 'JSON object', '{"1404-12-30": "x"}' => '1404-12-30', '{"1406-01-14": 5}' => 'name'] as $text => $says) {
            file_put_contents($file, $text);
            Jalali::configure(['holidays_file' => $file]);
            try {
                self::d(1405, 1, 1)->isHoliday();
                $this->fail($text);
            } catch (InvalidArgumentException $e) {
                $this->assertStringContainsString($says, $e->getMessage());
            }
        }
        unlink($file);

        Jalali::configure(['holidays_file' => $file]);
        $this->expectExceptionMessage('JALALI_HOLIDAYS');
        self::d(1405, 1, 1)->isHoliday();
    }

    public function test_a_week_without_a_working_day_ends_the_search(): void
    {
        Jalali::configure(['weekend' => range(0, 6)]);
        $this->assertTrue(self::d(1405, 1, 1)->addWorkingDays(1)->isAfter(self::d(1405, 1, 1)));
    }
}
