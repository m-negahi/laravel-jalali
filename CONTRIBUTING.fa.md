<div dir="rtl">

# مشارکت در پروژه

ممنون که به بهتر شدن laravel-jalali کمک می‌کنید. این قواعد از [Laravel Go](https://github.com/laravel/go-framework/blob/HEAD/CONTRIBUTING.md) و [Laravel Rust](https://github.com/laravel/rust-framework/blob/HEAD/CONTRIBUTING.md) گرفته شده‌اند، با یک تفاوت: این مخزن pull request می‌پذیرد. [English](CONTRIBUTING.md)

## از issue تا تغییر

1. یک [issue](https://github.com/m-negahi/laravel-jalali/issues/new/choose) باز کنید و مشکل یا ایده را توضیح دهید. فارسی هم می‌توانید بنویسید.
2. همان‌جا دربارهٔ تغییر توافق می‌کنیم. اصلاح‌های کوچک، مثل غلط املایی یا یک تعطیلی اشتباه، به این مرحله نیاز ندارند.
3. شما یا ما یک pull request باز می‌کنیم که به آن issue لینک دارد.

همان issue کافی است و لازم نیست کد بنویسید.

## گزارش باگ

اول issueهای موجود را جست‌وجو کنید. گزارش خوب این‌ها را دارد:

- تاریخ و کوتاه‌ترین کدی که مشکل را نشان می‌دهد.
- نتیجه‌ای که انتظار داشتید و منبع آن، مثل تقویم رسمی.
- نتیجه‌ای که گرفتید، با متن کامل خطا.
- زبان (Go، Rust یا PHP) و نسخهٔ laravel-jalali و لاراول.

## پیشنهاد امکانات

از مشکلی که در برنامهٔ خود دارید شروع کنید، نه از نام یک متد. بعد کدی را نشان دهید که دوست دارید بنویسید.

## تغییر تعطیلات

تعطیلات در `holidays.json` هستند. برای اضافه کردن یک سال، لینک تقویم رسمی یا خبرگزاری‌ای را بگذارید که آن را منتشر کرده است. تعطیلی‌هایی که دولت در طول سال اعلام می‌کند در پکیج جا ندارند و هر برنامه [خودش آن‌ها را اضافه می‌کند](https://m-negahi.github.io/laravel-jalali/fa/holidays/#change).

## Pull request

تغییر وقتی آماده است که:

- **در Go، Rust و PHP باشد**، با یک نام و به سبک هر زبان. اگر فقط یکی را بلد هستید بگویید تا بقیه را ما بنویسیم.
- **تستی داشته باشد که بدون آن رد شود.** اشتباه‌ها بیشتر در آخر اسفند، سال کبیسه و مرز دو نیمهٔ سال هستند.
- **در مستندات باشد**، به فارسی و انگلیسی.
- **همهٔ بررسی‌ها پاس شوند:**

</div>

```shell
gofmt -l . && go vet ./... && go test ./...
cd rust && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
composer install && composer test && composer analyse && composer format -- --test
```

<div dir="rtl">

تست‌ها با SQLite اجرا می‌شوند. برای اجرا روی پایگاه‌های دیگر، `JALALI_TEST_POSTGRES_URL` و `JALALI_TEST_MYSQL_URL` و برای PHP متغیر `JALALI_TEST_DATABASE_URL` را به یک پایگاه دادهٔ خالی تنظیم کنید.

پوشهٔ `docs` ساخته می‌شود و نباید دستی عوض شود. `en.md`، `fa.md` و `snippets.md` را در `tools/docs` ویرایش کنید و همان‌جا این‌ها را بزنید:

</div>

```shell
npm install
npm run check   # compiles and runs the code of the guide
npm run build
```

<div dir="rtl">

فایل [AGENTS.md](AGENTS.md) ساختار مخزن را توضیح می‌دهد. می‌توانید از هوش مصنوعی کمک بگیرید، ولی نتیجه را پیش از فرستادن بخوانید و تست کنید.

## مشکل امنیتی

لطفاً issue باز نکنید. از راه [سیاست امنیتی](SECURITY.md) خصوصی گزارش دهید.

</div>
