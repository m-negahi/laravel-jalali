//! The settings are the process's, so they have a test binary of their own.

use laravel::Application;
use laravel::time::Timestamp;
use laravel_jalali::{JalaliConfig, JalaliServiceProvider, ToJalali, Weekday, configure};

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
}
