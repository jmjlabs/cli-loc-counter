use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

#[cfg(feature = "wasm")]
pub mod wasm;

#[derive(Debug, Clone, Copy)]
pub struct LangSpec {
    pub name: &'static str,
    pub line_comment: Option<&'static str>,
    pub block_start: Option<&'static str>,
    pub block_end: Option<&'static str>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct FileStats {
    pub files: u64,
    pub blank: u64,
    pub comment: u64,
    pub code: u64,
}

impl FileStats {
    pub fn add_assign(&mut self, other: FileStats) {
        self.files += other.files;
        self.blank += other.blank;
        self.comment += other.comment;
        self.code += other.code;
    }
}

pub fn detect_language(path: &Path) -> Option<LangSpec> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "rs" => Some(LangSpec {
            name: "Rust",
            line_comment: Some("//"),
            block_start: Some("/*"),
            block_end: Some("*/"),
        }),
        "java" => Some(LangSpec {
            name: "Java",
            line_comment: Some("//"),
            block_start: Some("/*"),
            block_end: Some("*/"),
        }),
        "go" => Some(LangSpec {
            name: "Go",
            line_comment: Some("//"),
            block_start: Some("/*"),
            block_end: Some("*/"),
        }),
        "ts" | "tsx" => Some(LangSpec {
            name: "TypeScript",
            line_comment: Some("//"),
            block_start: Some("/*"),
            block_end: Some("*/"),
        }),
        "js" | "jsx" => Some(LangSpec {
            name: "JavaScript",
            line_comment: Some("//"),
            block_start: Some("/*"),
            block_end: Some("*/"),
        }),
        "c" | "h" => Some(LangSpec {
            name: "C",
            line_comment: Some("//"),
            block_start: Some("/*"),
            block_end: Some("*/"),
        }),
        "cpp" | "cc" | "hpp" => Some(LangSpec {
            name: "C++",
            line_comment: Some("//"),
            block_start: Some("/*"),
            block_end: Some("*/"),
        }),
        "py" => Some(LangSpec {
            name: "Python",
            line_comment: Some("#"),
            block_start: None,
            block_end: None,
        }),
        "sh" | "bash" => Some(LangSpec {
            name: "Shell",
            line_comment: Some("#"),
            block_start: None,
            block_end: None,
        }),
        "toml" => Some(LangSpec {
            name: "TOML",
            line_comment: Some("#"),
            block_start: None,
            block_end: None,
        }),
        "yml" | "yaml" => Some(LangSpec {
            name: "YAML",
            line_comment: Some("#"),
            block_start: None,
            block_end: None,
        }),
        "md" => Some(LangSpec {
            name: "Markdown",
            line_comment: None,
            block_start: None,
            block_end: None,
        }),
        "html" | "xml" => Some(LangSpec {
            name: "HTML/XML",
            line_comment: None,
            block_start: Some("<!--"),
            block_end: Some("-->"),
        }),
        _ => None,
    }
}

/// Counts blank, comment, and code lines for a single source text.
pub fn analyze_source(text: &str, spec: LangSpec) -> FileStats {
    let mut stats = FileStats {
        files: 1,
        ..Default::default()
    };
    let mut in_block = false;

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() {
            stats.blank += 1;
            continue;
        }

        if in_block {
            stats.comment += 1;
            if let Some(end) = spec.block_end
                && line.contains(end)
            {
                in_block = false;
            }
            continue;
        }

        if let Some(lc) = spec.line_comment
            && line.starts_with(lc)
        {
            stats.comment += 1;
            continue;
        }

        if let Some(start) = spec.block_start
            && line.starts_with(start)
        {
            stats.comment += 1;
            if let Some(end) = spec.block_end {
                let after = &line[start.len()..];
                if !after.contains(end) {
                    in_block = true;
                }
            }
            continue;
        }

        stats.code += 1;
    }

    stats
}

const IGNORED_DIRS: &[&str] = &[".git", "target", "node_modules", "dist", "build", ".venv"];

pub fn scan_path(root: &Path, report: &mut BTreeMap<String, FileStats>) -> io::Result<()> {
    if root.is_file() {
        if let Some(spec) = detect_language(root)
            && let Ok(text) = fs::read_to_string(root)
        {
            let stats = analyze_source(&text, spec);
            report
                .entry(spec.name.to_string())
                .or_default()
                .add_assign(stats);
        }
        return Ok(());
    }

    if root.is_dir() {
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if IGNORED_DIRS.contains(&name) {
                    continue;
                }
            }
            scan_path(&path, report)?;
        }
    }
    Ok(())
}

pub fn format_report(report: &BTreeMap<String, FileStats>) -> String {
    let mut rows: Vec<(&String, &FileStats)> = report.iter().collect();
    rows.sort_by(|a, b| b.1.code.cmp(&a.1.code).then_with(|| a.0.cmp(b.0)));

    let mut total = FileStats::default();
    let mut out = String::new();
    out.push_str(&format!(
        "{:<14} {:>8} {:>10} {:>10} {:>10}\n",
        "Language", "Files", "Blank", "Comment", "Code"
    ));
    out.push_str(&"-".repeat(56));
    out.push('\n');

    for (lang, s) in rows {
        total.add_assign(*s);
        out.push_str(&format!(
            "{:<14} {:>8} {:>10} {:>10} {:>10}\n",
            lang, s.files, s.blank, s.comment, s.code
        ));
    }
    out.push_str(&"-".repeat(56));
    out.push('\n');
    out.push_str(&format!(
        "{:<14} {:>8} {:>10} {:>10} {:>10}\n",
        "Total", total.files, total.blank, total.comment, total.code
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_blank_comment_and_code_lines() {
        let src = "// header\n\n/* multi\n   line */\nfn main() {}\n";
        let spec = detect_language(Path::new("main.rs")).unwrap();
        let stats = analyze_source(src, spec);
        assert_eq!(
            stats,
            FileStats {
                files: 1,
                blank: 1,
                comment: 3,
                code: 1
            }
        );
    }
}
