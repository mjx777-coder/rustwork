use super::OutputFormatter;
use crate::analysis::AnalysisResult;
use crate::cli::AppError;
use serde::Serialize;

pub struct JsonFormatter;

impl OutputFormatter for JsonFormatter {
    fn format(&self, result: &AnalysisResult) -> Result<String, AppError> {
        serde_json::to_string_pretty(&JsonOutput::from(result))
            .map_err(|e| AppError::Io(std::io::Error::other(e)))
    }
}

#[derive(Serialize)]
struct JsonOutput {
    file_path: String,
    file_size: u64,
    file_size_formatted: String,
    metadata: MetadataJson,
    statistics: StatisticsJson,
    pages: Vec<PageJson>,
}

#[derive(Serialize)]
struct MetadataJson {
    pdf_version: String,
    page_count: usize,
    title: Option<String>,
    author: Option<String>,
    subject: Option<String>,
    creator: Option<String>,
    producer: Option<String>,
    creation_date: Option<String>,
    mod_date: Option<String>,
}

#[derive(Serialize)]
struct StatisticsJson {
    total_chars: usize,
    total_words: usize,
    total_lines: usize,
    has_chinese: bool,
    has_english: bool,
    avg_word_length: f64,
    unique_words: usize,
    chars_per_page: Vec<usize>,
    words_per_page: Vec<usize>,
    font_info: Vec<FontJson>,
    word_frequency: Vec<FreqJson>,
}

#[derive(Serialize)]
struct FontJson {
    name: String,
    count: usize,
}

#[derive(Serialize)]
struct FreqJson {
    word: String,
    count: usize,
}

#[derive(Serialize)]
struct PageJson {
    number: usize,
    char_count: usize,
    word_count: usize,
    text_preview: String,
}

impl From<&AnalysisResult> for JsonOutput {
    fn from(result: &AnalysisResult) -> Self {
        let pages: Vec<PageJson> = result
            .pages
            .iter()
            .enumerate()
            .map(|(i, page)| {
                let preview: String = page.text.chars().take(100).collect();
                let preview = if page.text.chars().count() > 100 {
                    format!("{}...", preview)
                } else {
                    preview
                };
                PageJson {
                    number: page.number,
                    char_count: result
                        .statistics
                        .chars_per_page
                        .get(i)
                        .copied()
                        .unwrap_or(0),
                    word_count: result
                        .statistics
                        .words_per_page
                        .get(i)
                        .copied()
                        .unwrap_or(0),
                    text_preview: preview,
                }
            })
            .collect();
        let font_info: Vec<FontJson> = result
            .statistics
            .font_info
            .iter()
            .map(|f| FontJson {
                name: f.name.clone(),
                count: f.count,
            })
            .collect();
        JsonOutput {
            file_path: result.file_path.clone(),
            file_size: result.file_size,
            file_size_formatted: format_size(result.file_size),
            metadata: MetadataJson {
                pdf_version: result.metadata.pdf_version.clone(),
                page_count: result.metadata.page_count,
                title: result.metadata.title.clone(),
                author: result.metadata.author.clone(),
                subject: result.metadata.subject.clone(),
                creator: result.metadata.creator.clone(),
                producer: result.metadata.producer.clone(),
                creation_date: result.metadata.creation_date.clone(),
                mod_date: result.metadata.mod_date.clone(),
            },
            statistics: StatisticsJson {
                total_chars: result.statistics.total_chars,
                total_words: result.statistics.total_words,
                total_lines: result.statistics.total_lines,
                has_chinese: result.statistics.has_chinese,
                has_english: result.statistics.has_english,
                avg_word_length: result.statistics.avg_word_length,
                unique_words: result.statistics.unique_words,
                chars_per_page: result.statistics.chars_per_page.clone(),
                words_per_page: result.statistics.words_per_page.clone(),
                font_info,
                word_frequency: result
                    .statistics
                    .word_frequency
                    .iter()
                    .map(|(w, c)| FreqJson {
                        word: w.clone(),
                        count: *c,
                    })
                    .collect(),
            },
            pages,
        }
    }
}

fn format_size(size: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    if size >= MB {
        format!("{:.2} MB", size as f64 / MB as f64)
    } else if size >= KB {
        format!("{:.2} KB", size as f64 / KB as f64)
    } else {
        format!("{} B", size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{AnalysisResult, Statistics};
    use crate::parser::Metadata;
    use crate::parser::PageInfo;

    fn dummy() -> AnalysisResult {
        AnalysisResult {
            file_path: "/tmp/test.pdf".to_string(),
            file_size: 12345,
            metadata: Metadata {
                title: Some("T".to_string()),
                author: None,
                subject: None,
                creator: None,
                producer: None,
                creation_date: None,
                mod_date: None,
                pdf_version: "2.0".to_string(),
                page_count: 1,
            },
            pages: vec![PageInfo {
                number: 1,
                text: "Hello".to_string(),
                font_names: vec![],
            }],
            statistics: Statistics::default(),
        }
    }

    #[test]
    fn test_json_serialization() {
        let json = JsonFormatter.format(&dummy()).unwrap();
        assert!(json.contains("file_path"));
        let parsed: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["file_path"], "/tmp/test.pdf");
    }
}
