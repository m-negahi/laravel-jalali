use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;
use laravel::time::{Timestamp, ZonedDateTime, civil};
use laravel::view::minijinja::value::Value;
use laravel::view::minijinja::{Error, ErrorKind};

use crate::{JalaliConfig, JalaliDate, JalaliDateTime, configure, to_persian_digits};

/// Installs the Jalali calendar in a Laravel application:
///
/// ```
/// use laravel::Application;
/// use laravel_jalali::JalaliServiceProvider;
///
/// # fn configure() -> laravel::foundation::ApplicationBuilder {
/// Application::configure().with_providers(|providers| {
///     providers.add(JalaliServiceProvider);
/// })
/// # }
/// ```
///
/// It reads [`JalaliConfig`] from the environment, translates the validation messages, and adds the
/// view filters:
///
/// | Filter | Shows |
/// | --- | --- |
/// | `{{ order.created_at\|jdate }}` | 5 دی 1405 |
/// | `{{ order.created_at\|jdate("Y/m/d H:i") }}` | 1405/10/05 14:30 |
/// | `{{ order.created_at\|jago }}` | 3 دقیقه قبل |
/// | `{{ order.created_at\|jwords("l jS F Y") }}` | شنبه پنجم دی یک هزار و چهارصد و پنج |
/// | `{{ order.created_at\|jdate\|jdigits }}` | ۵ دی ۱۴۰۵ |
///
/// Each takes a `Timestamp`, a `ZonedDateTime`, a `civil::Date`, a [`JalaliDateTime`], or a
/// [`JalaliDate`], and shows nothing for `None`.
pub struct JalaliServiceProvider;

impl ServiceProvider for JalaliServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.translations(laravel::embed!("lang"));
        app.views().minijinja(|environment| {
            environment.add_filter("jdate", |value: Value, layout: Option<String>| {
                show(&value, |time, _| time.format(layout.as_deref().unwrap_or("j F Y")))
            });
            environment.add_filter("jwords", |value: Value, layout: Option<String>| {
                show(&value, |time, _| {
                    time.format_word(layout.as_deref().unwrap_or("l jS F Y"))
                })
            });
            environment.add_filter("jago", |value: Value| {
                show(&value, |time, is_day| {
                    if is_day {
                        time.date().for_humans()
                    } else {
                        time.for_humans()
                    }
                })
            });
            environment.add_filter("jdigits", |value: Value| to_persian_digits(&value.to_string()));
        });
    }

    async fn boot(&self, _: &Container) -> laravel::Result<()> {
        configure(laravel::config().section::<JalaliConfig>().clone())?;

        Ok(())
    }
}

/// Shows a view's value, which arrives as the text that it serializes to. The function takes the
/// moment, and whether the value is a date without a time.
fn show(value: &Value, format: impl FnOnce(&JalaliDateTime, bool) -> String) -> Result<String, Error> {
    if value.is_none() || value.is_undefined() {
        return Ok(String::new());
    }
    let Some(text) = value.as_str() else {
        return Err(not_a_date(value));
    };
    if text.is_empty() {
        return Ok(String::new());
    }

    let (time, is_day) = read(text).ok_or_else(|| not_a_date(value))?;
    Ok(format(&time, is_day))
}

fn read(text: &str) -> Option<(JalaliDateTime, bool)> {
    if let Ok(date) = text.parse::<JalaliDate>() {
        return Some((date.start_of_day(), true));
    }
    if let Ok(time) = text.parse::<JalaliDateTime>() {
        return Some((time, false));
    }
    if let Ok(time) = text.parse::<Timestamp>() {
        return Some((time.into(), false));
    }
    if let Ok(time) = text.parse::<ZonedDateTime>() {
        return Some((time.into(), false));
    }
    let date = text.parse::<civil::Date>().ok()?;

    Some((JalaliDate::from(date).start_of_day(), true))
}

fn not_a_date(value: &Value) -> Error {
    Error::new(ErrorKind::InvalidOperation, format!("`{value}` isn't a date"))
}
