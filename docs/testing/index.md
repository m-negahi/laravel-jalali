# Test Jalali dates in Laravel

Fix the time in a test, and check the dates that your application shows.

```go
func TestNewYear(t *testing.T) {
	client := laraveltest.New(t, Options())
	client.TravelTo(jalali.MustDate(1405, 1, 1).At(9, 0, 0).Time())

	if today := jalali.Today(client.Context()); today != jalali.MustDate(1405, 1, 1) {
		t.Errorf("today is %v", today)
	}
}
```

```rust
use laravel::Application;
use laravel_jalali::JalaliDate;

#[laravel::test]
async fn new_year(app: Application) -> laravel::Result<()> {
    app.travel_to(JalaliDate::constant(1405, 1, 1).at(9, 0, 0)?.timestamp());

    assert_eq!(JalaliDate::today().to_string(), "1405-01-01");

    Ok(())
}
```

