# Install Laravel Jalali in Go or Rust

Add the package to a Laravel Go or Laravel Rust application, and choose its time zone and language.

## Get the package

```sh
go get github.com/m-negahi/laravel-jalali
```

```sh
cargo add laravel-jalali
```

## Register it

List the package in your application:

```go
import (
	laravel "go.laravel.com"

	jalali "github.com/m-negahi/laravel-jalali"
)

func Options() laravel.Options {
	return laravel.Options{
		Packages: []laravel.Package{jalali.New()},
	}
}
```

```rust
use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel_jalali::JalaliServiceProvider;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_providers(|providers| {
        providers.add(JalaliServiceProvider);
    })
}
```

## Settings

These environment variables change its settings. None of them is required.

| Variable | Default | Sets |
| --- | --- | --- |
| `JALALI_TIMEZONE` | `Asia/Tehran` | The time zone that dates are shown and read in |
| `JALALI_LOCALE` | `fa` | The language of month names and phrases |
| `JALALI_DATE_FORMAT` | `Y-m-d` | How a date looks in JSON and as text |
| `JALALI_DATETIME_FORMAT` | `Y-m-d H:i:s` | How a date and time looks in JSON and as text |
| `JALALI_HOLIDAYS` | | A JSON file that [changes the holidays](../holidays/#change) |

## The weekend

The weekend is Thursday and Friday. Set other days in code:

```go
jalali.New(func(cfg *jalali.Config) {
	cfg.Weekend = []jalali.Weekday{jalali.Friday}
})
```

```rust
use laravel::Application;
use laravel_jalali::{JalaliConfig, Weekday};

Application::configure().with_config(|config, _env| {
    config.section_mut::<JalaliConfig>().weekend = vec![Weekday::Friday];
});
```

