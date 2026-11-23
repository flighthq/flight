//! flight-compiler: rust-only

use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub enum ImportDiagnosticDetailValue {
    Bool(bool),
    Number(f32),
    String(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum ImportDiagnosticSeverity {
    Drop,
    Recover,
    Reject,
    Skip,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImportDiagnostic {
    pub detail: Option<HashMap<String, ImportDiagnosticDetailValue>>,
    pub kind: String,
    pub origin: String,
    pub severity: ImportDiagnosticSeverity,
}

/// Creates an owned diagnostic with its required fields and absent detail.
// flight-lint: allow(conform-extra) native callers can create a standalone diagnostic for the formatter
pub fn create_import_diagnostic(
    severity: ImportDiagnosticSeverity,
    kind: &str,
    origin: &str,
) -> ImportDiagnostic {
    return ImportDiagnostic {
        detail: None,
        kind: kind.to_string(),
        origin: origin.to_string(),
        severity,
    };
}

// flight-lint: allow(conform-extra) D9 enum-string conversion for the TS ImportDiagnosticSeverity string union; TS exports the union and const namespace only
pub fn get_import_diagnostic_severity_string(value: ImportDiagnosticSeverity) -> &'static str {
    return match value {
        ImportDiagnosticSeverity::Drop => "Drop",
        ImportDiagnosticSeverity::Recover => "Recover",
        ImportDiagnosticSeverity::Reject => "Reject",
        ImportDiagnosticSeverity::Skip => "Skip",
    };
}

/// Projects an exact diagnostic severity label to its typed value.
// flight-lint: allow(conform-extra) exposes the TypeScript severity vocabulary as native values
pub fn import_diagnostic_severity(label: &str) -> Option<ImportDiagnosticSeverity> {
    return parse_import_diagnostic_severity(label);
}

// flight-lint: allow(conform-extra) D9 enum-string conversion for the TS ImportDiagnosticSeverity string union; TS exports the union and const namespace only
pub fn parse_import_diagnostic_severity(value: &str) -> Option<ImportDiagnosticSeverity> {
    return match value {
        "Drop" => Some(ImportDiagnosticSeverity::Drop),
        "Recover" => Some(ImportDiagnosticSeverity::Recover),
        "Reject" => Some(ImportDiagnosticSeverity::Reject),
        "Skip" => Some(ImportDiagnosticSeverity::Skip),
        _ => None,
    };
}
