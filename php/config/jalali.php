<?php

return [

    // The time zone that dates are shown and read in. Columns keep the application's own.
    // Unless set, it is the application's, or Asia/Tehran when that is UTC.
    'timezone' => env('JALALI_TIMEZONE'),

    // The language of month names and phrases: fa, en, fa_AF, ar, az, haz, ku, or ps.
    'locale' => env('JALALI_LOCALE', 'fa'),

    // How a date, and a date and time, look in JSON and as text.
    'date_format' => env('JALALI_DATE_FORMAT', 'Y-m-d'),
    'datetime_format' => env('JALALI_DATETIME_FORMAT', 'Y-m-d H:i:s'),

    // The days off.
    'weekend' => ['thursday', 'friday'],

    // Changes to the official holidays: a name adds a day off, and null removes one,
    // such as '1406-02-05' => 'سالگرد شرکت'. A day here wins over the same day in the file.
    'holidays' => [],

    // A JSON file with such changes, from the root of the application.
    'holidays_file' => env('JALALI_HOLIDAYS'),

];
