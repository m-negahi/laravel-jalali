use std::borrow::Cow;

use laravel::time::civil::{self, Time};
use laravel::time::tz::{Offset, TimeZone};

use crate::format::{Token, tokens};
use crate::locale::{Name, languages};
use crate::{JalaliDate, JalaliDateTime, config};

/// The last year that text may hold. A later one is a Gregorian date in a field for a Jalali one,
/// such as what a browser's date input sends, which would otherwise be stored six centuries from
/// now.
const MAX_YEAR: i64 = 1699;

pub fn date(text: &str) -> Option<JalaliDate> {
    let mut reader = Reader::new(text);
    let date = reader.date()?;

    reader.is_done().then_some(date)
}

pub fn datetime(text: &str, timezone: &TimeZone) -> Option<JalaliDateTime> {
    let mut reader = Reader::new(text);
    let date = reader.date()?;
    if reader.is_done() {
        return Some(JalaliDateTime::on(date, Time::midnight(), timezone));
    }
    if !reader.any(" T,،-") {
        return None;
    }
    while reader.any(" -،,") {}

    let hour = reader.number(1, 2)?;
    if !reader.literal(":") {
        return None;
    }
    let minute = reader.number(2, 2)?;
    let (mut second, mut nanosecond) = (0, 0);
    if reader.literal(":") {
        second = reader.number(2, 2)?;
        if reader.literal(".") {
            nanosecond = reader.fraction()?;
        }
    }
    let time = time(hour, minute, second, nanosecond)?;
    if reader.is_done() {
        return Some(JalaliDateTime::on(date, time, timezone));
    }

    reader.any(" ");
    let offset = reader.offset()?;
    reader.is_done().then(|| at_offset(date, time, offset, timezone))
}

/// Reads a time of day, such as `14:30` or `14:30:05`.
pub fn clock(text: &str) -> Option<[i8; 3]> {
    let mut reader = Reader::new(text);
    let mut clock = [0; 3];
    for part in &mut clock {
        *part = reader.number(1, 2)? as i8;
        if !reader.literal(":") {
            return reader.is_done().then_some(clock);
        }
    }

    None
}

pub fn format(layout: &str, text: &str, timezone: &TimeZone) -> Option<JalaliDateTime> {
    let mut reader = Reader::new(text);
    let (mut year, mut month, mut day) = (0, 1, 1);
    let (mut hour, mut minute, mut second, mut nanosecond) = (0, 0, 0, 0);
    let (mut twelve, mut afternoon) = (false, None);
    let (mut unix, mut offset) = (None, None);
    let names = languages();

    for token in tokens(layout.trim()) {
        let letter = match token {
            Token::Letter(letter) => letter,
            Token::Text(text) => {
                if !reader.literal(&text) {
                    return None;
                }
                continue;
            }
        };
        match letter {
            'Y' | 'o' => year = reader.number(4, 4)?,
            'y' => {
                year = 1400 + reader.number(2, 2)?;
                if year >= 1450 {
                    year -= 100;
                }
            }
            'm' | 'n' => month = reader.number(1, 2)?,
            'F' => month = reader.name(&names.months)?,
            'M' => month = reader.name(&names.short_months)?,
            'd' | 'j' => day = reader.number(1, 2)?,
            // A language may not have a suffix to write.
            'S' => {
                reader.name(&names.ordinals);
            }
            'l' => {
                reader.name(&names.weekdays)?;
            }
            'D' => {
                reader.name(&names.short_weekdays)?;
            }
            'H' | 'G' => hour = reader.number(1, 2)?,
            'h' | 'g' => {
                hour = reader.number(1, 2).filter(|hour| (1..=12).contains(hour))?;
                twelve = true;
            }
            'i' => minute = reader.number(2, 2)?,
            's' => second = reader.number(2, 2)?,
            'u' | 'v' => nanosecond = reader.fraction()?,
            'a' | 'A' => {
                let half = reader.name(&names.meridiems).filter(|half| *half > 0)?;
                afternoon = Some(half == 2);
            }
            'P' | 'O' => offset = Some(reader.offset()?),
            'U' => unix = Some(reader.unix()?),
            _ => return None,
        }
    }
    if !reader.is_done() {
        return None;
    }
    if let Some(unix) = unix {
        let time = JalaliDateTime::from_unix(unix).ok()?;
        return Some(time.with_time_zone(timezone.clone()));
    }
    if twelve {
        hour = hour % 12 + if afternoon? { 12 } else { 0 };
    }

    let date = date_of(year, month, day)?;
    let time = time(hour, minute, second, nanosecond)?;
    Some(match offset {
        Some(offset) => at_offset(date, time, offset, timezone),
        None => JalaliDateTime::on(date, time, timezone),
    })
}

fn date_of(year: i64, month: i64, day: i64) -> Option<JalaliDate> {
    if year > MAX_YEAR {
        return None;
    }

    JalaliDate::new(year as i16, month as i8, day as i8).ok()
}

fn time(hour: i64, minute: i64, second: i64, nanosecond: i64) -> Option<Time> {
    if second > 59 {
        return None;
    }

    civil::Time::new(hour as i8, minute as i8, second as i8, nanosecond as i32).ok()
}

fn at_offset(date: JalaliDate, time: Time, offset: Offset, timezone: &TimeZone) -> JalaliDateTime {
    JalaliDateTime::on(date, time, &TimeZone::fixed(offset)).with_time_zone(timezone.clone())
}

/// Reads text from its start.
struct Reader {
    text: String,
    at: usize,
}

