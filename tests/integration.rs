use std::io::Write;

/// Helper: create a minimal valid PDF file for testing
fn create_test_pdf(path: &std::path::Path) {
    // Minimal PDF with metadata
    let pdf = br#"%PDF-1.4
1 0 obj
<< /Type /Catalog /Pages 2 0 R >>
endobj
2 0 obj
<< /Type /Pages /Kids [3 0 R] /Count 1 >>
endobj
3 0 obj
<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>
endobj
4 0 obj
<< /Length 44 >>
stream
BT
/F1 12 Tf
100 700 Td
(Hello World from PDF!) Tj
ET
endstream
endobj
5 0 obj
<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>
endobj
6 0 obj
<< /Title (Test Document) /Author (Test Author) /Subject (Integration Testing) /Creator (pdfana test) /Producer (Rust)
>>
endobj
xref
0 7
0000000000 65535 f 
0000000009 00000 n 
0000000058 00000 n 
0000000115 00000 n 
0000000209 00000 n 
0000000345 00000 n 
0000000438 00000 n 
trailer
<< /Size 7 /Root 1 0 R /Info 6 0 R >>
startxref
556
%%EOF
"#;

    let mut file = std::fs::File::create(path).unwrap();
    file.write_all(pdf).unwrap();
}

#[test]
fn test_pdf_metadata_extraction() {
    let dir = std::env::temp_dir();
    let pdf_path = dir.join("test_pdfana_metadata.pdf");
    create_test_pdf(&pdf_path);

    let doc = pdfana::parser::open_pdf(&pdf_path).unwrap();
    let meta = pdfana::parser::extract_metadata(&doc).unwrap();

    // Verify metadata
    assert_eq!(meta.pdf_version, "1.4");
    assert_eq!(meta.title.as_deref(), Some("Test Document"));
    assert_eq!(meta.author.as_deref(), Some("Test Author"));
    assert_eq!(meta.subject.as_deref(), Some("Integration Testing"));

    // Cleanup
    let _ = std::fs::remove_file(&pdf_path);
}

#[test]
fn test_page_count() {
    let dir = std::env::temp_dir();
    let pdf_path = dir.join("test_pdfana_pagecount.pdf");
    create_test_pdf(&pdf_path);

    let doc = pdfana::parser::open_pdf(&pdf_path).unwrap();
    let pages = doc.count_pages();

    assert_eq!(pages, 1);

    let _ = std::fs::remove_file(&pdf_path);
}

#[test]
fn test_full_analysis_flow() {
    let dir = std::env::temp_dir();
    let pdf_path = dir.join("test_pdfana_analysis.pdf");
    create_test_pdf(&pdf_path);

    // Test the full pipeline
    let doc = pdfana::parser::open_pdf(&pdf_path).unwrap();
    let metadata = pdfana::parser::extract_metadata(&doc).unwrap();
    let pages = pdfana::parser::extract_content(&doc, &pdf_path).unwrap();
    let statistics = pdfana::analysis::compute_statistics(&pages).unwrap();

    assert_eq!(metadata.page_count, 1);
    assert!(statistics.total_chars > 0);

    let _ = std::fs::remove_file(&pdf_path);
}

#[test]
fn test_output_formatting() {
    use pdfana::analysis::{AnalysisResult, Statistics};
    use pdfana::output::{JsonFormatter, MarkdownFormatter, OutputFormatter, TerminalFormatter};
    use pdfana::parser::Metadata;
    use pdfana::parser::PageInfo;

    let result = AnalysisResult {
        file_path: "/tmp/test.pdf".to_string(),
        file_size: 12345,
        metadata: Metadata {
            title: Some("Test".to_string()),
            author: Some("Author".to_string()),
            subject: None,
            creator: None,
            producer: None,
            creation_date: None,
            mod_date: None,
            pdf_version: "1.7".to_string(),
            page_count: 1,
        },
        pages: vec![PageInfo {
            number: 1,
            text: "Hello World".to_string(),
            font_names: vec!["Helvetica".to_string()],
        }],
        statistics: Statistics::default(),
    };

    // Test terminal output
    let terminal = TerminalFormatter { quiet: false };
    let out = terminal.format(&result).unwrap();
    assert!(out.contains("PDF 分析报告"));

    // Test markdown output
    let md = MarkdownFormatter.format(&result).unwrap();
    assert!(md.contains("# PDF 分析报告"));
    assert!(md.contains("## 文件信息"));

    // Test json output
    let json = JsonFormatter.format(&result).unwrap();
    assert!(json.contains("file_path"));
    assert!(json.contains("metadata"));
}
