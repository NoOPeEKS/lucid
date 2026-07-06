use std::borrow::Cow;

pub trait Tokenizer {
    fn tokenize(&self, text: Cow<'_, str>) -> Vec<Cow<'_, str>>;
}

pub struct StandardTokenizer {}
