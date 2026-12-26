# Jalali calendar and date converter

Convert any day, see which years are leap years, and learn how the package counts them.

## Convert a day

## Leap years

Leap years follow the 33-year cycle: 1399, 1403, then 1408, five years later. The dates are the same as ICU's Persian calendar from 1200 to 1501, which the tests check. After that, ICU makes 1503 a leap year and this package makes it 1502.

## Range

Dates run from 1-01-01 to 9378-10-10, which is 31 December 9999, the last day that a database holds. Arithmetic past either end stops there in Go and Rust, and throws an exception in PHP.

