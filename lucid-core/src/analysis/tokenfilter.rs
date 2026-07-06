use std::borrow::Cow;

pub trait TokenFilter {
    fn filter(&self, words: Vec<Cow<'_, str>>) -> Vec<Cow<'_, str>>;
}

pub struct StopwordFilter {}
pub struct LowercaseFilter {}
pub struct PorterStemmerFilter {}
