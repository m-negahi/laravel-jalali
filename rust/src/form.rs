use laravel::validation::__private::{Decoded, Project, ProjectContext};
use laravel::validation::InputValue;

use crate::{JalaliDate, JalaliDateTime};

// Laravel asks this trait of every type that a form's field may have, and has no public way to
// implement it for a type that isn't an enum or a wrapper.

impl Project for JalaliDate {
    fn project<'a>(&'a self, _: Option<&'a InputValue>, _: &ProjectContext) -> Decoded<'a> {
        Decoded::Date(self.gregorian())
    }
}

impl Project for JalaliDateTime {
    fn project<'a>(&'a self, _: Option<&'a InputValue>, _: &ProjectContext) -> Decoded<'a> {
        Decoded::Timestamp(self.timestamp())
    }
}
