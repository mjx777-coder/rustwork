use crate::cli::AppError;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct PageInfo {
    pub number: usize,
    pub text: String,
    pub font_names: Vec<String>,
}

pub fn extract_content(doc: &super::PdfDoc, file_path: &Path) -> Result<Vec<PageInfo>, AppError> {
    match extract_with_python(file_path) {
        Ok(pages) if pages.iter().any(|p| !p.text.is_empty()) => Ok(pages),
        _ => extract_from_raw_bytes(doc),
    }
}

fn extract_with_python(path: &Path) -> Result<Vec<PageInfo>, AppError> {
    let script = r#"import sys,json
try:
    import pdfplumber
    with pdfplumber.open(sys.argv[1]) as pdf:
        pages=[]
        for i,page in enumerate(pdf.pages,1):
            t=page.extract_text() or ''
            fonts=[]
            try:
                for c in page.chars:
                    if c.get('fontname') and c['fontname'] not in fonts:
                        fonts.append(c['fontname'])
            except: pass
            pages.append({'number':i,'text':t,'font_names':fonts})
        print(json.dumps(pages))
except: print(json.dumps([]))
"#;
    let pythons = [
        r"C:\Users\18238\.cache\codex-runtimes\codex-primary-runtime\dependencies\python\python.exe",
        "python",
        "python3",
    ];
    for py in &pythons {
        if let Ok(out) = Command::new(py)
            .arg("-c")
            .arg(script)
            .arg(path.as_os_str())
            .output()
        {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() && s != "[]" {
                    if let Ok(raw) = serde_json::from_str::<Vec<PageInfoRaw>>(&s) {
                        return Ok(raw
                            .into_iter()
                            .map(|r| PageInfo {
                                number: r.number,
                                text: r.text,
                                font_names: r.font_names,
                            })
                            .collect());
                    }
                }
            }
        }
    }
    Ok(Vec::new())
}

#[derive(serde::Deserialize)]
struct PageInfoRaw {
    number: usize,
    text: String,
    font_names: Vec<String>,
}

fn extract_from_raw_bytes(doc: &super::PdfDoc) -> Result<Vec<PageInfo>, AppError> {
    let count = doc.count_pages();
    let mut pages = Vec::with_capacity(count);
    let text = String::from_utf8_lossy(&doc.bytes);
    for i in 1..=count {
        let mut result = String::new();
        let mut sp = 0;
        while let Some(bt) = text[sp..].find("BT") {
            let ab = sp + bt;
            if let Some(et) = text[ab..].find("ET") {
                let block = &text[ab + 2..ab + et];
                let mut bp = 0;
                while let Some(po) = block[bp..].find('(') {
                    let ao = bp + po;
                    if let Some(pc) = block[ao + 1..].find(')') {
                        if !result.is_empty() {
                            result.push(' ');
                        }
                        result.push_str(&block[ao + 1..ao + 1 + pc]);
                        bp = ao + 1 + pc + 1;
                    } else {
                        break;
                    }
                }
                sp = ab + et + 2;
            } else {
                break;
            }
        }
        if !result.is_empty() {
            result.push('\n');
        }
        pages.push(PageInfo {
            number: i,
            text: result,
            font_names: vec![],
        });
    }
    Ok(pages)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_page_info() {
        let p = PageInfo {
            number: 1,
            text: "Hi".into(),
            font_names: vec![],
        };
        assert_eq!(p.text, "Hi");
    }
}
