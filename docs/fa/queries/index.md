# کوئری بر اساس ماه و سال شمسی در لاراول

رکوردهای یک روز، هفته، ماه، فصل یا سال شمسی را بخوانید و از ایندکس ستون استفاده کنید.

بازه می‌تواند یک روز، هفته، ماه، فصل یا سال شمسی باشد. در کوئری به بازه‌ای از تاریخ‌های میلادی تبدیل می‌شود، پس ایندکس ستون به کار می‌آید.

## رکوردهای یک بازه

```go
mehr := jalali.MonthPeriod(1405, 7)

// A TIMESTAMP column
orders, err := model.Query[Order]().
	Scope(jalali.Within[Order]("created_at", mehr)).
	Get(ctx)

// A DATE column
shipped, err := model.Query[Order]().
	Scope(jalali.WithinDates[Order]("shipped_on", mehr)).
	Get(ctx)
```

```rust
use laravel_jalali::Period;

let mehr = Period::month(1405, 7);

// A TIMESTAMP column
let orders = Order::query()
    .filter(mehr.within(Order::created_at))
    .get()
    .await?;

// A DATE column
let shipped = Order::query()
    .filter(mehr.within_dates(Order::shipped_on))
    .get()
    .await?;
```

## گزارش ماهانه

گزارش ماهانهٔ یک سال:

```go
for _, month := range jalali.YearPeriod(1405).Months() {
	orders, err := model.Query[Order]().
		Scope(jalali.Within[Order]("created_at", month)).
		Get(ctx)
	if err != nil {
		return err
	}
	fmt.Println(month.From.MonthName(), len(orders))
}
```

```rust
use laravel_jalali::Period;

for month in Period::year(1405).months() {
    let orders = Order::query()
        .filter(month.within(Order::created_at))
        .get()
        .await?;
    println!("{} {}", month.from.month_name(), orders.len());
}
```

