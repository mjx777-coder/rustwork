use colored::Colorize;
use std::fmt::Write;

use super::OutputFormatter;
use crate::analysis::AnalysisResult;
use crate::cli::AppError;

pub struct TerminalFormatter {
    pub quiet: bool,
}

impl OutputFormatter for TerminalFormatter {
    fn format(&self, result: &AnalysisResult) -> Result<String, AppError> {
        if self.quiet {
            Ok(format_quiet(result))
        } else {
            Ok(format_full(result))
        }
    }
}

fn format_full(result: &AnalysisResult) -> String {
    let mut s = String::new();
    let sep = "=".repeat(58).cyan();

    writeln!(s, "{}", sep).ok();
    writeln!(s, "  {}", "PDF 分析报告".bold().cyan()).ok();
    writeln!(s, "{}", sep).ok();
    writeln!(s).ok();

    writeln!(s, "{}", "-- 文件信息 --".bold()).ok();
    writeln!(s, "  文件路径: {}", result.file_path).ok();
    writeln!(s, "  文件大小: {}", format_size(result.file_size).green()).ok();
    writeln!(s).ok();

    writeln!(s, "{}", "-- 元数据 --".bold()).ok();
    writeln!(s, "  PDF 版本:  {}", result.metadata.pdf_version).ok();
    writeln!(
        s,
        "  页数:      {}",
        result.metadata.page_count.to_string().yellow()
    )
    .ok();
    if let Some(ref v) = result.metadata.title {
        writeln!(s, "  标题:      {}", v).ok();
    }
    if let Some(ref v) = result.metadata.author {
        writeln!(s, "  作者:      {}", v).ok();
    }
    if let Some(ref v) = result.metadata.subject {
        writeln!(s, "  主题:      {}", v).ok();
    }
    if let Some(ref v) = result.metadata.creator {
        writeln!(s, "  创建程序:  {}", v).ok();
    }
    if let Some(ref v) = result.metadata.producer {
        writeln!(s, "  生产者:    {}", v).ok();
    }
    if let Some(ref v) = result.metadata.creation_date {
        writeln!(s, "  创建日期:  {}", v).ok();
    }
    if let Some(ref v) = result.metadata.mod_date {
        writeln!(s, "  修改日期:  {}", v).ok();
    }
    writeln!(s).ok();

    writeln!(s, "{}", "-- 文本统计 --".bold()).ok();
    writeln!(s, "  总字符数: {}", result.statistics.total_chars).ok();
    writeln!(s, "  总词数:   {}", result.statistics.total_words).ok();
    writeln!(s, "  总行数:   {}", result.statistics.total_lines).ok();
    let lang = {
        let mut v = Vec::new();
        if result.statistics.has_chinese {
            v.push("中文".to_string());
        }
        if result.statistics.has_english {
            v.push("英文".to_string());
        }
        if v.is_empty() {
            v.push("未知".to_string());
        }
        v.join(" + ")
    };
    writeln!(s, "  语言:     {}", lang.cyan()).ok();
    writeln!(s).ok();

    writeln!(s, "{}", "-- 分页详情 --".bold()).ok();
    writeln!(
        s,
        "  {:<6} {:<8} {:<8} {}",
        "页码".bold(),
        "字符数".bold(),
        "词数".bold(),
        "文本预览".bold()
    )
    .ok();
    writeln!(s, "  {}", "-".repeat(60).dimmed()).ok();
    for (i, page) in result.pages.iter().enumerate() {
        let chars = result
            .statistics
            .chars_per_page
            .get(i)
            .copied()
            .unwrap_or(0);
        let words = result
            .statistics
            .words_per_page
            .get(i)
            .copied()
            .unwrap_or(0);
        let preview: String = page.text.chars().take(40).collect();
        let preview = if page.text.chars().count() > 40 {
            format!("{}...", preview)
        } else {
            preview
        };
        writeln!(
            s,
            "  {:<6} {:<8} {:<8} {}",
            page.number,
            chars,
            words,
            preview.dimmed()
        )
        .ok();
    }
    writeln!(s).ok();

    writeln!(s, "  平均词长: {:.2}", result.statistics.avg_word_length).ok();
    writeln!(s, "  唯一词数: {}", result.statistics.unique_words).ok();
    writeln!(s).ok();

    if !result.statistics.font_info.is_empty() {
        writeln!(s, "{}", "-- 字体使用 --".bold()).ok();
        for font in &result.statistics.font_info {
            writeln!(
                s,
                "  {}  ({} 次使用)",
                font.name,
                font.count.to_string().yellow()
            )
            .ok();
        }
        writeln!(s).ok();
    }

    if !result.statistics.word_frequency.is_empty() {
        writeln!(s, "{}", "-- 高频词汇 --".bold()).ok();
        for (i, (word, count)) in result.statistics.word_frequency.iter().enumerate() {
            writeln!(s, "  {}. {} ({})", i + 1, word.cyan(), count).ok();
        }
        writeln!(s).ok();
    }

    writeln!(s, "{}", sep).ok();
    s
}

fn format_quiet(result: &AnalysisResult) -> String {
    let mut s = String::new();
    writeln!(s, "{}", result.file_path.bold()).ok();
    writeln!(
        s,
        "  页数: {} | 字符: {} | 词数: {} | 行数: {}",
        result.metadata.page_count,
        result.statistics.total_chars,
        result.statistics.total_words,
        result.statistics.total_lines,
    )
    .ok();
    if let Some(ref v) = result.metadata.title {
        writeln!(s, "  标题: {}", v).ok();
    }
    if let Some(ref v) = result.metadata.author {
        writeln!(s, "  作者: {}", v).ok();
    }
    s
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
                author: Some("A".to_string()),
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
    fn test_format_size() {
        assert_eq!(format_size(500), "500 B");
        assert_eq!(format_size(2048), "2.00 KB");
        assert_eq!(format_size(1048576), "1.00 MB");
    }

    #[test]
    fn test_terminal_format() {
        let out = TerminalFormatter { quiet: false }.format(&dummy()).unwrap();
        assert!(out.contains("PDF 分析报告"));
        assert!(out.contains("Hello"));
    }

    #[test]
    fn test_quiet_format() {
        let out = TerminalFormatter { quiet: true }.format(&dummy()).unwrap();
        assert!(out.contains("页数"));
    }
}
