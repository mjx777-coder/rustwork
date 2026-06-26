use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Statistics {
    pub total_chars: usize,
    pub total_words: usize,
    pub total_lines: usize,
    pub chars_per_page: Vec<usize>,
    pub words_per_page: Vec<usize>,
    pub has_chinese: bool,
    pub has_english: bool,
    pub font_info: Vec<FontInfo>,
    pub avg_word_length: f64,
    pub unique_words: usize,
    pub word_frequency: Vec<(String, usize)>,
}

impl Default for Statistics {
    fn default() -> Self {
        Self {
            total_chars: 0,
            total_words: 0,
            total_lines: 0,
            chars_per_page: Vec::new(),
            words_per_page: Vec::new(),
            has_chinese: false,
            has_english: false,
            avg_word_length: 0.0,
            unique_words: 0,
            word_frequency: Vec::new(),
            font_info: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct FontInfo {
    pub name: String,
    pub count: usize,
}

/// TextStats demonstrates Rust lifetime annotations
pub struct TextStats<'a> {
    text: &'a str,
}

impl<'a> TextStats<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { text }
    }

    pub fn char_count(&self) -> usize {
        self.text.chars().count()
    }

    pub fn word_count(&self) -> usize {
        if self.text.is_empty() {
            return 0;
        }
        self.text
            .split_whitespace()
            .filter(|s| !s.is_empty())
            .count()
    }

    pub fn line_count(&self) -> usize {
        if self.text.is_empty() {
            return 0;
        }
        self.text.lines().count()
    }

    pub fn detect_language(&self) -> (bool, bool) {
        let has_chinese = self.text.chars().any(|c| {
            ('\u{4E00}'..='\u{9FFF}').contains(&c)
                || ('\u{3400}'..='\u{4DBF}').contains(&c)
                || ('\u{F900}'..='\u{FAFF}').contains(&c)
        });
        let has_english = self.text.chars().any(|c| c.is_ascii_alphabetic());
        (has_chinese, has_english)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_stats_empty() {
        let stats = TextStats::new("");
        assert_eq!(stats.char_count(), 0);
        assert_eq!(stats.word_count(), 0);
        assert_eq!(stats.line_count(), 0);
    }

    #[test]
    fn test_text_stats_basic() {
        let stats = TextStats::new("hello world\nfoo bar");
        assert_eq!(stats.char_count(), 19);
        assert_eq!(stats.word_count(), 4);
        assert_eq!(stats.line_count(), 2);
    }

    #[test]
    fn test_detect_language_chinese() {
        let stats = TextStats::new("你好世界");
        let (zh, en) = stats.detect_language();
        assert!(zh);
        assert!(!en);
    }

    #[test]
    fn test_detect_language_mixed() {
        let stats = TextStats::new("Hello 世界");
        assert_eq!(stats.detect_language(), (true, true));
    }

    #[test]
    fn test_statistics_default() {
        let s = Statistics::default();
        assert_eq!(s.total_chars, 0);
    }
}
