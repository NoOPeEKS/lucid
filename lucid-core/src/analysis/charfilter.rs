use std::borrow::Cow;

pub trait CharFilter {
    fn filter<'a>(&self, text: Cow<'a, str>) -> Cow<'a, str>;
}

pub struct MarkupStripFilter {}

impl MarkupStripFilter {
    pub fn new() -> Self {
        Self {}
    }

    fn is_tag(&self, peeked_str: &str) -> bool {
        if let Some(chr) = peeked_str.chars().next()
            && chr == ' '
        {
            return false;
        }
        peeked_str.find('>').is_some()
    }
}

impl Default for MarkupStripFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl CharFilter for MarkupStripFilter {
    fn filter<'a>(&self, text: Cow<'a, str>) -> Cow<'a, str> {
        let mut modified = false;
        let mut is_tag = false;
        let mut new_text = String::new();
        for (i, c) in text.chars().enumerate() {
            if c == '<' && text.len() - 1 > i {
                let peeked_str = &text[i + 1..];
                is_tag = self.is_tag(peeked_str);
            }
            if is_tag {
                if c == '>' {
                    is_tag = false;
                }
                modified = true;
                continue;
            }
            new_text.push(c);
        }
        if !modified { text } else { Cow::Owned(new_text) }
    }
}

pub struct AccentStripFilter {}
pub struct RegexStripFilter {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_markup_filter_div() {
        let filter = MarkupStripFilter::new();
        let text = "<div>hello world!</div>";
        let new_text = filter.filter(text.into());
        assert_eq!(&new_text, "hello world!");
    }

    #[test]
    fn test_markup_filter_complicated_tags() {
        let filter = MarkupStripFilter::new();
        let text = "<div class=\"potato\"> <b>Potato</b> </div>";
        let new_text = filter.filter(text.into());
        assert_eq!(&new_text, " Potato ");
    }

    #[test]
    fn test_no_tags() {
        let filter = MarkupStripFilter::new();
        let text = "hello world";
        let new_text = filter.filter(text.into());
        assert_eq!(&new_text, "hello world");
    }

    #[test]
    fn test_empty_string() {
        let filter = MarkupStripFilter::new();
        let text = "";
        let new_text = filter.filter(text.into());
        assert_eq!(&new_text, "");
    }

    #[test]
    fn test_only_tags() {
        let filter = MarkupStripFilter::new();
        let text = "<br></br>";
        let new_text = filter.filter(text.into());
        assert_eq!(&new_text, "");
    }

    #[test]
    fn test_unclosed_lt() {
        let filter = MarkupStripFilter::new();
        let text = "hello<world";
        let new_text = filter.filter(text.into());
        assert_eq!(&new_text, "hello<world");
    }

    #[test]
    fn test_lt_at_end() {
        let filter = MarkupStripFilter::new();
        let text = "hello<";
        let new_text = filter.filter(text.into());
        assert_eq!(&new_text, "hello<");
    }

    #[test]
    fn test_lt_gt_no_tag() {
        let filter = MarkupStripFilter::new();
        let text = "a < b > c";
        let new_text = filter.filter(text.into());
        assert_eq!(&new_text, "a < b > c");
    }

    #[test]
    fn test_consecutive_tags() {
        let filter = MarkupStripFilter::new();
        let text = "a<b>c<d>e";
        let new_text = filter.filter(text.into());
        assert_eq!(&new_text, "ace");
    }

    #[test]
    fn test_unicode() {
        let filter = MarkupStripFilter::new();
        let text = "<p>café</p>";
        let new_text = filter.filter(text.into());
        assert_eq!(&new_text, "café");
    }

    #[test]
    fn test_newline_in_tag() {
        let filter = MarkupStripFilter::new();
        let text = "<div\nclass=\"x\">t</div>";
        let new_text = filter.filter(text.into());
        assert_eq!(&new_text, "t");
    }

    #[test]
    fn test_nested_tags() {
        let filter = MarkupStripFilter::new();
        let text = "a<b>c<d>e</d>f</b>g";
        let new_text = filter.filter(text.into());
        assert_eq!(&new_text, "acefg");
    }
}
