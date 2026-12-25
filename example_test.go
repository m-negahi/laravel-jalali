package jalali_test

import (
	"fmt"

	jalali "github.com/m-negahi/laravel-jalali"
)

func Example() {
	date := jalali.MustDate(1405, 10, 5)
	moment, err := jalali.Parse("5 دی 1405 14:30")
	if err != nil {
		panic(err)
	}

	fmt.Println(date.Gregorian())
	fmt.Println(moment.Format("Y/m/d H:i"))
	fmt.Println(moment.FormatIn(jalali.English, "l jS F Y"))
	fmt.Println(moment.FormatWord("jS F"))
	fmt.Println(date.AddMonths(-1).EndOfMonth())
	fmt.Println(date.DiffInDays(jalali.MustDate(1406, 1, 1)))
	fmt.Println(date.WeekOfYear())
	fmt.Println(jalali.MustDate(1403, 12, 30).AddYears(1))
	fmt.Println(jalali.MustDate(1405, 6, 31).WithMonth(7))
	// Output:
	// 2026-12-26
	// 1405/10/05 14:30
	// Saturday 5th Dey 1405
	// پنجم دی
	// 1405-09-30
	// 85
	// 41
	// 1404-12-29
	// 1405-07-30
}
