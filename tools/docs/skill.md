---
name: laravel-jalali
description: Use when a Laravel Go or Laravel Rust application reads, stores, validates, queries, or shows Jalali (Shamsi, Persian, Iranian) dates, or needs Iran's official holidays and working days.
---

# Jalali dates with laravel-jalali

The package has the same features in Go (`github.com/m-negahi/laravel-jalali`) and Rust (`laravel-jalali`). It is for Laravel Go and Laravel Rust, not for Laravel in PHP. Use only the examples of your application's language.

## Rules

- Keep Gregorian `DATE` and `TIMESTAMP` columns. Never store a Jalali date as text, and never add a second column for it.
- Give the model's field a Jalali type. Don't write an accessor, a mutator, or a conversion in a handler.
- Never compute Jalali months, leap years, or month lengths by hand. Use the methods here.
- To read a Jalali month or year, use a period in the query. Don't load the records and filter them in code.
- In Laravel Go, `CreatedAt` and `UpdatedAt` stay `time.Time`, because Laravel fills in only that type. Convert them where they are shown.
- A day that doesn't exist, such as 1404/12/30, is an error. Handle it, or let validation refuse it.
- Only the holidays of 1403 to 1406 are complete. For another year, or for a day off that the government announced, change the list.

## Install

{{install}}

{{register}}

## Models

{{model}}

{{model-use}}

{{convert}}

## Validation

{{form}}

## Dates

{{create}}

{{parse}}

{{change}}

{{compare}}

{{clock}}

## Formatting

The letters are those of PHP's `date`.

{{format}}

## Queries

{{query}}

{{count}}

## Holidays and working days

{{holiday}}

{{working-days}}

{{set-holidays}}

## Views

{{view}}

## Tests

{{testing}}

## More

Every page of the guide as one Markdown file: https://m-negahi.github.io/laravel-jalali/llms-full.txt
