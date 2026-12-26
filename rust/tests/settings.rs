//! The settings are the process's, so they have a test binary of their own.

use laravel::Application;
use laravel::time::Timestamp;
use laravel_jalali::{JalaliConfig, JalaliServiceProvider, ToJalali, Weekday, configure, jalali};

fn application(env: &[(&'static str, &'static str)]) -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs(env.iter().copied())
        .with_providers(|providers| {
            providers.add(JalaliServiceProvider);
        })
        .create()
}

#[tokio::test]
async fn settings_come_from_the_environment() {
    let evening: Timestamp = "2026-12-25T21:00:00Z".parse().unwrap();

    application(&[
        ("JALALI_TIMEZONE", "Asia/Kabul"),
        ("JALALI_LOCALE", "fa-AF"),
        ("JALALI_DATE_FORMAT", "Y/m/d"),
        ("JALALI_DATETIME_FORMAT", "Y/m/d H:i"),
    ])
    .boot()
    .await
    .unwrap();
    assert_eq!(evening.to_jalali().to_string(), "1405/10/05 01:30");
    assert_eq!(evening.to_jalali().format("j F"), "5 جدی");

    let file = std::env::temp_dir().join("jalali-holidays.json");
    std::fs::write(&file, r#"{"1406-02-05": "سالگرد شرکت", "1406-01-14": null}"#).unwrap();
    application(&[("JALALI_HOLIDAYS", file.to_str().unwrap().to_owned().leak())])
        .boot()
        .await
        .unwrap();
    assert_eq!(jalali!(1406 / 2 / 5).holiday().as_deref(), Some("سالگرد شرکت"));
    assert!(!jalali!(1406 / 1 / 14).is_holiday());
    configure(JalaliConfig {
        holidays_file: Some(file.to_str().unwrap().to_owned()),
        holidays: [(jalali!(1406 / 2 / 5), String::new())].into(),
        ..JalaliConfig::default()
    })
    .unwrap();
    assert!(!jalali!(1406 / 2 / 5).is_holiday());
    std::fs::write(&file, r#"{"1404-12-30": "x"}"#).unwrap();
    for (path, says) in [
        (file.to_str().unwrap(), "JSON object"),
        ("/no/such/file.json", "JALALI_HOLIDAYS"),
    ] {
        let error = configure(JalaliConfig {
            holidays_file: Some(path.to_owned()),
            ..JalaliConfig::default()
        })
        .unwrap_err();
        assert!(error.to_string().contains(says), "{error}");
    }

    for variable in ["JALALI_TIMEZONE", "JALALI_LOCALE"] {
        let error = application(&[(variable, "Tehran")]).boot().await.unwrap_err();
        assert!(error.to_string().contains(variable), "{error}");
    }

    configure(JalaliConfig {
        weekend: vec![Weekday::Friday],
        ..JalaliConfig::default()
    })
    .unwrap();
    assert!(!evening.to_jalali().date().add_days(5).is_weekend());
    assert!(evening.to_jalali().date().add_days(6).is_weekend());

    configure(JalaliConfig {
        locale: "en".to_owned(),
        weekend: (0..7)
            .map(|day| jalali!(1405 / 10 / 5).add_days(day).weekday())
            .collect(),
        ..JalaliConfig::default()
    })
    .unwrap();
    assert_eq!(jalali!(1405 / 1 / 1).holiday().unwrap(), "Nowruz, Eid al-Fitr");
    // No day is a working day, and the search for one ends.
    assert!(jalali!(1405 / 1 / 1).add_working_days(1) > jalali!(1405 / 1 / 1));
}
