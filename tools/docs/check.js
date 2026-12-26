// Compiles the code of snippets.md with both packages, and runs each line that says what it shows:
//
//     node tools/docs/check.js
//
// It writes a test for each package, runs it, and deletes it.
const fs = require("fs");
const path = require("path");
const { spawnSync } = require("child_process");
const { snippets } = require("./snippets");

const root = path.join(__dirname, "../..");
const code = (name, language) => snippets[name][language];

// checked turns `expression // => result` into a call that compares the two.
function checked(text, call) {
  return text
    .split("\n")
    .map((line) => {
      const match = line.match(/^(.*?);?\s*\/\/ => (.*)$/);
      return match ? call(match[1].trim(), JSON.stringify(match[2].trim())) : line;
    })
    .join("\n");
}

const goValues = (name) => checked(code(name, "go"), (expression, result) => `show(t, ${expression}, ${result})`);
const goDate = "date := jalali.D(1405, 10, 5)\nmoment := date.At(14, 30, 0)\n_, _ = date, moment\n";
// An expression alone isn't a statement in Go, so each one is given to use.
const goUsed = (text) => text.replace(/^((?:jalali|date|order|user|due|paid|day)\..*?\))(\s*\/\/.*)?$/gm, "use($1)");

const go = `package jalali_test

import (
	"context"
	"fmt"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/date"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	jalali "github.com/m-negahi/laravel-jalali"
	"github.com/m-negahi/laravel-jalali/jrule"
)

type Order struct {
	model.Model

	ID        int64
	PaidAt    jalali.DateTime
	ShippedOn date.Date
	Total     int64
	CreatedAt time.Time
}

func use(...any) {}

func show(t *testing.T, got any, want string) {
	t.Helper()
	if fmt.Sprint(got) != want {
		t.Errorf("got %v, want %s", got, want)
	}
}

${code("register", "go").replace(/import \([^]*?\n\)\n/, "")}
${code("model", "go")}
${code("model-use", "go")}
${code("form", "go")}
${code("testing", "go")}

var _ = ${code("weekend", "go")}

func answer(orders []Order) *web.Response {
${code("json", "go")}
}

func convert(order Order) {
${goUsed(code("convert", "go"))}
}

func create(ctx context.Context) {
${goUsed(code("create", "go")).replace("date, err := jalali.NewDate", "date, err = jalali.NewDate").replace("date := ", "var err error\ndate := ")}
	use(moment, err)
}

func conversions() {
	{
${code("to-jalali", "go")}
		use(year, month, day, err)
	}
	{
${goUsed(code("to-gregorian", "go"))}
		use(year, month, day, err)
	}
${goUsed(code("digits", "go"))}
}

func TestConverting(t *testing.T) {
	year, month, day, err := jalali.ToJalali(2026, 12, 26)
	show(t, fmt.Sprint(year, month, day, err), "1405 10 5 <nil>")
	y, m, d, err := jalali.ToGregorian(1405, 10, 5)
	show(t, fmt.Sprint(y, int(m), d, err), "2026 12 26 <nil>")
${code("digits", "go").replace(/^(jalali.*?\))\s*\/\/ (.*)$/gm, 'show(t, $1, "$2")')}
${code("leap", "go").replace(/^(jalali.*?\))\s*\/\/ (.*)$/gm, 'show(t, $1, "$2")')}
}

func clock(ctx context.Context, order Order, user User, due jalali.Date) {
${goUsed(code("clock", "go"))}
${goUsed(code("request-language", "go"))}
}

func query(ctx context.Context) error {
${code("query", "go")}
	use(orders, shipped, err)
	{
${goUsed(code("count", "go")).replace(/^(sales\[\d+\]).*$/gm, "use($1, err)")}
	}
${code("months", "go")}
	return nil
}

func TestSnippets(t *testing.T) {
${goDate}
${goValues("read")}
${goValues("change")}
${goValues("compare")}
${goValues("format")}
}

func TestHolidays(t *testing.T) {
	t.Cleanup(func() { _ = jalali.SetHolidays(nil) })
${goUsed(goValues("holiday"))}
${goUsed(goValues("working-days"))}
${code("set-holidays", "go")}
	show(t, err, "<nil>")
	show(t, jalali.D(1406, 2, 5).Holiday(), "سالگرد شرکت")
	show(t, jalali.D(1406, 1, 14).IsHoliday(), "false")
}

func TestParsing(t *testing.T) {
${code("parse", "go").replace(/^(jalali\..*?\))(\s*\/\/ error.*)?$/gm, (_, call, error) => `if _, err := ${call}; (err != nil) != ${Boolean(error)} { t.Error(err) }`)}
}
`;

