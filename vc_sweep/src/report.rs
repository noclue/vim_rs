//! Outcomes, aggregation and printing.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;

use vc_auto::{Error, ErrorDetail, ErrorType};

use crate::scan::{scan, Finding};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outcome {
    Decode,
    ErrorBody,
    Argument,
    Error,
    Transport,
    TooLarge,
    Missing,
    Variant,
    Extra,
    Ok,
    Skipped,
}

impl Outcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Outcome::Decode => "decode",
            Outcome::ErrorBody => "error-body",
            Outcome::Argument => "argument",
            Outcome::Error => "error",
            Outcome::Transport => "transport",
            Outcome::TooLarge => "too-large",
            Outcome::Missing => "missing",
            Outcome::Variant => "variant",
            Outcome::Extra => "extra",
            Outcome::Ok => "ok",
            Outcome::Skipped => "skipped",
        }
    }

    pub fn is_failure(self) -> bool {
        matches!(
            self,
            Outcome::Decode | Outcome::ErrorBody | Outcome::Argument
        )
    }
}

#[derive(Debug, Default)]
pub struct Report {
    lines: BTreeMap<(String, Outcome, String), usize>,
    listed: BTreeMap<String, usize>,
    skipped: BTreeMap<String, String>,
    not_covered: BTreeMap<String, Vec<String>>,
    /// Print the text of error messages. Off by default: it can contain names and IDs.
    show_messages: bool,
    messages: BTreeMap<String, BTreeSet<String>>,
}

impl Report {
    pub fn show_messages(&mut self, on: bool) {
        self.show_messages = on;
    }

    fn add_messages(&mut self, operation: &str, messages: impl Iterator<Item = String>) {
        if self.show_messages {
            self.messages
                .entry(operation.to_string())
                .or_default()
                .extend(messages);
        }
    }

