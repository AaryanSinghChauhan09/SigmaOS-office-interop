//! SigmaOS office_interop component — cross-format office document conversion.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fmt;
use thiserror::Error;

/// Supported office and web-suite interchange formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OfficeFormat {
    /// Markdown text (`.md`)
    Markdown,
    /// HTML document (`.html`)
    Html,
    /// Plain text (`.txt`)
    PlainText,
    /// Comma-separated values (`.csv`)
    Csv,
    /// Tab-separated values (`.tsv`)
    Tsv,
}

impl OfficeFormat {
    /// Canonical lowercase file extension without leading dot.
    pub fn extension(self) -> &'static str {
        match self {
            Self::Markdown => "md",
            Self::Html => "html",
            Self::PlainText => "txt",
            Self::Csv => "csv",
            Self::Tsv => "tsv",
        }
    }

    /// MIME type for offline web serving and downloads.
    pub fn mime_type(self) -> &'static str {
        match self {
            Self::Markdown => "text/markdown; charset=utf-8",
            Self::Html => "text/html; charset=utf-8",
            Self::PlainText => "text/plain; charset=utf-8",
            Self::Csv => "text/csv; charset=utf-8",
            Self::Tsv => "text/tab-separated-values; charset=utf-8",
        }
    }
}

impl fmt::Display for OfficeFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.extension())
    }
}

/// Errors returned during format detection or conversion.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum InteropError {
    /// Empty or unrecognized file extension.
    #[error("unknown or unsupported format: {0}")]
    UnsupportedFormat(String),
    /// Conversion between two incompatible format families (e.g., CSV -> Markdown).
    #[error("unsupported conversion from {from} to {to}")]
    IncompatibleConversion {
        /// Source format.
        from: OfficeFormat,
        /// Target format.
        to: OfficeFormat,
    },
}

/// Result alias for office interoperability operations.
pub type InteropResult<T> = Result<T, InteropError>;

/// Detects `OfficeFormat` from a filename or extension (case-insensitive).
pub fn detect_format(filename_or_ext: &str) -> InteropResult<OfficeFormat> {
    let ext = filename_or_ext
        .rsplit('.')
        .next()
        .unwrap_or(filename_or_ext)
        .trim()
        .to_ascii_lowercase();
    match ext.as_str() {
        "md" | "markdown" => Ok(OfficeFormat::Markdown),
        "html" | "htm" => Ok(OfficeFormat::Html),
        "txt" | "text" => Ok(OfficeFormat::PlainText),
        "csv" => Ok(OfficeFormat::Csv),
        "tsv" => Ok(OfficeFormat::Tsv),
        _ => Err(InteropError::UnsupportedFormat(filename_or_ext.to_string())),
    }
}