const rustValues = (name) => checked(code(name, "rust"), (expression, result) => `assert_eq!((${expression}).to_string(), ${result});`);
const rust = `#![allow(unused, clippy::all)]
use laravel::prelude::*;
use laravel::time::{Timestamp as Moment, civil};
use laravel_jalali::{JalaliDate as Date, JalaliDateTime as DateTime};

mod register { ${code("register", "rust")}
}
mod weekend { #[tokio::test] async fn weekend() {
${code("weekend", "rust").replace("Application::configure()", 'Application::configure().for_testing(env!("CARGO_MANIFEST_DIR")).with_providers(|providers| { providers.add(laravel_jalali::JalaliServiceProvider); })').replace("});", "}).create().boot().await.unwrap();\nassert!(!laravel_jalali::jalali!(1405/10/10).is_weekend());")}
} }
mod model_ { ${code("model", "rust")}
${code("model-use", "rust").replace("use laravel_jalali::{JalaliDate, JalaliDateTime};", "")}
}
mod json { ${code("json", "rust")}
}
mod form { ${code("form", "rust")}
}
mod testing { pub fn app() -> laravel::Application { super::register::configure().for_testing(env!("CARGO_MANIFEST_DIR")).create() }
${code("testing", "rust").replace("#[laravel::test]", "#[laravel::test(app = app)]")}
}

#[laravel::model::model]
pub struct Order {
    pub id: i64,
    pub paid_at: DateTime,
    pub shipped_on: civil::Date,
    pub total: i64,
    pub created_at: Moment,
    pub updated_at: Moment,
}

fn convert(order: &Order) { ${code("convert", "rust")}
}
fn clock(order: &Order, birthday: Date, due: Date) { use laravel_jalali::JalaliDate; ${code("clock", "rust")}
${code("request-language", "rust")}
}
async fn query() -> laravel::Result<()> { ${code("query", "rust")}
Ok(()) }
async fn count() -> laravel::Result<()> { ${code("count", "rust")}
Ok(()) }
async fn months() -> laravel::Result<()> { ${code("months", "rust")}
Ok(()) }

mod conversions { use laravel::time::Timestamp;
fn jalali() -> laravel::Result<()> { ${code("to-jalali", "rust")}
Ok(()) }
#[tokio::test] async fn values() {
let (year, month, day) = laravel_jalali::to_jalali(2026, 12, 26).unwrap();
assert_eq!((year, month, day), (1405, 10, 5));
${code("to-gregorian", "rust").replace(/\)\?;/g, ").unwrap();")}
assert_eq!((year, month, day), (2026, 12, 26));
assert_eq!(date.format_gregorian("%Y-%m-%d"), "2026-12-26");
${code("digits", "rust").replace(/^(to_.*?\));\s*\/\/ (.*)$/gm, 'assert_eq!($1, "$2");')}
${code("leap", "rust").replace(/^((?:is|days)_.*?\));\s*\/\/ (.*)$/gm, "assert_eq!($1, $2);")}
} }

#[laravel::test(app = testing::app)]
async fn snippets(_app: laravel::Application) -> laravel::Result<()> {
${code("create", "rust")}
${code("parse", "rust")}
${rustValues("read")}
${rustValues("change")}
${rustValues("compare")}
${rustValues("format")}
use laravel_jalali::Period;
${rustValues("holiday")}
assert_eq!(jalali!(1405/10/16).holiday().unwrap(), "مبعث پیامبر اکرم (ص)");
${rustValues("working-days")}
${code("set-holidays", "rust").replace("jalali, ", "")}
assert!(jalali!(1406/2/5).is_holiday() && !jalali!(1406/1/14).is_holiday());
set_holidays::<String>([]);
    Ok(())
}
`;

function run(file, text, command, args, cwd) {
  fs.writeFileSync(file, text);
  try {
    return spawnSync(command, args, { cwd, stdio: "inherit" }).status;
  } finally {
    fs.unlinkSync(file);
  }
}

const goStatus = run(
  path.join(root, "zz_docs_test.go"),
  go,
  "go",
  ["test", "-run", "Snippets|Parsing|Converting|Holidays|NewYear", "."],
  root,
);
const rustDirectory = path.join(root, "rust");
const rustStatus = run(
  path.join(rustDirectory, "tests/zz_docs.rs"),
  rust,
  "cargo",
  ["test", "-q", "--test", "zz_docs", "--", "--test-threads=1"],
  rustDirectory,
);
process.exit(goStatus || rustStatus);
