mod content;
mod metadata;

pub use content::extract_content;
pub use content::PageInfo;
pub use metadata::extract_metadata;
pub use metadata::Metadata;

use crate::cli::AppError;
use std::path::Path;

pub fn open_pdf(path: &Path) -> Result<PdfDoc, AppError> {
    let bytes = std::fs::read(path).map_err(AppError::Io)?;
    PdfDoc::parse(&bytes)
}

#[derive(Debug)]
pub struct PdfDoc {
    pub bytes: Vec<u8>,
    pub version: String,
    pub trailer: PdfTrailer,
}

#[derive(Debug, Default)]
pub struct PdfTrailer {
    pub info_ref: Option<(u32, u16)>,
    pub root_ref: Option<(u32, u16)>,
    pub xref_offset: u64,
}

impl PdfDoc {
    pub fn parse(bytes: &[u8]) -> Result<Self, AppError> {
        let version = if bytes.len() > 8 && bytes.starts_with(b"%PDF-") {
            let ver = &bytes[5..8];
            format!("{}.{}", ver[0] as char, ver[2] as char)
        } else {
            "unknown".to_string()
        };
        let mut trailer = PdfTrailer::default();
        if let Some(pos) = Self::rfind_bytes(bytes, b"startxref") {
            let after = &bytes[pos + 9..];
            let s = String::from_utf8_lossy(after);
            let n = s
                .trim()
                .split(|c: char| !c.is_ascii_digit())
                .next()
                .unwrap_or("")
                .to_string();
            if let Ok(offset) = n.parse::<u64>() {
                trailer.xref_offset = offset;
                Self::parse_trailer(bytes, &mut trailer);
            }
        }
        Ok(PdfDoc {
            bytes: bytes.to_vec(),
            version,
            trailer,
        })
    }

    fn rfind_bytes(data: &[u8], needle: &[u8]) -> Option<usize> {
        data.windows(needle.len())
            .enumerate()
            .rfind(|(_, w)| *w == needle)
            .map(|(i, _)| i)
    }

    fn parse_trailer(raw: &[u8], trailer: &mut PdfTrailer) {
        if let Some(pos) = Self::rfind_bytes(raw, b"trailer") {
            let start = pos + 7;
            if start < raw.len() {
                let s = String::from_utf8_lossy(&raw[start..raw.len().min(start + 2000)]);
                if let Some(ip) = s.find("/Info") {
                    let after = &s[ip + 5..];
                    for w in after.split_whitespace().collect::<Vec<_>>().windows(3) {
                        if w.len() >= 3 && w[2] == "R" {
                            if let (Ok(o), Ok(g)) = (w[0].parse::<u32>(), w[1].parse::<u16>()) {
                                trailer.info_ref = Some((o, g));
                                break;
                            }
                        }
                    }
                }
                if let Some(rp) = s.find("/Root") {
                    let after = &s[rp + 5..];
                    for w in after.split_whitespace().collect::<Vec<_>>().windows(3) {
                        if w.len() >= 3 && w[2] == "R" {
                            if let (Ok(o), Ok(g)) = (w[0].parse::<u32>(), w[1].parse::<u16>()) {
                                trailer.root_ref = Some((o, g));
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn find_object(&self, obj_num: u32) -> Option<Vec<u8>> {
        let pattern = format!("{} 0 obj", obj_num);
        if let Some(pos) = self
            .bytes
            .windows(pattern.len())
            .position(|w| w == pattern.as_bytes())
        {
            let chunk = &self.bytes[pos..self.bytes.len().min(pos + 8000)];
            if let Some(end) = chunk.windows(b"endobj".len()).position(|w| w == b"endobj") {
                return Some(chunk[..end].to_vec());
            }
            return Some(chunk.to_vec());
        }
        None
    }

    pub fn count_pages(&self) -> usize {
        if let Some((root_obj, _)) = self.trailer.root_ref {
            if let Some(data) = self.find_object(root_obj) {
                let s = String::from_utf8_lossy(&data);
                if let Some(pp) = s.find("/Pages") {
                    let after = &s[pp + 6..];
                    for w in after.split_whitespace().collect::<Vec<_>>().windows(3) {
                        if w.len() >= 3 && w[2] == "R" {
                            if let Ok(p) = w[0].parse::<u32>() {
                                return self.count_pages_in_node(p);
                            }
                        }
                    }
                }
            }
        }
        0
    }

    fn count_pages_in_node(&self, node: u32) -> usize {
        if let Some(data) = self.find_object(node) {
            let s = String::from_utf8_lossy(&data);
            if s.contains("/Kids") {
                let mut count = 0;
                if let Some(kp) = s.find("/Kids") {
                    let after = &s[kp + 5..];
                    if let Some(ob) = after.find('[') {
                        let inner = &after[ob + 1..];
                        if let Some(cb) = inner.find(']') {
                            for w in inner[..cb]
                                .split_whitespace()
                                .collect::<Vec<_>>()
                                .windows(3)
                            {
                                if w.len() >= 3 && w[2] == "R" {
                                    if let Ok(k) = w[0].parse::<u32>() {
                                        count += self.count_pages_in_node(k);
                                    }
                                }
                            }
                        }
                    }
                }
                if let Some(cp) = s.find("/Count") {
                    let after = &s[cp + 6..];
                    let n = after
                        .trim()
                        .split(|c: char| !c.is_ascii_digit())
                        .next()
                        .unwrap_or("")
                        .to_string();
                    if let Ok(c) = n.parse::<usize>() {
                        if c > count {
                            return c;
                        }
                    }
                }
                return count;
            }
            if s.contains("/Type") && s.contains("/Page") {
                return 1;
            }
        }
        0
    }
}
