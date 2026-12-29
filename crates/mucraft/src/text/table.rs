//! The text of spreadsheets: their cells as tables, rows and columns as they
//! are in the sheet and not as pages cut them.

use super::page::escaped;
use crate::formats::{Table, TableCell};
use std::fmt::Write;

/// Rows as lines, cells with tabs between them. The text of a merged cell is
/// in the first of its rows and columns.
pub fn plain(tables: &[Table]) -> String {
    let mut out = String::new();
    for t in tables {
        if tables.len() > 1 && !(t.rows.is_empty() && t.more.is_empty()) {
            let _ = writeln!(out, "{}{}", if out.is_empty() { "" } else { "\n" }, t.name);
        }
        for r in &t.rows {
            let line = r.iter().map(|c| c.text.as_str()).collect::<Vec<_>>().join("\t");
            out.push_str(line.trim_end_matches('\t'));
            out.push('\n');
        }
        out.push_str(&t.more);
    }
    out
}

/// Tables of Markdown; the first row is the heading, as it has to have one.
pub fn markdown(tables: &[Table]) -> String {
    let mut out = String::new();
    for t in tables.iter().filter(|t| !(t.rows.is_empty() && t.more.is_empty())) {
        if tables.len() > 1 {
            let _ = writeln!(out, "## {}\n", inline(&t.name));
        }
        for (i, r) in t.rows.iter().enumerate() {
            for c in r {
                let _ = write!(out, "| {} ", inline(&c.text));
            }
            out.push_str("|\n");
            if i == 0 {
                out.push_str(&"| --- ".repeat(r.len()));
                out.push_str("|\n");
            }
        }
        if !t.rows.is_empty() {
            out.push('\n');
        }
        for l in t.more.lines().filter(|l| !l.trim().is_empty()) {
            let _ = writeln!(out, "{}\n", inline(l.trim()));
        }
    }
    out.truncate(out.trim_end().len());
    if !out.is_empty() {
        out.push('\n');
    }
    out
}

/// Text with what Markdown would take for marks kept as it is.
fn inline(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if matches!(c, '|' | '*' | '_' | '`' | '\\' | '<' | '[' | ']') {
            out.push('\\');
        }
        out.push(if c == '\t' { ' ' } else { c });
    }
    out
}

/// Tables of HTML, merged cells as such.
pub fn html(tables: &[Table]) -> String {
    let mut out = String::from("<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<style>\nbody{font-family:sans-serif}\ntable{border-collapse:collapse;margin:1em 0}\ntd{border:1px solid #bbb;padding:2px 6px;vertical-align:top}\n</style>\n</head>\n<body>\n");
    for t in tables {
        if tables.len() > 1 && !(t.rows.is_empty() && t.more.is_empty()) {
            let _ = writeln!(out, "<h2>{}</h2>", escaped(&t.name));
        }
        if !t.rows.is_empty() {
            out.push_str("<table>\n");
            for r in &t.rows {
                out.push_str("<tr>");
                r.iter().filter(|c| !c.covered).for_each(|c| cell(&mut out, c));
                out.push_str("</tr>\n");
            }
            out.push_str("</table>\n");
        }
        for l in t.more.lines().filter(|l| !l.trim().is_empty()) {
            let _ = writeln!(out, "<p>{}</p>", escaped(l.trim()));
        }
    }
    out + "</body>\n</html>\n"
}

fn cell(out: &mut String, c: &TableCell) {
    out.push_str("<td");
    for (n, name) in [(c.span.0, "colspan"), (c.span.1, "rowspan")] {
        if n > 1 {
            let _ = write!(out, " {name}=\"{n}\"");
        }
    }
    let _ = write!(out, ">{}</td>", escaped(&c.text));
}
