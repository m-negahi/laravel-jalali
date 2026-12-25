use crate::Locale;

struct Numerals {
    zero: &'static str,
    minus: &'static str,
    and: &'static str,
    /// What joins the tens and the ones.
    tens_join: &'static str,
    /// 1 to 19.
    ones: [&'static str; 19],
    /// 20 to 90.
    tens: [&'static str; 8],
    /// 100 to 900.
    hundreds: [&'static str; 9],
    scales: [&'static str; 6],
}

#[rustfmt::skip]
static PERSIAN: Numerals = Numerals {
    zero: "صفر",
    minus: "منفی",
    and: " و ",
    tens_join: " و ",
    ones: [
        "یک", "دو", "سه", "چهار", "پنج", "شش", "هفت", "هشت", "نه", "ده",
        "یازده", "دوازده", "سیزده", "چهارده", "پانزده", "شانزده", "هفده", "هجده", "نوزده",
    ],
    tens: ["بیست", "سی", "چهل", "پنجاه", "شصت", "هفتاد", "هشتاد", "نود"],
    hundreds: ["صد", "دویست", "سیصد", "چهارصد", "پانصد", "ششصد", "هفتصد", "هشتصد", "نهصد"],
    scales: ["هزار", "میلیون", "میلیارد", "تریلیون", "کوادریلیون", "کوینتیلیون"],
};

#[rustfmt::skip]
static ENGLISH: Numerals = Numerals {
    zero: "zero",
    minus: "minus",
    and: " ",
    tens_join: "-",
    ones: [
        "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen",
    ],
    tens: ["twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"],
    hundreds: [
        "one hundred", "two hundred", "three hundred", "four hundred", "five hundred",
        "six hundred", "seven hundred", "eight hundred", "nine hundred",
    ],
    scales: ["thousand", "million", "billion", "trillion", "quadrillion", "quintillion"],
};

/// Writes a number in words, such as "یک هزار و چهارصد و پنج" for 1405. English writes English
/// words, and every other language Persian ones.
#[must_use]
pub fn number_to_words(number: i64, locale: &Locale) -> String {
    let words = if *locale == Locale::ENGLISH { &ENGLISH } else { &PERSIAN };
    if number == 0 {
        return words.zero.to_owned();
    }

    let mut rest = number.unsigned_abs();
    let mut groups = Vec::new();
    for scale in std::iter::once(None).chain(words.scales.iter().map(Some)) {
        let group = (rest % 1000) as usize;
        rest /= 1000;
        if group > 0 {
            groups.push(match scale {
                Some(scale) => format!("{} {scale}", words.group(group)),
                None => words.group(group),
            });
        }
    }
    groups.reverse();
    let text = groups.join(words.and);

    if number < 0 {
        format!("{} {text}", words.minus)
    } else {
        text
    }
}

impl Numerals {
    fn group(&self, number: usize) -> String {
        let mut parts = Vec::new();
        if number >= 100 {
            parts.push(self.hundreds[number / 100 - 1].to_owned());
        }
        match number % 100 {
            0 => {}
            rest @ 1..20 => parts.push(self.ones[rest - 1].to_owned()),
            rest if rest % 10 == 0 => parts.push(self.tens[rest / 10 - 2].to_owned()),
            rest => parts.push(format!(
                "{}{}{}",
                self.tens[rest / 10 - 2],
                self.tens_join,
                self.ones[rest % 10 - 1]
            )),
        }

        parts.join(self.and)
    }
}

/// Turns a number in words into its ordinal, such as "سوم" or "twenty-first".
pub fn ordinal(words: &str, locale: &Locale) -> String {
    if *locale == Locale::ENGLISH {
        return [
            ("one", "first"),
            ("two", "second"),
            ("three", "third"),
            ("five", "fifth"),
            ("eight", "eighth"),
            ("nine", "ninth"),
            ("twelve", "twelfth"),
            ("y", "ieth"),
        ]
        .into_iter()
        .find_map(|(cardinal, ordinal)| words.strip_suffix(cardinal).map(|stem| format!("{stem}{ordinal}")))
        .unwrap_or_else(|| format!("{words}th"));
    }

    if let Some(stem) = words.strip_suffix("سه") {
        format!("{stem}سوم")
    } else if words.ends_with("سی") {
        format!("{words}\u{200c}ام")
    } else {
        format!("{words}م")
    }
}
