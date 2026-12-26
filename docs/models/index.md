# Jalali date fields in Laravel models

Give a field a Jalali type. It is Shamsi in your code and Gregorian in the database.

## Fields

There is no accessor or mutator to write. The field's type does both: it turns the column into a Jalali date when the model is read, and back when it is saved.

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

```php
use Illuminate\Database\Eloquent\Model;
use Negahi\Jalali\JalaliDate;
use Negahi\Jalali\JalaliDateTime;

class User extends Model
{
    protected $fillable = ['name', 'birthday', 'paid_at'];

    protected $casts = [
        'birthday' => JalaliDate::class,    // DATE, may be NULL
        'paid_at' => JalaliDateTime::class, // TIMESTAMP
    ];
}
```

## Save and change

The database keeps ordinary Gregorian `DATE` and `TIMESTAMP` columns, so indexes, sorting, and the database's own date functions keep working.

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

```php
$user = User::create([
    'name' => 'Sara',
    'birthday' => '۱۳۷۰/۰۵/۱۲', // stores 1991-08-03
    'paid_at' => jalali(),      // now
]);

$user->birthday->format('j F Y'); // 12 مرداد 1370
$user->birthday->age();

$user->update(['birthday' => $user->birthday->addYears(1)]); // stores 1992-08-03
```

In Go:

Keep `CreatedAt` and `UpdatedAt` as `time.Time`. Laravel Go fills in only that type.

Keep the connection in UTC, as Laravel sets it. On PostgreSQL, a `timezone` in `DATABASE_URL` stores the wrong moment in a `timestamptz` column.

In PHP:

Compare a column with a date, not with Jalali text: `where('birthday', '>', JalaliDate::parse($text))`. Laravel casts the values that you save, but not those of `where`, `firstOrCreate`, `upsert`, or the `unique` rule, and Jalali text there would be read as a Gregorian year. As a string, `(string) $date` is Gregorian for the same reason. For text that people read, use `format()` or `toJalali()`.

## Dates that keep Laravel's type

Convert a value where you show it:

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

```php
$paid = jalali($order->created_at); // from Carbon

$paid->format('Y/m/d H:i');
$paid->toCarbon();                  // back to Carbon
$paid->date->toGregorian();         // 2026-12-26
```

## JSON

A Jalali field is written as `"1405-10-05"` or `"1405-10-05 14:30:00"`, and read back from any form that parsing accepts. For fields with Laravel's own types:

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

```php
use Illuminate\Database\Eloquent\Model;
use Negahi\Jalali\SerializesJalaliDates;

class Invoice extends Model
{
    // created_at and every date cast are Jalali in JSON.
    use SerializesJalaliDates;
}
```

