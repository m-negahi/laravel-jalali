use laravel::time::Timestamp;
use laravel::time::tz::TimeZone;

use crate::{JalaliDate, JalaliDateTime, Locale, Messages, number_to_words, words};

/// A part of a layout: a letter that stands for a part of a date, or text that stands for itself.
#[derive(Debug, PartialEq)]
pub enum Token {
    Letter(char),
    Text(String),
}

/// The letters that stand for a part of a date.
const LETTERS: &str = "YyomnFMdjSlDwNzWtLQqHGhgisvuAaBeTIPOZcrU";

/// The letters that write a number.
const NUMERIC: &str = "YyomndjwNzWtLqHGhgisvuBUIZ";

/// `strftime`'s directives, as layouts.
fn directive(letter: char) -> Option<&'static str> {
    Some(match letter {
        'a' => "D",
        'A' => "l",
        'd' => "d",
        'e' => "j",
        'j' => "z",
        'u' => "N",
        'w' => "w",
        'U' | 'V' | 'W' => "W",
        'b' | 'h' => "M",
        'B' => "F",
        'm' => "m",
        'g' | 'y' => "y",
        'G' | 'Y' => "Y",
        'H' => "H",
        'I' => "h",
        'k' => "G",
        'l' => "g",
        'M' => "i",
        'p' => "A",
        'P' => "a",
        'S' => "s",
        'r' => "h:i:s A",
        'R' => "H:i",
        'T' | 'X' => "H:i:s",
        'z' => "O",
        'Z' => "T",
        'c' => "D j M H:i:s",
        'D' | 'x' => "d/m/y",
        'F' => "Y-m-d",
        's' => "U",
        'q' => "q",
        'Q' => "Q",
        'n' => "\n",
        't' => "\t",
        _ => return None,
    })
}

pub fn tokens(layout: &str) -> Vec<Token> {
    fn push(tokens: &mut Vec<Token>, char: char) {
        if let Some(Token::Text(text)) = tokens.last_mut() {
            text.push(char);
        } else {
            tokens.push(Token::Text(char.into()));
        }
    }

    let mut tokens = Vec::new();
    let mut chars = layout.chars().peekable();
    while let Some(char) = chars.next() {
        match (char, chars.peek().copied()) {
            ('\\', Some(next)) => {
                chars.next();
                push(&mut tokens, next);
            }
            ('%', Some('%')) => {
                chars.next();
                push(&mut tokens, '%');
            }
            ('%', Some(next)) if let Some(layout) = directive(next) => {
                chars.next();
                for token in self::tokens(layout) {
                    match token {
                        Token::Letter(_) => tokens.push(token),
                        Token::Text(text) => text.chars().for_each(|char| push(&mut tokens, char)),
                    }
                }
            }
            _ if LETTERS.contains(char) => tokens.push(Token::Letter(char)),
            _ => push(&mut tokens, char),
        }
    }

    tokens
}

fn is_number(token: Option<&Token>) -> bool {
    matches!(token, Some(Token::Letter(letter)) if NUMERIC.contains(*letter))
}

pub fn write(time: &JalaliDateTime, locale: &Locale, layout: &str, in_words: bool) -> String {
    let date = time.date();
    let messages = locale.messages();
    let tokens = tokens(layout);

    let mut out = String::new();
    for (index, token) in tokens.iter().enumerate() {
        let before = index.checked_sub(1).and_then(|before| tokens.get(before));
        match token {
            Token::Text(text) => out.push_str(text),
            // In words, the number before it already is an ordinal.
            Token::Letter('S') if in_words && is_number(before) => {}
            Token::Letter('S') => out.push_str(ordinal_suffix(&messages, locale, date.day())),
            Token::Letter(letter) => {
                let text = part(time, date, *letter, &messages);
                match text.parse() {
                    Ok(number) if in_words && is_number(Some(token)) => {
                        let words = number_to_words(number, locale);
                        if tokens.get(index + 1) == Some(&Token::Letter('S')) {
                            out.push_str(&words::ordinal(&words, locale));
                        } else {
                            out.push_str(&words);
                        }
                    }
                    _ => out.push_str(&text),
                }
            }
        }
    }

    out
}

fn ordinal_suffix<'a>(messages: &'a Messages, locale: &Locale, day: i8) -> &'a str {
    match day {
        1 | 21 | 31 if *locale == Locale::ENGLISH => "st",
        2 | 22 if *locale == Locale::ENGLISH => "nd",
        3 | 23 if *locale == Locale::ENGLISH => "rd",
        _ => &messages.ordinal,
    }
}

fn part(time: &JalaliDateTime, date: JalaliDate, letter: char, messages: &Messages) -> String {
    let month = &messages.months[date.month() as usize - 1];
    let weekday = date.weekday() as usize;
    let hour = time.hour();
    let clock = |layout: &str| time.gregorian().strftime(layout).to_string();

    match letter {
        'Y' | 'o' => date.year().to_string(),
        'y' => format!("{:02}", date.year() % 100),
        'm' => format!("{:02}", date.month()),
        'n' => date.month().to_string(),
        'F' => month.clone(),
        'M' => month.chars().take(3).collect(),
        'd' => format!("{:02}", date.day()),
        'j' => date.day().to_string(),
        'l' => messages.weekdays[weekday].clone(),
        'D' => messages.short_weekdays[weekday].clone(),
        'w' => weekday.to_string(),
        'N' => (weekday + 1).to_string(),
        'z' => date.day_of_year().to_string(),
        'W' => date.week_of_year().to_string(),
        't' => date.days_in_month().to_string(),
        'L' => i8::from(date.is_leap_year()).to_string(),
        'q' => date.quarter().to_string(),
        'Q' => messages.seasons[date.quarter() as usize - 1].clone(),
        'H' => format!("{hour:02}"),
        'G' => hour.to_string(),
        'h' => format!("{:02}", (hour + 11) % 12 + 1),
        'g' => ((hour + 11) % 12 + 1).to_string(),
        'i' => format!("{:02}", time.minute()),
        's' => format!("{:02}", time.second()),
        'v' => format!("{:03}", time.subsec_nanosecond() / 1_000_000),
        'u' => format!("{:06}", time.subsec_nanosecond() / 1_000),
        'a' if hour >= 12 => messages.pm.clone(),
        'a' => messages.am.clone(),
        'A' if hour >= 12 => messages.post_meridiem.clone(),
        'A' => messages.ante_meridiem.clone(),
        'B' => format!("{:03}", (time.unix() + 3600).rem_euclid(86_400) * 10 / 864),
        'e' => zone_name(time.time_zone(), time.timestamp()),
        'T' => time
            .time_zone()
            .to_offset_info(time.timestamp())
            .abbreviation()
            .to_owned(),
        'I' => i8::from(time.time_zone().to_offset_info(time.timestamp()).dst().is_dst()).to_string(),
        'P' => clock("%:z"),
        'O' => clock("%z"),
        'Z' => time.gregorian().offset().seconds().to_string(),
        'U' => time.unix().to_string(),
        'c' => format!(
            "{:04}-{:02}-{:02}T{}",
            date.year(),
            date.month(),
            date.day(),
            clock("%H:%M:%S%:z")
        ),
        'r' => format!(
            "{}، {} {month} {} {}",
            messages.short_weekdays[weekday],
            date.day(),
            date.year(),
            clock("%H:%M:%S %:z")
        ),
        _ => letter.to_string(),
    }
}

fn zone_name(timezone: &TimeZone, timestamp: Timestamp) -> String {
    timezone
        .iana_name()
        .map_or_else(|| timezone.to_offset(timestamp).to_string(), str::to_owned)
}
