/// Replaces the Latin and Arabic digits in `text` with Persian ones, so "1405/10/05" becomes
/// "۱۴۰۵/۱۰/۰۵".
#[must_use]
pub fn to_persian_digits(text: &str) -> String {
    replace(text, '۰')
}

/// Replaces the Latin and Persian digits in `text` with Arabic ones, such as "٤" and "٥".
#[must_use]
pub fn to_arabic_digits(text: &str) -> String {
    replace(text, '٠')
}

/// Replaces the Persian and Arabic digits in `text` with Latin ones. Everything in this package
/// that reads a date does so by itself.
#[must_use]
pub fn to_latin_digits(text: &str) -> String {
    replace(text, '0')
}

fn replace(text: &str, zero: char) -> String {
    text.chars()
        .map(|char| {
            ['0', '۰', '٠']
                .into_iter()
                .find_map(|from| (char as u32).checked_sub(from as u32).filter(|digit| *digit <= 9))
                .and_then(|digit| char::from_u32(zero as u32 + digit))
                .unwrap_or(char)
        })
        .collect()
}
