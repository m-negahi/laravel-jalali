// Package jalali brings the Jalali (Shamsi, Persian) calendar to Laravel for
// Go: Jalali dates in models, forms, validation, JSON, views, and queries.
//
//	jalali.From(order.CreatedAt).Format("l j F Y") // شنبه 5 دی 1405
//	jalali.Now(r).AddMonths(1).StartOfMonth()
//	jalali.From(order.CreatedAt).ForHumans(r)      // 3 دقیقه قبل
//
// [Date] and [DateTime] are values that a model or a form declares as its
// fields. The database keeps the Gregorian date, and people read and write the
// Jalali one. The jrule package has the validation rules.
//
// Install it in bootstrap/app.go:
//
//	Packages: []laravel.Package{jalali.New()},
//
// The guide is at https://m-negahi.github.io/laravel-jalali/go/, and in Persian
// at https://m-negahi.github.io/laravel-jalali/fa/go/.
package jalali
