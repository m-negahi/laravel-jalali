<?php

namespace Negahi\Jalali\Tests;

use Negahi\Jalali\JalaliDate;
use Negahi\Jalali\JalaliDateTime;
use Negahi\Jalali\JalaliServiceProvider;
use Orchestra\Testbench\TestCase as Testbench;

abstract class TestCase extends Testbench
{
    protected function getPackageProviders($app): array
    {
        return [JalaliServiceProvider::class];
    }

    protected static function d(int $year, int $month, int $day): JalaliDate
    {
        return JalaliDate::of($year, $month, $day);
    }

    protected static function at(string $text): JalaliDateTime
    {
        return JalaliDateTime::parse($text);
    }

    protected function travelToJalali(string $text): void
    {
        $this->travelTo(self::at($text)->toCarbon());
    }
}
