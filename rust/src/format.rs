use std::borrow::Cow;
use std::sync::Arc;

use laravel::time::Timestamp;
use laravel::time::civil::Time;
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
        'U'..='W' => "W",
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

/// Splits a layout for the parser.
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

/// Writes `date` in a layout. `time` is its moment, or `None` for a date without a time, which is
/// at midnight and needs a time zone only when the layout shows one.
pub fn write(date: JalaliDate, time: Option<&JalaliDateTime>, locale: &Locale, layout: &str, in_words: bool) -> String {
    let mut writer = Writer {
        date,
        clock: time.map_or_else(Time::midnight, JalaliDateTime::time),
        time: time.map(Cow::Borrowed),
        locale,
        messages: locale.messages(),
        in_words,
        number: None,
        out: String::with_capacity(layout.len() * 4),
    };
    writer.layout(layout);
    writer.flush();

    writer.out
}

struct Writer<'a> {
    date: JalaliDate,
    clock: Time,
    time: Option<Cow<'a, JalaliDateTime>>,
    locale: &'a Locale,
    messages: Arc<Messages>,
    in_words: bool,
    /// A number in words that waits for the letter after it, because an `S` makes it an ordinal.
    number: Option<String>,
    out: String,
}

impl Writer<'_> {
    fn layout(&mut self, layout: &str) {
        let mut chars = layout.chars().peekable();
        while let Some(char) = chars.next() {
            match (char, chars.peek().copied()) {
                ('\\', Some(next)) => {
                    chars.next();
                    self.char(next);
                }
                ('%', Some('%')) => {
                    chars.next();
                    self.char('%');
                }
                ('%', Some(next)) if let Some(layout) = directive(next) => {
                    chars.next();
                    self.layout(layout);
                }
                ('S', _) => {
                    if let Some(number) = self.number.take() {
                        self.out.push_str(&words::ordinal(&number, self.locale));
                    } else {
                        let suffix = ordinal_suffix(&self.messages, self.locale, self.date.day());
                        self.out.push_str(suffix);
                    }
                }
                _ if self.in_words && NUMERIC.contains(char) => {
                    self.flush();
                    let start = self.out.len();
                    self.letter(char);
                    let number = self.out[start..].parse().unwrap_or_default();
                    self.out.truncate(start);
                    self.number = Some(number_to_words(number, self.locale));
                }
                _ => {
                    self.flush();
                    self.letter(char);
                }
            }
        }
    }

    /// Writes the number that no `S` follows.
    fn flush(&mut self) {
        if let Some(number) = self.number.take() {
            self.out.push_str(&number);
        }
    }

    fn char(&mut self, char: char) {
        self.flush();
        self.out.push(char);
    }

    /// Writes a number with zeros before it up to a width.
    fn pad(&mut self, number: impl Into<i64>, width: usize) {
        let mut digits = [b'0'; 20];
        let mut rest = number.into().unsigned_abs();
        let mut start = digits.len();
        while rest > 0 || digits.len() - start < width {
            start -= 1;
            digits[start] = b'0' + (rest % 10) as u8;
            rest /= 10;
        }
        self.out.extend(digits[start..].iter().map(|digit| char::from(*digit)));
    }

    fn time(&mut self) -> &JalaliDateTime {
        let date = self.date;

        self.time.get_or_insert_with(|| Cow::Owned(date.start_of_day()))
    }

    fn letter(&mut self, letter: char) {
        let date = self.date;
        let messages = Arc::clone(&self.messages);
        let weekday = date.weekday();
        let month = &messages.months[date.month() as usize - 1];

        match letter {
            'Y' | 'o' => self.pad(date.year(), 4),
            'y' => self.pad(date.year() % 100, 2),
            'm' => self.pad(date.month(), 2),
            'n' => self.pad(date.month(), 1),
            'F' => self.out.push_str(month),
            'M' => self.out.extend(month.chars().take(3)),
            'd' => self.pad(date.day(), 2),
            'j' => self.pad(date.day(), 1),
            'l' => self.out.push_str(&messages.weekdays[weekday as usize]),
            'D' => self.out.push_str(&messages.short_weekdays[weekday as usize]),
            'w' => self.pad(weekday.number(), 1),
            'N' => self.pad(weekday.number() + 1, 1),
            'z' => self.pad(date.day_of_year(), 1),
            'W' => self.pad(date.week_of_year(), 1),
            't' => self.pad(date.days_in_month(), 1),
            'L' => self.pad(date.is_leap_year(), 1),
            'q' => self.pad(date.quarter(), 1),
            'Q' => self.out.push_str(&messages.seasons[date.quarter() as usize - 1]),
            'H' => self.pad(self.clock.hour(), 2),
            'G' => self.pad(self.clock.hour(), 1),
            'h' => self.pad((self.clock.hour() + 11) % 12 + 1, 2),
            'g' => self.pad((self.clock.hour() + 11) % 12 + 1, 1),
            'i' => self.pad(self.clock.minute(), 2),
            's' => self.pad(self.clock.second(), 2),
            'v' => self.pad(self.clock.subsec_nanosecond() / 1_000_000, 3),
            'u' => self.pad(self.clock.subsec_nanosecond() / 1_000, 6),
            'a' if self.clock.hour() >= 12 => self.out.push_str(&messages.pm),
            'a' => self.out.push_str(&messages.am),
            'A' if self.clock.hour() >= 12 => self.out.push_str(&messages.post_meridiem),
            'A' => self.out.push_str(&messages.ante_meridiem),
            'B' => {
                let beats = (self.time().unix() + 3600).rem_euclid(86_400) * 10 / 864;
                self.pad(beats, 3);
            }
            'e' => {
                let time = self.time();
                let name = zone_name(time.time_zone(), time.timestamp());
                self.out.push_str(&name);
            }
            'T' => {
                let time = self.time();
                let info = time.time_zone().to_offset_info(time.timestamp());
                let abbreviation = info.abbreviation().to_owned();
                self.out.push_str(&abbreviation);
            }
            'I' => {
                let time = self.time();
                let is_dst = time.time_zone().to_offset_info(time.timestamp()).dst().is_dst();
                self.pad(is_dst, 1);
            }
            'P' => self.offset(":"),
            'O' => self.offset(""),
            'Z' => {
                let seconds = self.seconds();
                self.out.push_str(&seconds.to_string());
            }
            'U' => {
                let seconds = self.time().unix();
                self.out.push_str(&seconds.to_string());
            }
            'c' => {
                self.letters("Y-m-d");
                self.out.push('T');
                self.letters("H:i:sP");
            }
            'r' => {
                self.letter('D');
                self.out.push_str("، ");
                self.letters("j F Y H:i:s P");
            }
            _ => self.out.push(letter),
        }
    }

    /// Writes the letters of a layout that has only letters and punctuation.
    fn letters(&mut self, layout: &str) {
        layout.chars().for_each(|letter| self.letter(letter));
    }

    /// Returns the offset from UTC. That of a date without a time makes its midnight the start of
    /// the day, even when the clock skips midnight.
    fn seconds(&mut self) -> i64 {
        if let Some(Cow::Borrowed(time)) = self.time {
            return time.gregorian().offset().seconds().into();
        }
        let midnight = JalaliDateTime::on(self.date, Time::midnight(), &TimeZone::UTC);

        midnight.unix() - self.time().unix()
    }

    /// Writes the offset from UTC. Those of the past, such as Tehran's before 1314, also had
    /// seconds.
    fn offset(&mut self, separator: &str) {
        let offset = self.seconds();
        self.out.push(if offset < 0 { '-' } else { '+' });
        let offset = offset.abs();
        self.pad(offset / 3600, 2);
        self.out.push_str(separator);
        self.pad(offset / 60 % 60, 2);
        if offset % 60 != 0 {
            self.out.push_str(separator);
            self.pad(offset % 60, 2);
        }
    }
}

fn ordinal_suffix<'a>(messages: &'a Messages, locale: &Locale, day: i8) -> &'a str {
    match day {
        1 | 21 | 31 if *locale == Locale::ENGLISH => "st",
        2 | 22 if *locale == Locale::ENGLISH => "nd",
        3 | 23 if *locale == Locale::ENGLISH => "rd",
        _ => &messages.ordinal,
    }
}

fn zone_name(timezone: &TimeZone, timestamp: Timestamp) -> String {
    timezone
        .iana_name()
        .map_or_else(|| timezone.to_offset(timestamp).to_string(), str::to_owned)
}