    fn message_lines(&self, operation: &str) -> Vec<String> {
        self.messages
            .get(operation)
            .map(|texts| {
                texts
                    .iter()
                    .map(|text| format!("            message: {text}"))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn listed(&mut self, operation: &str, ids: usize) {
        self.listed.insert(operation.to_string(), ids);
    }

    pub fn skipped(&mut self, operation: &str, reason: &str) {
        self.skipped
            .insert(operation.to_string(), reason.to_string());
        self.add(operation, Outcome::Skipped, reason, 1);
    }

    pub fn not_covered(&mut self, operation: &str, reason: &str) {
        self.not_covered
            .entry(reason.to_string())
            .or_default()
            .push(operation.to_string());
    }

    pub fn has_failures(&self) -> bool {
        self.lines
            .keys()
            .any(|(_, outcome, _)| outcome.is_failure())
    }

    fn add(&mut self, operation: &str, outcome: Outcome, detail: &str, count: usize) {
        *self
            .lines
            .entry((operation.to_string(), outcome, detail.to_string()))
            .or_insert(0) += count;
    }

    fn add_finding(&mut self, operation: &str, outcome: Outcome, detail: &str) {
        self.add(operation, outcome, detail, 1);
    }

    pub fn print(&self, verbose: bool) {
        let mut operations: BTreeSet<&str> = BTreeSet::new();
        for (operation, _, _) in self.lines.keys() {
            operations.insert(operation);
        }
        for operation in operations {
            let mut rows: Vec<_> = self
                .lines
                .iter()
                .filter(|((op, _, _), _)| op == operation)
                .collect();
            rows.sort_by_key(|((_, outcome, detail), _)| (*outcome, detail.clone()));
            for ((_, outcome, detail), count) in rows {
                let mut extra = String::new();
                if *outcome == Outcome::Ok {
                    if let Some(ids) = self.listed.get(operation) {
                        extra = format!("   {ids} items listed");
                    }
                }
                if detail.is_empty() {
                    println!(
                        "{:<11} {:<42} ×{}{}",
                        outcome.as_str(),
                        operation,
                        count,
                        extra
                    );
                } else if *outcome == Outcome::Skipped {
                    println!("{:<11} {:<42}     {}", outcome.as_str(), operation, detail);
                } else {
                    println!(
                        "{:<11} {:<42} ×{}   {}",
                        outcome.as_str(),
                        operation,
                        count,
                        detail
                    );
                }
            }
            for line in self.message_lines(operation) {
                println!("{line}");
            }
        }

        let uncovered: usize = self.not_covered.values().map(Vec::len).sum();
        if uncovered > 0 {
            let mut parts = Vec::new();
            for (reason, ops) in &self.not_covered {
                parts.push(format!("{} {reason}", ops.len()));
            }
            println!("not covered {uncovered} operations: {}", parts.join(", "));
            if verbose {
                for (reason, ops) in &self.not_covered {
                    let mut names = ops.clone();
                    names.sort();
                    for name in names {
                        println!("            {name}  {reason}");
                    }
                }
            }
        }

        let mut summary = Vec::new();
        for outcome in [
            Outcome::Ok,
            Outcome::Extra,
            Outcome::Variant,
            Outcome::Decode,
            Outcome::ErrorBody,
            Outcome::Error,
            Outcome::Missing,
            Outcome::Transport,
            Outcome::TooLarge,
            Outcome::Argument,
            Outcome::Skipped,
        ] {
            let count: usize = self
                .lines
                .iter()
                .filter(|((_, got, _), _)| *got == outcome)
                .map(|(_, n)| *n)
                .sum();
            summary.push(format!("{} {count}", outcome.as_str()));
        }
        println!("summary     {}", summary.join(", "));
    }

    pub fn render(&self, verbose: bool) -> String {
        let mut out = String::new();
        let mut operations: BTreeSet<&str> = BTreeSet::new();
        for (operation, _, _) in self.lines.keys() {
            operations.insert(operation);
        }
        for operation in operations {
            let mut rows: Vec<_> = self
                .lines
                .iter()
                .filter(|((op, _, _), _)| op == operation)
                .collect();
            rows.sort_by_key(|((_, outcome, detail), _)| (*outcome, detail.clone()));
            for ((_, outcome, detail), count) in rows {
                if detail.is_empty() {
                    out.push_str(&format!("{} {operation} ×{count}\n", outcome.as_str()));
                } else {
                    out.push_str(&format!(
                        "{} {operation} ×{count} {detail}\n",
                        outcome.as_str()
                    ));
                }
            }
            for line in self.message_lines(operation) {
                out.push_str(&line);
                out.push('\n');
            }
        }
        let uncovered: usize = self.not_covered.values().map(Vec::len).sum();
        if uncovered > 0 {
            out.push_str(&format!("not covered {uncovered}\n"));
            if verbose {
                for (reason, ops) in &self.not_covered {
                    for name in ops {
                        out.push_str(&format!("{name} {reason}\n"));
                    }
                }
            }
        }
        out
    }
}

pub fn record<T: Debug>(
    report: &mut Report,
    operation: &str,
    result: Result<T, Error>,
) -> Option<T> {
    match result {
        Ok(value) => {
            let text = format!("{value:?}");
            let findings = scan(&text);
            drop(text);
            apply_success(report, operation, &findings, "");
            Some(value)
        }
        Err(error) => {
            classify_error(report, operation, &error);
            None
        }
    }
}

fn apply_success(report: &mut Report, operation: &str, findings: &[Finding], prefix: &str) {
    if findings.is_empty() {
        if prefix.is_empty() {
            report.add(operation, Outcome::Ok, "", 1);
        }
        return;
    }
    let mut seen = BTreeSet::new();
    for finding in findings {
        match finding {
            Finding::UnknownField { path, key } => {
                let detail = join_path(prefix, &normalize_path(path), key);
                if seen.insert((Outcome::Extra, detail.clone())) {
                    report.add_finding(operation, Outcome::Extra, &detail);
                }
            }
            Finding::UnknownVariant { path, value } => {
                let detail = if path.is_empty() {
                    format!("{prefix}{value:?}")
                } else {
                    format!("{prefix}{} = {value:?}", normalize_path(path))
                };
                if seen.insert((Outcome::Variant, detail.clone())) {
                    report.add_finding(operation, Outcome::Variant, &detail);
                }
            }
        }
    }
}

/// Replaces list indexes with `[]` and map keys with `[*]`, so that one missing field is
/// one finding, however many list items or map entries carry it.
pub fn normalize_path(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    let mut chars = path.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '[' {
            out.push(ch);
            continue;
        }
        if chars.peek() == Some(&'"') {
            // A Debug-escaped map key: skip to the closing quote, then the bracket.
            chars.next();
            let mut escaped = false;
            for c in chars.by_ref() {
                if escaped {
                    escaped = false;
                } else if c == '\\' {
                    escaped = true;
                } else if c == '"' {
                    break;
                }
            }
            if chars.peek() == Some(&']') {
                chars.next();
            }
            out.push_str("[*]");
        } else {
            for c in chars.by_ref() {
                if c == ']' {
                    break;
                }
            }
            out.push_str("[]");
        }
    }
    out
}

fn join_path(prefix: &str, path: &str, key: &str) -> String {
    let mut out = prefix.to_string();
    if path.is_empty() {
        out.push_str(key);
    } else if path.ends_with('.') {
        out.push_str(path);
        out.push_str(key);
    } else {
        out.push_str(path);
        out.push('.');
        out.push_str(key);
    }
    out
}

fn classify_error(report: &mut Report, operation: &str, error: &Error) {
    match error {
        Error::Decode { expected, .. } => {
            report.add(
                operation,
                Outcome::Decode,
                &format!("expected {expected}"),
                1,
            );
        }
        Error::Api(api) => {
            scan_error_body(report, operation, api.detail());
            match api.detail() {
                ErrorDetail::Vapi(error) => report.add_messages(
                    operation,
                    error
                        .messages
                        .iter()
                        .map(|m| format!("{} {}", m.id, m.default_message)),
                ),
                ErrorDetail::Oauth(error) => {
                    report.add_messages(operation, error.error_description.iter().cloned())
                }
                _ => {}
            }
            if api.error_type() == Some(&ErrorType::OperationNotFound) {
                report.add(operation, Outcome::Missing, "", 1);
                return;
            }
            // A 404 from an operation that took no ID means the operation is missing. With an
            // ID it can also mean the object is gone, so only a body that isn't vAPI counts.
            let with_id = crate::generated::WITH_ID.binary_search(&operation).is_ok();
            if api.status() == 404 && (!with_id || matches!(api.detail(), ErrorDetail::Other)) {
                report.add(operation, Outcome::Missing, "", 1);
                return;
            }
            if matches!(api.detail(), ErrorDetail::Other)
                && json_content_type(api.response().headers())
            {
                report.add(operation, Outcome::ErrorBody, "", 1);
                return;
            }
            let detail = match (api.error_type(), api.detail()) {
                (Some(kind), _) => format!("{} {}", api.status(), error_type_label(kind)),
                (None, ErrorDetail::Vapi(error)) => {
                    // Message IDs are fixed vocabulary, like error types: safe to print.
                    let ids: BTreeSet<&str> =
                        error.messages.iter().map(|m| m.id.as_str()).collect();
                    let ids: Vec<&str> = ids.into_iter().collect();
                    format!(
                        "{} vAPI error without type: {}",
                        api.status(),
                        ids.join(", ")
                    )
                }
                (None, ErrorDetail::Oauth(_)) => format!("{} OAuth error", api.status()),
                (None, _) if json_content_type(api.response().headers()) => {
                    format!("{} JSON body", api.status())
                }
                (None, _) => format!("{} non-JSON body", api.status()),
            };
            report.add(operation, Outcome::Error, &detail, 1);
        }
        Error::TooLarge { .. } => {
            report.add(operation, Outcome::TooLarge, "", 1);
        }
        Error::Transport(inner) => {
            report.add(operation, Outcome::Transport, transport_kind(inner), 1);
        }
        Error::Argument { .. } => {
            report.add(operation, Outcome::Argument, "", 1);
        }
        _ => {
            report.add(operation, Outcome::Error, "other", 1);
        }
    }
}

fn scan_error_body(report: &mut Report, operation: &str, detail: &ErrorDetail) {
    let text = match detail {
        ErrorDetail::Vapi(inner) => format!("{inner:?}"),
        ErrorDetail::Oauth(inner) => format!("{inner:?}"),
        ErrorDetail::Other => return,
        _ => return,
    };
    let findings = scan(&text);
    drop(text);
    apply_success(report, operation, &findings, "error.");
}

fn error_type_label(kind: &ErrorType) -> String {
    match kind {
        ErrorType::Other_(value) => value.clone(),
        other => {
            let debug = format!("{other:?}");
            let mut out = String::new();
            for (i, ch) in debug.chars().enumerate() {
                if ch.is_ascii_uppercase() && i > 0 {
                    out.push('_');
                }
                out.push(ch.to_ascii_uppercase());
            }
            out
        }
    }
}

fn json_content_type(headers: &[(String, String)]) -> bool {
    headers.iter().any(|(name, value)| {
        if !name.eq_ignore_ascii_case("content-type") {
            return false;
        }
        let media = value.split(';').next().unwrap_or(value).trim();
        media.eq_ignore_ascii_case("application/json")
            || media.to_ascii_lowercase().ends_with("+json")
    })
}

fn transport_kind(error: &vc_auto::BoxError) -> &'static str {
    let Some(error) = error.downcast_ref::<ureq::Error>() else {
        return "other";
    };
    match error {
        ureq::Error::Timeout(_) => "timeout",
        ureq::Error::HostNotFound | ureq::Error::ConnectionFailed => "connect",
        ureq::Error::Tls(_) | ureq::Error::Rustls(_) | ureq::Error::Pem(_) => "tls",
        ureq::Error::Io(_) => "io",
        _ => "other",
    }
}

pub fn outcome_class(error: &Error) -> &'static str {
    match error {
        Error::Decode { .. } => "decode",
        Error::Api(_) => "error",
        Error::TooLarge { .. } => "too-large",
        Error::Transport(_) => "transport",
        Error::Argument { .. } => "argument",
        _ => "other",
    }
}

#[cfg(test)]
mod tests {
    use super::normalize_path;

    #[test]
    fn indexes_and_keys_are_normalized() {
        assert_eq!(
            normalize_path("[3].disks[\"2000\"].backing"),
            "[].disks[*].backing"
        );
        assert_eq!(
            normalize_path("info.packages[\"a\\\"]b\"].fields[12]"),
            "info.packages[*].fields[]"
        );
        assert_eq!(normalize_path("plain.path"), "plain.path");
    }
}
