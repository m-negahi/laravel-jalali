# نصب پکیج تاریخ شمسی در لاراول Go و Rust

پکیج را به برنامهٔ لاراول گو یا لاراول راست اضافه کنید و منطقهٔ زمانی و زبان آن را انتخاب کنید.

## دریافت پکیج

```sh
go get github.com/m-negahi/laravel-jalali
```

```sh
cargo add laravel-jalali
```

## معرفی به برنامه

پکیج را به برنامه اضافه کنید:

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

## تنظیمات

این متغیرهای محیطی تنظیمات را عوض می‌کنند. هیچ‌کدام اجباری نیست.

| متغیر | پیش‌فرض | کاربرد |
| --- | --- | --- |
| `JALALI_TIMEZONE` | `Asia/Tehran` | منطقهٔ زمانی برای نمایش و خواندن تاریخ |
| `JALALI_LOCALE` | `fa` | زبان نام ماه‌ها و عبارت‌ها |
| `JALALI_DATE_FORMAT` | `Y-m-d` | شکل تاریخ در JSON و متن |
| `JALALI_DATETIME_FORMAT` | `Y-m-d H:i:s` | شکل تاریخ و ساعت در JSON و متن |
| `JALALI_HOLIDAYS` | | یک فایل JSON که [تعطیلات را عوض می‌کند](../holidays/#change) |

## آخر هفته

آخر هفته پنجشنبه و جمعه است. برای تغییر آن:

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

