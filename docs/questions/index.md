# Common questions about Jalali dates in Laravel

Short answers about names, databases, time zones, and the older Laravel for PHP.

## Is Jalali the same as Shamsi?

Yes. Jalali, Shamsi, Solar Hijri, and the Persian or Iranian calendar are names of one calendar, the official one of Iran. The year starts at Nowruz, in March.

## Does it work with Laravel for PHP?

No. This package is for the Go and Rust versions of Laravel. The formatting letters are those of PHP's `date`, so a layout such as `Y/m/d H:i` moves over without a change.

## What does the database store?

An ordinary Gregorian `DATE` or `TIMESTAMP`. An application that already has such columns needs no migration: change the field's type in the model.

## Which databases are supported?

SQLite, PostgreSQL, and MySQL. The tests run on all three.

## Can I use it without a model?

Yes. The functions that [convert](../convert/), parse, and format a date need no database and no request.

## Why is my date one day off?

A moment has a different date in another time zone: 22:00 UTC is already the next day in Tehran. The package shows moments in `Asia/Tehran` unless [the settings](../install/#settings) name another zone. A `DATE` column has no time zone, and never moves.

## Does it know Iran's public holidays?

Yes, those of 1403 to 1406, and you can [add or remove a day](../holidays/#change) without a new version of the package.