/// Converts `input` from `from` format to `to` format.
pub fn convert_document(
    input: &str,
    from: OfficeFormat,
    to: OfficeFormat,
) -> InteropResult<String> {
    if from == to {
        return Ok(input.to_string());
    }
    match (from, to) {
        (OfficeFormat::Markdown, OfficeFormat::Html) => Ok(markdown_to_html(input)),
        (OfficeFormat::Markdown, OfficeFormat::PlainText) => Ok(markdown_to_plain(input)),
        (OfficeFormat::PlainText, OfficeFormat::Markdown) => Ok(input.to_string()),
        (OfficeFormat::PlainText, OfficeFormat::Html) => Ok(plain_to_html(input)),
        (OfficeFormat::Html, OfficeFormat::PlainText) => Ok(strip_html_tags(input)),
        (OfficeFormat::Csv, OfficeFormat::Tsv) => Ok(delim_convert(input, ',', '\t')),
        (OfficeFormat::Tsv, OfficeFormat::Csv) => Ok(delim_convert(input, '\t', ',')),
        (OfficeFormat::Csv, OfficeFormat::Html) => Ok(csv_to_html_table(input, ',')),
        (OfficeFormat::Tsv, OfficeFormat::Html) => Ok(csv_to_html_table(input, '\t')),
        _ => Err(InteropError::IncompatibleConversion { from, to }),
    }
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn markdown_to_html(md: &str) -> String {
    let mut out = String::new();
    let mut in_list = false;
    for raw in md.lines() {
        let line = raw.trim();
        if line.is_empty() {
            if in_list {
                out.push_str("</ul>\n");
                in_list = false;
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("### ") {
            if in_list {
                out.push_str("</ul>\n");
                in_list = false;
            }
            out.push_str(&format!("<h3>{}</h3>\n", escape_html(rest)));
        } else if let Some(rest) = line.strip_prefix("## ") {
            if in_list {
                out.push_str("</ul>\n");
                in_list = false;
            }
            out.push_str(&format!("<h2>{}</h2>\n", escape_html(rest)));
        } else if let Some(rest) = line.strip_prefix("# ") {
            if in_list {
                out.push_str("</ul>\n");
                in_list = false;
            }
            out.push_str(&format!("<h1>{}</h1>\n", escape_html(rest)));
        } else if let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            if !in_list {
                out.push_str("<ul>\n");
                in_list = true;
            }
            out.push_str(&format!("<li>{}</li>\n", escape_html(rest)));
        } else {
            if in_list {
                out.push_str("</ul>\n");
                in_list = false;
            }
            out.push_str(&format!("<p>{}</p>\n", escape_html(line)));
        }
    }
    if in_list {
        out.push_str("</ul>\n");
    }
    out
}

fn markdown_to_plain(md: &str) -> String {
    md.lines()
        .map(|l| {
            l.trim()
                .trim_start_matches('#')
                .trim_start_matches("- ")
                .trim_start_matches("* ")
                .trim()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn plain_to_html(text: &str) -> String {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| format!("<p>{}</p>", escape_html(l)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn strip_html_tags(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}

fn delim_convert(input: &str, from_sep: char, to_sep: char) -> String {
    input
        .lines()
        .map(|line| {
            line.split(from_sep)
                .map(|cell| {
                    let trimmed = cell.trim().trim_matches('"');
                    if trimmed.contains(to_sep) {
                        format!("\"{trimmed}\"")
                    } else {
                        trimmed.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join(&to_sep.to_string())
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn csv_to_html_table(input: &str, sep: char) -> String {
    let mut out = String::from("<table>\n");
    for (idx, line) in input.lines().filter(|l| !l.trim().is_empty()).enumerate() {
        let tag = if idx == 0 { "th" } else { "td" };
        out.push_str("<tr>");
        for cell in line.split(sep) {
            let val = escape_html(cell.trim().trim_matches('"'));
            out.push_str(&format!("<{tag}>{val}</{tag}>"));
        }
        out.push_str("</tr>\n");
    }
    out.push_str("</table>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_format_known_and_unknown_aaa() {
        // Arrange & Act
        let md = detect_format("notes.MD");
        let csv = detect_format("budget.csv");
        let bad = detect_format("archive.zip");

        // Assert
        assert_eq!(md, Ok(OfficeFormat::Markdown));
        assert_eq!(csv, Ok(OfficeFormat::Csv));
        assert!(matches!(bad, Err(InteropError::UnsupportedFormat(_))));
    }

    #[test]
    fn test_markdown_to_html_conversion_aaa() {
        // Arrange
        let md = "# Title\n\n- Item A\n- Item B\n\nParagraph";

        // Act
        let html = convert_document(md, OfficeFormat::Markdown, OfficeFormat::Html)
            .expect("md->html should succeed");

        // Assert
        assert!(html.contains("<h1>Title</h1>"));
        assert!(html.contains("<ul>"));
        assert!(html.contains("<li>Item A</li>"));
        assert!(html.contains("<p>Paragraph</p>"));
    }

    #[test]
    fn test_csv_to_tsv_and_html_table_aaa() {
        // Arrange
        let csv = "Name,Score\nAlice,95\nBob,88";

        // Act
        let tsv = convert_document(csv, OfficeFormat::Csv, OfficeFormat::Tsv).unwrap();
        let html = convert_document(csv, OfficeFormat::Csv, OfficeFormat::Html).unwrap();

        // Assert
        assert!(tsv.contains("Name\tScore"));
        assert!(tsv.contains("Alice\t95"));
        assert!(html.contains("<th>Name</th>"));
        assert!(html.contains("<td>95</td>"));
    }

    #[test]
    fn test_incompatible_conversion_fails_fast_aaa() {
        // Arrange & Act
        let res = convert_document("a,b", OfficeFormat::Csv, OfficeFormat::Markdown);

        // Assert
        assert!(matches!(
            res,
            Err(InteropError::IncompatibleConversion { .. })
        ));
    }
}
