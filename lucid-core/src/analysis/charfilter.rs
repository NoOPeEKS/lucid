use std::borrow::Cow;

pub trait CharFilter {
    fn filter(&self, text: Cow<'_, str>) -> Cow<'_, str>;
}

pub struct HTMLStripFilter {}
pub struct AccentStripFilter {}
pub struct RegexStripFilter {}
