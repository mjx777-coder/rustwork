use std::fs;
use std::io;
use std::path::PathBuf;

use clap::Parser;
use colored::Colorize;

use crate::analysis;
use crate::output::{self, OutputFormat, OutputFormatter};
use crate::parser;

/// PDF 全文分析工具
#[derive(Parser)]
#[command(name = "pdfana", version, about)]
pub struct Cli {
    /// 要分析的 PDF 文件路径
    pub file: PathBuf,

    /// 输出格式（terminal / markdown / json）
    #[arg(short, long, default_value = "terminal")]
    pub format: OutputFormat,

    /// 输出目录（默认与输入文件同目录）
    #[arg(short, long)]
    pub output_dir: Option<PathBuf>,

    /// 简洁输出（仅终端模式有效）
    #[arg(short, long)]
    pub quiet: bool,
}

impl Cli {
    pub fn parse() -> Self {
        <Cli as Parser>::parse()
    }

    pub fn run(&self) -> Result<analysis::AnalysisResult, AppError> {
        if !self.file.exists() {
            return Err(AppError::FileNotFound(
                self.file.to_string_lossy().to_string(),
            ));
        }

        let file_size = fs::metadata(&self.file).map_err(AppError::Io)?.len();

        let path_str = self.file.to_string_lossy().to_string();

        // Parse PDF using custom parser
        let doc = parser::open_pdf(&self.file)?;
        let metadata = parser::extract_metadata(&doc)?;
        let pages = parser::extract_content(&doc, &self.file)?;

        // Compute statistics
        let statistics = analysis::compute_statistics(&pages)?;

        Ok(analysis::AnalysisResult {
            file_path: path_str,
            file_size,
            metadata,
            pages,
            statistics,
        })
    }

    pub fn write_output(&self, result: &analysis::AnalysisResult) -> Result<(), AppError> {
        let formatter: Box<dyn OutputFormatter> = match self.format {
            OutputFormat::Terminal => Box::new(output::TerminalFormatter { quiet: self.quiet }),
            OutputFormat::Markdown => Box::new(output::MarkdownFormatter),
            OutputFormat::Json => Box::new(output::JsonFormatter),
        };

        let content = formatter.format(result)?;

        // Terminal mode: just print
        if matches!(self.format, OutputFormat::Terminal) {
            println!("{}", content);
            return Ok(());
        }

        // File modes: write to disk
        let out_dir = self.output_dir.clone().unwrap_or_else(|| {
            self.file
                .parent()
                .unwrap_or(&PathBuf::from("."))
                .to_path_buf()
        });
        fs::create_dir_all(&out_dir).map_err(AppError::Io)?;

        let stem = self
            .file
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("output");

        let ext = match self.format {
            OutputFormat::Markdown => "md",
            OutputFormat::Json => "json",
            _ => unreachable!(),
        };

        let out_path = out_dir.join(format!("{}.{}", stem, ext));
        fs::write(&out_path, &content).map_err(AppError::Io)?;

        eprintln!("{} 报告已生成: {}", "ok".green().bold(), out_path.display());
        Ok(())
    }
}

#[derive(Debug)]
pub enum AppError {
    FileNotFound(String),
    #[allow(dead_code)]
    PdfParse(String),
    Io(io::Error),
    #[allow(dead_code)]
    Analysis(String),
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::FileNotFound(p) => write!(f, "文件不存在: {}", p),
            AppError::PdfParse(msg) => write!(f, "PDF 解析失败: {}", msg),
            AppError::Io(e) => write!(f, "IO 错误: {}", e),
            AppError::Analysis(msg) => write!(f, "分析错误: {}", msg),
        }
    }
}

impl std::error::Error for AppError {}
