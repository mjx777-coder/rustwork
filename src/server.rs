use std::path::Path;
use std::sync::Arc;

use axum::extract::State;
use axum::response::{Html, Json};
use axum::routing::{get, post};
use axum::Router;
use serde::{Deserialize, Serialize};

use crate::analysis::{self, AnalysisResult};
use crate::cli::AppError;
use crate::parser;

struct AppState {}

#[derive(Deserialize)]
struct AnalyzeRequest {
    filename: String,
    data: String,
}

#[derive(Serialize)]
struct AnalyzeResponse {
    success: bool,
    file_name: String,
    file_size: u64,
    file_size_formatted: String,
    metadata: MetadataResp,
    statistics: StatisticsResp,
    pages: Vec<PageResp>,
}

#[derive(Serialize)]
struct MetadataResp {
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
struct StatisticsResp {
    total_chars: usize,
    total_words: usize,
    total_lines: usize,
    has_chinese: bool,
    has_english: bool,
    avg_word_length: f64,
    unique_words: usize,
    chars_per_page: Vec<usize>,
    words_per_page: Vec<usize>,
    word_frequency: Vec<FreqItem>,
    font_info: Vec<FontItem>,
}

#[derive(Serialize)]
struct FreqItem {
    word: String,
    count: usize,
}

#[derive(Serialize)]
struct FontItem {
    name: String,
    count: usize,
}

#[derive(Serialize)]
struct PageResp {
    number: usize,
    text_preview: String,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

pub async fn start_server(port: u16) {
    let state = Arc::new(AppState {});

    let app = Router::new()
        .route("/", get(handle_index))
        .route("/api/analyze", post(handle_analyze))
        .with_state(state);

    let addr = format!("0.0.0.0:{}", port);
    println!("PDFana 服务已启动: http://localhost:{}", port);
    println!("按 Ctrl+C 停止服务");

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn handle_index() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

async fn handle_analyze(
    State(_state): State<Arc<AppState>>,
    Json(req): Json<AnalyzeRequest>,
) -> Result<Json<AnalyzeResponse>, (axum::http::StatusCode, Json<ErrorResponse>)> {
    use base64::Engine;

    let pdf_bytes = match base64::engine::general_purpose::STANDARD.decode(&req.data) {
        Ok(bytes) => bytes,
        Err(e) => {
            return Err((
                axum::http::StatusCode::BAD_REQUEST,
                Json(ErrorResponse {
                    error: format!("Base64 解码失败: {e}"),
                }),
            ));
        }
    };

    let temp_dir = std::env::temp_dir();
    let temp_path = temp_dir.join(format!("pdfana_{}.pdf", uuid_temp()));
    if let Err(e) = std::fs::write(&temp_path, &pdf_bytes) {
        return Err((
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: format!("临时文件写入失败: {e}"),
            }),
        ));
    }

    let result = match analyze_pdf(&temp_path) {
        Ok(r) => r,
        Err(e) => {
            let _ = std::fs::remove_file(&temp_path);
            return Err((
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: format!("分析失败: {e}"),
                }),
            ));
        }
    };

    let _ = std::fs::remove_file(&temp_path);
    Ok(Json(build_response(
        &req.filename,
        pdf_bytes.len() as u64,
        &result,
    )))
}

fn uuid_temp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("{:x}", nanos)
}

fn analyze_pdf(path: &Path) -> Result<AnalysisResult, AppError> {
    let doc = parser::open_pdf(path)?;
    let metadata = parser::extract_metadata(&doc)?;
    let pages = parser::extract_content(&doc, path)?;
    let statistics = analysis::compute_statistics(&pages)?;
    Ok(AnalysisResult {
        file_path: path.to_string_lossy().to_string(),
        file_size: std::fs::metadata(path).map(|m| m.len()).unwrap_or(0),
        metadata,
        pages,
        statistics,
    })
}

fn build_response(filename: &str, file_size: u64, result: &AnalysisResult) -> AnalyzeResponse {
    let file_size_formatted = if file_size >= 1024 * 1024 {
        format!("{:.2} MB", file_size as f64 / (1024.0 * 1024.0))
    } else if file_size >= 1024 {
        format!("{:.2} KB", file_size as f64 / 1024.0)
    } else {
        format!("{file_size} B")
    };

    let pages: Vec<PageResp> = result
        .pages
        .iter()
        .map(|p| {
            let preview: String = p.text.chars().take(100).collect();
            let preview = if p.text.chars().count() > 100 {
                format!("{preview}...")
            } else {
                preview
            };
            PageResp {
                number: p.number,
                text_preview: preview,
            }
        })
        .collect();

    let word_frequency: Vec<FreqItem> = result
        .statistics
        .word_frequency
        .iter()
        .map(|(w, c)| FreqItem {
            word: w.clone(),
            count: *c,
        })
        .collect();

    let font_info: Vec<FontItem> = result
        .statistics
        .font_info
        .iter()
        .map(|f| FontItem {
            name: f.name.clone(),
            count: f.count,
        })
        .collect();

    AnalyzeResponse {
        success: true,
        file_name: filename.to_string(),
        file_size,
        file_size_formatted,
        metadata: MetadataResp {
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
        statistics: StatisticsResp {
            total_chars: result.statistics.total_chars,
            total_words: result.statistics.total_words,
            total_lines: result.statistics.total_lines,
            has_chinese: result.statistics.has_chinese,
            has_english: result.statistics.has_english,
            avg_word_length: result.statistics.avg_word_length,
            unique_words: result.statistics.unique_words,
            chars_per_page: result.statistics.chars_per_page.clone(),
            words_per_page: result.statistics.words_per_page.clone(),
            word_frequency,
            font_info,
        },
        pages,
    }
}
