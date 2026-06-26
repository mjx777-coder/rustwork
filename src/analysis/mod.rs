mod stats;
mod text;

pub use stats::FontInfo;
pub use stats::Statistics;
pub use stats::TextStats;

use crate::cli::AppError;
use crate::parser::PageInfo;

#[derive(Debug, Clone)]
pub struct AnalysisResult {
    pub file_path: String,
    pub file_size: u64,
    pub metadata: crate::parser::Metadata,
    pub pages: Vec<PageInfo>,
    pub statistics: Statistics,
}

pub fn compute_statistics(pages: &[PageInfo]) -> Result<Statistics, AppError> {
    if pages.is_empty() {
        return Ok(Statistics::default());
    }
    let mut all_text = String::new();
    for page in pages {
        if !all_text.is_empty() {
            all_text.push('\n');
        }
        all_text.push_str(&page.text);
    }
    let ts = TextStats::new(&all_text);
    Ok(Statistics {
        total_chars: ts.char_count(),
        total_words: ts.word_count(),
        total_lines: ts.line_count(),
        has_chinese: ts.detect_language().0,
        has_english: ts.detect_language().1,
        chars_per_page: pages.iter().map(|p| p.text.chars().count()).collect(),
        words_per_page: pages.iter().map(|p| count_words(&p.text)).collect(),
        font_info: {
            let mut map = std::collections::HashMap::new();
            for pg in pages {
                for f in &pg.font_names {
                    *map.entry(f.clone()).or_insert(0) += 1;
                }
            }
            let mut v: Vec<FontInfo> = map
                .into_iter()
                .map(|(n, c)| FontInfo { name: n, count: c })
                .collect();
            v.sort_by_key(|b| std::cmp::Reverse(b.count));
            v
        },
        avg_word_length: if ts.word_count() > 0 {
            ts.char_count() as f64 / ts.word_count() as f64
        } else {
            0.0
        },
        unique_words: {
            let mut set = std::collections::HashSet::new();
            for pg in pages {
                for word in pg.text.split_whitespace() {
                    let w = word.trim_matches(|ch: char| !ch.is_alphanumeric());
                    if !w.is_empty() {
                        set.insert(w.to_lowercase());
                    }
                }
            }
            set.len()
        },
        word_frequency: {
            let mut freq = std::collections::HashMap::new();
            for pg in pages {
                for word in pg.text.split_whitespace() {
                    let w = word
                        .trim_matches(|ch: char| !ch.is_alphanumeric())
                        .to_lowercase();
                    if !w.is_empty() && w.len() > 1 {
                        *freq.entry(w).or_insert(0) += 1;
                    }
                }
            }
            let mut v: Vec<(String, usize)> = freq.into_iter().collect();
            v.sort_by_key(|b| std::cmp::Reverse(b.1));
            v.truncate(10);
            v
        },
    })
}

fn count_words(text: &str) -> usize {
    if text.is_empty() {
        return 0;
    }
    text.split_whitespace().filter(|s| !s.is_empty()).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::PageInfo;

    #[test]
    fn test_compute_statistics_empty() {
        let stats = compute_statistics(&[]).unwrap();
        assert_eq!(stats.total_chars, 0);
    }

    #[test]
    fn test_compute_statistics_basic() {
        let pages = vec![PageInfo {
            number: 1,
            text: "Hello world".to_string(),
            font_names: vec![],
        }];
        let stats = compute_statistics(&pages).unwrap();
        assert_eq!(stats.total_words, 2);
    }

    #[test]
    fn test_count_words() {
        assert_eq!(count_words(""), 0);
        assert_eq!(count_words("hello world"), 2);
        assert_eq!(count_words("hello 世界"), 2);
    }
}
