//! Prints how long the common calls take: `cargo run --release --example speed --features database-sqlite`.

use std::hint::black_box;
use std::time::Instant;

use laravel::time::Timestamp;
use laravel_jalali::{JalaliDate, JalaliDateTime, jalali};

fn measure<T>(name: &str, mut call: impl FnMut() -> T) {
    const CALLS: u32 = 200_000;
    let best = (0..5)
        .map(|_| {
            let start = Instant::now();
            for _ in 0..CALLS {
                black_box(call());
            }
            start.elapsed() / CALLS
        })
        .min()
        .unwrap_or_default();

    println!("{name:<16}{:>7} ns", best.as_nanos());
}

fn main() {
    let date = jalali!(1405 / 10 / 5);
    let time = date.at(14, 30, 0).expect("a time of day");
    let later = time.add_minutes(3);
    let now: Timestamp = "2026-12-26T11:00:00Z".parse().expect("a timestamp");
    let json = serde_json::to_string(&time).expect("a date in JSON");

    measure("from", || JalaliDateTime::from(black_box(now)).date());
    measure("gregorian", || black_box(date).gregorian());
    measure("format numbers", || time.format(black_box("Y/m/d H:i")));
    measure("format names", || time.format(black_box("l j F Y")));
    measure("format date", || black_box(date).to_string());
    for (name, text) in [
        ("parse date", "1405/10/05"),
        ("parse persian", "۱۴۰۵/۱۰/۰۵"),
        ("parse names", "شنبه 5 دی 1405"),
        ("parse time", "1405-10-05 14:30:00"),
    ] {
        measure(name, || JalaliDateTime::parse(black_box(text)));
    }
    measure("parse layout", || {
        JalaliDate::parse_format("d/m/Y", black_box("05/10/1405"))
    });
    measure("write json", || serde_json::to_string(black_box(&time)));
    measure("read json", || serde_json::from_str::<JalaliDateTime>(black_box(&json)));
    measure("working days", || jalali!(1405 / 1 / 1).add_working_days(black_box(20)));
    measure("for humans", || time.diff_for_humans(black_box(&later)));
}
