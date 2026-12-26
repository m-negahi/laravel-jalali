use laravel::validation::__private::{Decoded, Project, ProjectContext};
use laravel::validation::InputValue;

use crate::{JalaliDate, JalaliDateTime};

// Laravel asks this trait of every type that a form's field may have, and has no public way to
// implement it for a type that isn't an enum or a wrapper.
//
// A rule sees a value as text, and the rules in `jrule` read Jalali text. So this gives them the date
// that the form holds, in place of the Gregorian one or of the text that was sent.

impl Project for JalaliDate {
    fn project<'a>(&'a self, _: Option<&'a InputValue>, _: &ProjectContext) -> Decoded<'a> {
        Decoded::String(self.to_text().into())
    }
}

impl Project for JalaliDateTime {
    fn project<'a>(&'a self, _: Option<&'a InputValue>, _: &ProjectContext) -> Decoded<'a> {
        Decoded::String(self.format("Y-m-d\\TH:i:s.uP").into())
    }
}

impl JalaliDate {
    /// Returns text that reads back as this date in any default format, as one such as `Y-d-m`
    /// reads 1405-10-05 as another day.
    fn to_text(self) -> String {
        let text = self.to_string();
        if text.parse() == Ok(self) {
            return text;
        }

        self.format("Y-m-d")
    }
}
