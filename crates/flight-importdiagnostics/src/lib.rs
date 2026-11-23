//! flight-compiler: target-native

mod import_diagnostic_collector;
mod import_diagnostic_text;
mod types;

pub mod contract;

// The public lane exposes the collector, formatter, diagnostic types, and native value producers.
// D9 enum string conversions are contract-only.
pub use contract::ImportDiagnostic;
pub use contract::ImportDiagnosticDetailValue;
pub use contract::ImportDiagnosticSeverity;
pub use contract::collect_import_diagnostics;
pub use contract::create_import_diagnostic;
pub use contract::format_import_diagnostic;
pub use contract::import_diagnostic_severity;
pub use contract::report_import_diagnostic;
