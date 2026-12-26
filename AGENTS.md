# laravel-jalali

Jalali (Shamsi, Persian) dates for Laravel in Go, Rust, and PHP. One repository has three packages with the same features: a Go module at the root, a Rust crate in `rust/`, and a Composer package in `php/`.

To use the package in an application, read `.agents/skills/laravel-jalali/SKILL.md` instead. This file is for changing the package.

## Layout

| Path | Has |
| --- | --- |
| `*.go` | The Go package `jalali`: `calendar.go` counts days, `date.go` and `datetime.go` are the two types, `period.go` is for queries, `package.go` registers it with Laravel |
| `jrule/` | The Go validation rules |
| `rust/src/` | The same in Rust, in files of the same names |
| `php/src/` | The same in PHP, as Eloquent casts. `composer.json` is at the root, because Packagist reads it only there, and `.gitattributes` leaves the other packages out of the download |
| `php/resources/` | Built from `holidays.json` and `locales.json` by `composer resources`. A test compares them |
| `holidays.json`, `locales.json`, `lang/`, `LICENSE` | Shared data. `rust/` has a copy of each, and a test compares them |
| `testdata/` | Reference dates from ICU's Persian calendar |
| `tools/docs/` | The source of the site: `en.md`, `fa.md`, `snippets.md`, `skill.md`, and `build.js` |
| `docs/` | The site on GitHub Pages. Only `style.css`, `site.js`, `fonts/`, and `images/` are written by hand |

## Checks

```shell
gofmt -l . && go vet ./... && go test ./...
cd rust && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
composer install && composer test && composer analyse && composer format -- --test
cd tools/docs && npm install && npm run check && npm run build
```

- A plain `cargo build` fails, because Laravel needs a database feature: add `--features database-sqlite`. The tests turn it on themselves.
- PostgreSQL and MySQL are tested only when `JALALI_TEST_POSTGRES_URL` and `JALALI_TEST_MYSQL_URL` are set, and `JALALI_TEST_DATABASE_URL` for PHP.
- `npm run check` needs the three languages. For one of them: `node check.js php`.
- `go test -run xxx -bench . -benchmem .` and `cargo run --release --example speed --features database-sqlite` measure the speed. `go test -run xxx -fuzz FuzzParse -fuzztime 30s .` tries random text, and so do the other `Fuzz` functions.
- `docs/`, `php/`, `rust/`, and `tools/` have a `go.mod` only to keep them out of the module that Go downloads.

## Rules

- Change Go, Rust, and PHP together, with the same name in each language's style: `AddWorkingDays`, `add_working_days`, and `addWorkingDays`. One difference is on purpose: arithmetic past an end of the calendar stops there in Go and Rust, and throws in PHP.
- A day that isn't in the calendar is an error, never a neighbouring day.
- Dates never change in place. Time zone and language are arguments or settings, never global state of a request.
- The database holds Gregorian `DATE` and `TIMESTAMP` columns. A query on a Jalali period is a range on the column, so that its index is used.
- Leap years follow the 33-year cycle. Don't replace it with an astronomical rule or a table.
- After you change a shared data file, copy it to `rust/` and run `composer resources`.
- Holidays need an official source. Days off that are announced during a year stay out.
- Never edit an HTML or Markdown page in `docs/`, or `.agents/skills/laravel-jalali/SKILL.md`. Edit `tools/docs/` and build.
- Every line of code in the guide is in `snippets.md`, which `npm run check` compiles. A line that ends in `// => text` is also run and compared.
- Write each change of the guide in `en.md` and `fa.md`.
- Don't publish, tag, or change a version. The maintainer does that.
