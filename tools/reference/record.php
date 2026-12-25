<?php

// Writes testdata/reference.json: run `composer install && php record.php` in this directory.

require __DIR__.'/vendor/autoload.php';

use Hekmatinasser\Verta\Verta;

date_default_timezone_set('Asia/Tehran');
mt_srand(1405);

$years = [];
for ($year = 1178; $year <= 1500; $year++) {
    $years[] = [$year, implode('-', Verta::jalaliToGregorian($year, 1, 1)), Verta::isLeapYear($year)];
}

$layout = 'Y|y|m|n|d|j|l|N|w|z|W|F|M|D|t|q|Q|L|S|a|A|g|G|h|H|i|s|e|I|O|P|T|Z|U';
$show = fn (Verta $v) => $v->format('Y-m-d H:i:s');

// Verta ignores the timezone it's given with a timestamp, so give it a DateTime.
$at = fn (int $timestamp) => new Verta((new DateTime("@$timestamp"))->setTimezone(new DateTimeZone('Asia/Tehran')));

$samples = [];
for ($i = 0; $i < 400; $i++) {
    // From 1946 to 2100. The last day of a leap year comes up in some of them.
    $timestamp = mt_rand(-757382400, 4102444800);
    if ($i % 10 === 0) {
        $leap = [1375, 1379, 1383, 1387, 1391, 1395, 1399, 1403, 1408, 1412][intdiv($i, 10) % 10];
        $timestamp = Verta::createJalali($leap, 12, 30, 9, $i % 60, 5)->getTimestamp();
    }
    $v = fn () => $at($timestamp);
    $months = mt_rand(-40, 40);
    $days = mt_rand(-900, 900);
    $other = $at(mt_rand(-757382400, 4102444800));

    $samples[] = [
        'timestamp' => $timestamp,
        'format' => $v()->format($layout),
        'word' => $v()->formatWord('l j F Y'),
        'add_months' => [$months, $show($v()->addMonths($months))],
        'add_days' => [$days, $show($v()->addDays($days))],
        'start_of' => array_map($show, [
            $v()->startMinute(), $v()->startHour(), $v()->startDay(), $v()->startWeek(),
            $v()->startMonth(), $v()->startQuarter(), $v()->startYear(),
        ]),
        'end_of' => array_map($show, [
            $v()->endMinute(), $v()->endHour(), $v()->endDay(), $v()->endWeek(),
            $v()->endMonth(), $v()->endQuarter(), $v()->endYear(),
        ]),
        'other' => $other->getTimestamp(),
        'diff' => [$v()->diffDays($other), $v()->diffWeeks($other), $v()->diffHours($other), $v()->diffMinutes($other), $v()->diffSeconds($other)],
        'weekend' => $v()->isWeekend(),
    ];
}

$parse = [];
foreach ([
    ['Y/m/d', '1405/10/05'], ['Y/m/d', '1405/2/5'], ['Y/m/d', '۱۴۰۵/۱۰/۰۵'], ['Y/m/d', '1404/12/30'], ['Y/m/d', '1403/12/30'],
    ['Y/m/d', '1405/07/31'], ['Y/m/d', '1405/06/31'], ['Y/m/d', '1405/13/01'], ['Y/m/d', '1405/00/01'], ['Y/m/d', '1405-10-05'],
    ['Y/m/d', '1405/10/05 10:00'], ['Y/m/d', 'abc'], ['Y/m/d', '1405/10'], ['Y-m-d', '1405-10-05'],
    ['Y/m/d H:i:s', '1405/10/05 14:30:59'], ['Y/m/d H:i:s', '1405/10/05 24:30:00'], ['Y/m/d H:i:s', '1405/10/05 14:60:00'],
    ['Y/m/d H:i', '1405/10/05 14:30'], ['Y/m/d H:i', '1405/10/05'], ['j F Y', '5 دی 1405'], ['d/m/Y', '05/10/1405'],
    ['d/m/Y', '31/02/1405'], ['Y/m/d g:i a', '1405/10/05 2:30 pm'],
] as [$format, $text]) {
    try {
        $result = $show(Verta::parseFormat($format, $text));
    } catch (Exception) {
        $result = null;
    }
    $parse[] = [$format, $text, $result];
}

file_put_contents(__DIR__.'/../../testdata/reference.json', json_encode([
    'layout' => $layout, 'years' => $years, 'samples' => $samples, 'parse' => $parse,
], JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES)."\n");
