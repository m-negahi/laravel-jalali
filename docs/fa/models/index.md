# تاریخ شمسی در مدل لاراول

به فیلد نوع شمسی بدهید. در کد شمسی است و در پایگاه داده میلادی.

## فیلدها

لازم نیست accessor یا mutator بنویسید. نوع فیلد هر دو کار را انجام می‌دهد: هنگام خواندن مدل، ستون را به تاریخ شمسی تبدیل می‌کند و هنگام ذخیره آن را برمی‌گرداند.

```go
type User struct {
	model.Model

	ID        int64           `json:"id"`
	Name      string          `json:"name"`
	Birthday  *jalali.Date    `json:"birthday"` // DATE, may be NULL
	PaidAt    jalali.DateTime `json:"paid_at"`  // TIMESTAMP
	CreatedAt time.Time       `json:"-"`
	UpdatedAt time.Time       `json:"-"`
}
```

```rust
use laravel::model::model;
use laravel_jalali::{JalaliDate, JalaliDateTime};

#[model]
pub struct User {
    pub id: i64,
    pub name: String,
    pub birthday: Option<JalaliDate>, // DATE, may be NULL
    pub paid_at: JalaliDateTime,      // TIMESTAMP
    pub created_at: JalaliDateTime,   // Laravel still fills these in
    pub updated_at: JalaliDateTime,
}
```

## ذخیره و تغییر

در پایگاه داده همان ستون‌های میلادی `DATE` و `TIMESTAMP` می‌ماند. پس ایندکس، مرتب‌سازی و توابع تاریخ پایگاه داده درست کار می‌کنند.

```go
func Register(ctx context.Context) error {
	birthday, err := jalali.ParseDate("۱۳۷۰/۰۵/۱۲")
	if err != nil {
		return err
	}
	user := User{Name: "Sara", Birthday: &birthday, PaidAt: jalali.Now(ctx)}
	if err := model.Create(ctx, &user); err != nil { // stores 1991-08-03
		return err
	}

	birthday = birthday.AddYears(1)
	return model.Save(ctx, &user) // stores 1992-08-03
}
```

```rust
use laravel::model::{create, update};
use laravel_jalali::{JalaliDate, JalaliDateTime};

async fn register() -> laravel::Result<()> {
    let birthday = JalaliDate::parse("۱۳۷۰/۰۵/۱۲")?;
    let mut user = create!(User {
        name: "Sara",
        birthday: birthday, // stores 1991-08-03
        paid_at: JalaliDateTime::now(),
    })
    .await?;

    update!(user { birthday: birthday.add_years(1) }).await?; // stores 1992-08-03

    Ok(())
}
```

In Go:

نوع `CreatedAt` و `UpdatedAt` را `time.Time` نگه دارید. لاراول گو فقط همین نوع را خودش پر می‌کند.

اتصال پایگاه داده را در UTC نگه دارید، همان‌طور که لاراول تنظیم می‌کند. در PostgreSQL، گذاشتن `timezone` در `DATABASE_URL` لحظهٔ اشتباهی در ستون `timestamptz` ذخیره می‌کند.

## تاریخ‌هایی که نوع خود لاراول را دارند

مقدار را همان‌جا که نمایش می‌دهید تبدیل کنید:

```go
paid := jalali.From(order.CreatedAt)       // from time.Time
day := jalali.FromDate(order.ShippedOn)    // from date.Date

paid.Time()     // back to time.Time
day.Gregorian() // back to date.Date
```

```rust
use laravel_jalali::ToJalali;

let paid = order.created_at.to_jalali();  // from Timestamp
let day = order.shipped_on.to_jalali();   // from civil::Date

paid.timestamp(); // back to Timestamp
day.gregorian();  // back to civil::Date
```

## JSON

فیلد شمسی به شکل `"1405-10-05"` یا `"1405-10-05 14:30:00"` نوشته می‌شود و هر شکلی را که پکیج می‌شناسد می‌خواند. برای فیلدهایی که نوع خود لاراول را دارند:

```go
// Every time.Time and date.Date inside the value, at any depth, is a Jalali date.
return web.JSON(jalali.JSON(orders))
```

```rust
use laravel::time::Timestamp;

#[derive(serde::Serialize)]
struct OrderResource {
    #[serde(with = "laravel_jalali::as_jalali")]
    shipped_at: Option<Timestamp>,
}
```

