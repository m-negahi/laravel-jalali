# Contributing

Thank you for helping to improve laravel-jalali! These rules follow those of [Laravel Go](https://github.com/laravel/go-framework/blob/HEAD/CONTRIBUTING.md) and [Laravel Rust](https://github.com/laravel/rust-framework/blob/HEAD/CONTRIBUTING.md), with one difference: this repository accepts pull requests. [راهنمای فارسی](CONTRIBUTING.fa.md)

## How an issue becomes a change

1. You open an [issue](https://github.com/m-negahi/laravel-jalali/issues/new/choose) that describes a bug or an idea.
2. We agree on the change there. Small fixes, such as a typo or a wrong holiday, can skip this step.
3. You, or we, open a pull request that links to the issue.

An issue is enough. You don't need to write the code.

## Reporting bugs

Search the existing issues first. A good report lets someone else see the problem without guessing:

- The date and the code that show it, as short as you can make them.
- What you expected, and where that comes from, such as an official calendar.
- What happened instead, with the full error message.
- Go, Rust, or PHP, and the versions of laravel-jalali and Laravel.

## Suggesting features

Start with the problem in your application, not with the name of a method. Then show the code that you would like to write, in Go, Rust, or PHP.

## Changing the holidays

Holidays are in `holidays.json`. A pull request for a new year needs a link to the official calendar, or to a news agency that published it. Days off that the government announces during a year don't belong in the package: an application [adds them itself](https://m-negahi.github.io/laravel-jalali/holidays/#change).

## Pull requests

A change is ready when:

- **Go, Rust, and PHP all have it**, with the same name in each language's style. If you know only one of them, say so, and we will write the others.
- **A test fails without it.** Dates near the end of Esfand, leap years, and the two halves of the year are where mistakes hide.
- **The documentation has it**, in English and in Persian.
- **Every check passes:**

```shell
gofmt -l . && go vet ./... && go test ./...
cd rust && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
composer install && composer test && composer analyse && composer format -- --test
```

The tests use SQLite. To run them on the other databases too, as GitHub does, set `JALALI_TEST_POSTGRES_URL` and `JALALI_TEST_MYSQL_URL` to an empty database, and `JALALI_TEST_DATABASE_URL` for PHP.

The site in `docs` is generated. Edit `tools/docs/en.md`, `fa.md`, and `snippets.md`, then run this in `tools/docs`:

```shell
npm install
npm run check   # compiles and runs the code of the guide
npm run build
```

[AGENTS.md](AGENTS.md) describes the layout of the repository. It is written for AI agents, and useful to people too. You may use an AI agent for a change, but read and test the result before you send it.

## Security vulnerabilities

Please don't open an issue. Follow the [security policy](SECURITY.md) to report it privately.
