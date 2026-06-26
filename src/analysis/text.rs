/// Detect language of text - checks for Chinese and English
#[allow(dead_code)]
pub fn detect_language(text: &str) -> (bool, bool) {
    let has_chinese = text.chars().any(is_cjk);
    let has_english = text.chars().any(|c| c.is_ascii_alphabetic());
    (has_chinese, has_english)
}

/// Check if a character is CJK (Chinese, Japanese, Korean)
#[allow(dead_code)]
pub fn is_cjk(c: char) -> bool {
    ('\u{4E00}'..='\u{9FFF}').contains(&c)
        || ('\u{3400}'..='\u{4DBF}').contains(&c)
        || ('\u{F900}'..='\u{FAFF}').contains(&c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_language_all_cases() {
        assert_eq!(detect_language(""), (false, false));
        assert_eq!(detect_language("Hello"), (false, true));
        assert_eq!(detect_language("你好"), (true, false));
        assert_eq!(detect_language("Hello 你好"), (true, true));
    }
}