/// Makes the ways to type the same text equal: digits, the letters that keyboards type for ی and ک,
/// آ without its sign, half-spaces, runs of spaces, vowel marks, marks that set the text's direction,
/// and case.
pub fn normalize(text: &str) -> Cow<'_, str> {
    // A date that a program wrote has nothing to change.
    if text
        .bytes()
        .all(|byte| byte.is_ascii_graphic() && !byte.is_ascii_uppercase() || byte == b' ')
        && !text.contains("  ")
    {
        return Cow::Borrowed(text);
    }

    let mut out = String::with_capacity(text.len());
    for char in text.chars() {
        let char = match char {
            '۰'..='۹' => latin(char, '۰'),
            '٠'..='٩' => latin(char, '٠'),
            'ي' | 'ى' => 'ی',
            'ك' => 'ک',
            'آ' => 'ا',
            '\u{200c}' => ' ',
            char if char.is_whitespace() => ' ',
            // Vowel marks.
            '\u{0300}'..='\u{036f}' | '\u{064b}'..='\u{065f}' | '\u{0670}' => continue,
            // Marks that set the direction, which come along when text is copied from a page.
            '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}' => {
                continue;
            }
            char => char,
        };
        if char != ' ' || !out.ends_with(' ') {
            out.extend(char.to_lowercase());
        }
    }

    Cow::Owned(out)
}

/// Returns a digit of another alphabet, whose zero is `zero`, as a Latin one.
const fn latin(digit: char, zero: char) -> char {
    (b'0' + (digit as u32 - zero as u32) as u8) as char
}

impl Reader {
    fn new(text: &str) -> Self {
        Self {
            text: normalize(text).trim().to_owned(),
            at: 0,
        }
    }

    fn rest(&self) -> &str {
        &self.text[self.at..]
    }

    fn is_done(&self) -> bool {
        self.rest().is_empty()
    }

    fn literal(&mut self, text: &str) -> bool {
        let text = normalize(text);
        let found = self.rest().starts_with(&*text);
        if found {
            self.at += text.len();
        }

        found
    }

    /// Reads one of the characters in `chars`.
    fn any(&mut self, chars: &str) -> bool {
        let next = self.rest().chars().next();
        let found = next.is_some_and(|next| chars.chars().flat_map(char::to_lowercase).any(|char| char == next));
        if found {
            self.at += next.map_or(0, char::len_utf8);
        }

        found
    }

    fn number(&mut self, least: usize, most: usize) -> Option<i64> {
        let length = self.rest().bytes().take(most).take_while(u8::is_ascii_digit).count();
        if length < least {
            return None;
        }
        let number = self.rest()[..length].parse().ok()?;
        self.at += length;

        Some(number)
    }

    /// Reads the digits after a decimal point as nanoseconds.
    fn fraction(&mut self) -> Option<i64> {
        let before = self.at;
        let number = self.number(1, 9)?;

        Some(number * 10_i64.pow(9 - (self.at - before) as u32))
    }

    fn unix(&mut self) -> Option<i64> {
        let number = self.rest().parse().ok()?;
        self.at = self.text.len();

        Some(number)
    }

    /// Reads `Z`, `+03:30`, `+0330`, or `+03`.
    fn offset(&mut self) -> Option<Offset> {
        if self.any("Z") {
            return Some(Offset::UTC);
        }
        let sign = if self.any("-") {
            -1
        } else if self.any("+") {
            1
        } else {
            return None;
        };
        let hours = self.number(2, 2)?;
        let (mut minutes, mut seconds) = (0, 0);
        if self.literal(":") || !self.is_done() {
            minutes = self.number(2, 2)?;
            // Offsets of the past have seconds, such as Tehran's before 1314.
            let before = self.at;
            self.literal(":");
            seconds = self.number(2, 2).unwrap_or_else(|| {
                self.at = before;
                0
            });
        }
        if hours > 14 || minutes > 59 || seconds > 59 {
            return None;
        }

        Offset::from_seconds(sign * (hours * 3600 + minutes * 60 + seconds) as i32).ok()
    }

    /// Reads a date with its year first, or with a month's name.
    fn date(&mut self) -> Option<JalaliDate> {
        if self.name(&languages().weekdays).is_some() {
            self.any("،,");
            self.any(" ");
        }

        if let Some(year) = self.number(4, 4) {
            let month = if let Some(separator) = ["-", "/", "."].into_iter().find(|separator| self.literal(separator)) {
                let month = self.number(1, 2)?;
                if !self.literal(separator) {
                    return None;
                }
                month
            } else {
                self.month()?
            };
            return date_of(year, month, self.number(1, 2)?);
        }

        let day = self.number(1, 2)?;
        let month = self.month()?;
        date_of(self.number(4, 4)?, month, day)
    }

    /// Reads a month's name, which may have the word for month after it, as in "دی ماه", and the
    /// spaces around it.
    fn month(&mut self) -> Option<i64> {
        self.any(" ");
        let month = self.name(&languages().months)?;
        self.any(" ");
        if self.literal("ماه") {
            self.any(" ");
        }

        Some(month)
    }

    /// Reads one of the names, and returns its position from 1. It returns 0 when languages have
    /// the same text for different positions, and the default language doesn't decide.
    fn name(&mut self, names: &[Name]) -> Option<i64> {
        if self.rest().chars().next().is_none_or(|next| next.is_ascii_digit()) {
            return None;
        }

        let first = names.iter().position(|name| self.rest().starts_with(&name.text))?;
        let found = &names[first];
        self.at += found.text.len();
        let same = || names[first..].iter().take_while(|name| name.text == found.text);
        if same().all(|name| name.position == found.position) {
            return Some(found.position);
        }

        let settings = config::settings();
        let mut ours = same()
            .filter(|name| name.locale == settings.locale.code())
            .map(|name| name.position);

        Some(match (ours.next(), ours.next()) {
            (Some(position), None) => position,
            _ => 0,
        })
    }
}
