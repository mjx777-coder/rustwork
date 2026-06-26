mod json;
mod markdown;
mod terminal;

pub use json::JsonFormatter;
pub use markdown::MarkdownFormatter;
pub use terminal::TerminalFormatter;

use crate::analysis::AnalysisResult;
use crate::cli::AppError;

#[derive(Debug, Clone, clap::ValueEnum)]
pub enum OutputFormat {
    Terminal,
    Markdown,
    Json,
}

pub trait OutputFormatter {
    fn format(&self, result: &AnalysisResult) -> Result<String, AppError>;
}
