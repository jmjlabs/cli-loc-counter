use std::collections::BTreeMap;
use std::path::Path;

use wasm_bindgen::prelude::*;

use crate::{FileStats, analyze_source, detect_language, format_report};

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

/// Analyzes source code for a virtual filename and returns blank/comment/code metrics.
#[wasm_bindgen]
pub fn analyze_snippet(filename: &str, source: &str) -> String {
    let Some(spec) = detect_language(Path::new(filename)) else {
        return format!(
            "{{\"ok\":false,\"error\":\"unsupported extension for {}\"}}",
            escape_json(filename)
        );
    };
    let stats = analyze_source(source, spec);
    let mut report: BTreeMap<String, FileStats> = BTreeMap::new();
    report.insert(spec.name.to_string(), stats);
    let table = format_report(&report);
    format!(
        "{{\"ok\":true,\"lang\":\"{}\",\"blank\":{},\"comment\":{},\"code\":{},\"table\":\"{}\"}}",
        escape_json(spec.name),
        stats.blank,
        stats.comment,
        stats.code,
        escape_json(&table)
    )
}
