use std::borrow::Cow;

pub trait Normalizer {
    fn normalize(&self, text: Cow<'_, str>) -> Cow<'_, str>;
}

pub trait Filterer {
    fn filter(&self, text: Cow<'_, str>) -> Cow<'_, str>;
}

pub trait Tokenizer {
    fn tokenize(&self, text: Cow<'_, str>) -> Vec<Cow<'_, str>>;
}

pub trait StopwordBag {
    fn remove_stopwords(&self, words: Vec<Cow<'_, str>>) -> Vec<Cow<'_, str>>;
}

pub trait Stemmer {
    fn stem(&self, words: Vec<Cow<'_, str>>) -> Vec<Cow<'_, str>>;
}
