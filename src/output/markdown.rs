use super::OutputFormatter;
use crate::analysis::AnalysisResult;
use crate::cli::AppError;
use std::fmt::Write;

pub struct MarkdownFormatter;

impl OutputFormatter for MarkdownFormatter {
    fn format(&self, result: &AnalysisResult) -> Result<String, AppError> {
        let mut md = String::new();
        writeln!(md, "# PDF 分析报告").ok();
        writeln!(md).ok();
        writeln!(md, "## 文件信息").ok();
        writeln!(md, "| 属性 | 值 |").ok();
        writeln!(md, "|------|-----|").ok();
        writeln!(md, "| 文件路径 | `{}` |", result.file_path).ok();
        writeln!(md, "| 文件大小 | {} |", format_size(result.file_size)).ok();
        writeln!(md).ok();
        writeln!(md, "## 元数据").ok();
        writeln!(md, "| 属性 | 值 |").ok();
        writeln!(md, "|------|-----|").ok();
        writeln!(md, "| PDF 版本 | {} |", result.metadata.pdf_version).ok();
        writeln!(md, "| 页数 | {} |", result.metadata.page_count).ok();
        if let Some(ref v) = result.metadata.title {
            writeln!(md, "| 标题 | {} |", escape_md(v)).ok();
        }
        if let Some(ref v) = result.metadata.author {
            writeln!(md, "| 作者 | {} |", escape_md(v)).ok();
        }
        if let Some(ref v) = result.metadata.subject {
            writeln!(md, "| 主题 | {} |", escape_md(v)).ok();
        }
        if let Some(ref v) = result.metadata.creator {
            writeln!(md, "| 创建程序 | {} |", escape_md(v)).ok();
        }
        if let Some(ref v) = result.metadata.producer {
            writeln!(md, "| 生产者 | {} |", escape_md(v)).ok();
        }
        if let Some(ref v) = result.metadata.creation_date {
            writeln!(md, "| 创建日期 | {} |", v).ok();
        }
        if let Some(ref v) = result.metadata.mod_date {
            writeln!(md, "| 修改日期 | {} |", v).ok();
        }
        writeln!(md).ok();
        writeln!(md, "## 文本统计").ok();
        writeln!(md, "| 指标 | 数值 |").ok();
        writeln!(md, "|------|------|").ok();
        writeln!(md, "| 总字符数 | {} |", result.statistics.total_chars).ok();
        writeln!(md, "| 总词数 | {} |", result.statistics.total_words).ok();
        writeln!(md, "| 总行数 | {} |", result.statistics.total_lines).ok();
        let lang = {
            let mut v = Vec::new();
            if result.statistics.has_chinese {
                v.push("中文");
            }
            if result.statistics.has_english {
                v.push("英文");
            }
            if v.is_empty() {
                v.push("未知");
            }
            v.join(" + ")
        };
        writeln!(md, "| 语言 | {} |", lang).ok();
        writeln!(
            md,
            "| 平均词长 | {:.2} |",
            result.statistics.avg_word_length
        )
        .ok();
        writeln!(md, "| 唯一词数 | {} |", result.statistics.unique_words).ok();
        writeln!(md).ok();
        writeln!(md, "## 分页详情").ok();
        writeln!(md, "| 页码 | 字符数 | 词数 | 文本预览 |").ok();
        writeln!(md, "|:---:|:-----:|:----:|----------|").ok();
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
                md,
                "| {} | {} | {} | {} |",
                page.number,
                chars,
                words,
                escape_md(&preview)
            )
            .ok();
        }
        writeln!(md).ok();
        if !result.statistics.font_info.is_empty() {
            writeln!(md, "## 字体使用").ok();
            writeln!(md, "| 字体名 | 使用次数 |").ok();
            writeln!(md, "|:------|:-------:|").ok();
            for font in &result.statistics.font_info {
                writeln!(md, "| {} | {} |", escape_md(&font.name), font.count).ok();
            }
            writeln!(md).ok();
        }
        if !result.statistics.word_frequency.is_empty() {
            writeln!(md, "## 高频词汇").ok();
            writeln!(md, "| 排名 | 词汇 | 出现次数 |").ok();
            writeln!(md, "|:---:|:----|:-------:|").ok();
            for (i, (word, count)) in result.statistics.word_frequency.iter().enumerate() {
                writeln!(md, "| {} | {} | {} |", i + 1, escape_md(word), count).ok();
            }
            writeln!(md).ok();
        }
        Ok(md)
    }
}

fn escape_md(s: &str) -> String {
    s.replace('|', r"\|")
        .replace('*', r"\*")
        .replace('`', r"\`")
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
    fn test_markdown_sections() {
        let md = MarkdownFormatter.format(&dummy()).unwrap();
        assert!(md.contains("# PDF 分析报告"));
        assert!(md.contains("## 文件信息"));
        assert!(md.contains("## 元数据"));
    }

    #[test]
    fn test_escape_md() {
        let e = escape_md("a | b");
        assert_eq!(e, "a \\| b");
    }
}
