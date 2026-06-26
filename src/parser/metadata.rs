use super::PdfDoc;
use crate::cli::AppError;

#[derive(Debug, Clone)]
pub struct Metadata {
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub creator: Option<String>,
    pub producer: Option<String>,
    pub creation_date: Option<String>,
    pub mod_date: Option<String>,
    pub pdf_version: String,
    pub page_count: usize,
}

pub fn extract_metadata(doc: &PdfDoc) -> Result<Metadata, AppError> {
    let mut meta = Metadata {
        title: None,
        author: None,
        subject: None,
        creator: None,
        producer: None,
        creation_date: None,
        mod_date: None,
        pdf_version: doc.version.clone(),
        page_count: doc.count_pages(),
    };
    if let Some((info_obj, _)) = doc.trailer.info_ref {
        if let Some(data) = doc.find_object(info_obj) {
            let s = String::from_utf8_lossy(&data);
            meta.title = extract_pdf_string(&s, "/Title");
            meta.author = extract_pdf_string(&s, "/Author");
            meta.subject = extract_pdf_string(&s, "/Subject");
            meta.creator = extract_pdf_string(&s, "/Creator");
            meta.producer = extract_pdf_string(&s, "/Producer");
            meta.creation_date = extract_pdf_string(&s, "/CreationDate");
            meta.mod_date = extract_pdf_string(&s, "/ModDate");
        }
    }
    Ok(meta)
}

fn extract_pdf_string(dict: &str, key: &str) -> Option<String> {
    if let Some(pos) = dict.find(key) {
        let trimmed = dict[pos + key.len()..].trim();
        if trimmed.starts_with('(') {
            let mut depth = 0i32;
            for (i, c) in trimmed.char_indices().skip(1) {
                if c == '(' {
                    depth += 1;
                } else if c == ')' {
                    if depth == 0 {
                        return Some(trimmed[1..i].to_string());
                    }
                    depth -= 1;
                }
            }
        }
        if trimmed.starts_with('<') {
            if let Some(end) = trimmed.find('>') {
                let hex = &trimmed[1..end];
                let bytes: Vec<u8> = hex
                    .as_bytes()
                    .chunks(2)
                    .filter_map(|c| {
                        let s = std::str::from_utf8(c).ok()?;
                        u8::from_str_radix(s, 16).ok()
                    })
                    .collect();
                if !bytes.is_empty() {
                    return Some(String::from_utf8_lossy(&bytes).to_string());
                }
            }
        }
        if let Some(stripped) = trimmed.strip_prefix('/') {
            let name = stripped.split_whitespace().next().unwrap_or("");
            if !name.is_empty() {
                return Some(name.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_extract_pdf_string_paren() {
        assert_eq!(
            extract_pdf_string("/Title(Hello)", "/Title"),
            Some("Hello".to_string())
        );
    }
    #[test]
    fn test_extract_pdf_string_hex() {
        assert_eq!(
            extract_pdf_string("/Title<48656c6c6f>", "/Title"),
            Some("Hello".to_string())
        );
    }
}
