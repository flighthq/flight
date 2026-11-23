//! flight-compiler: rust-only

use flight_importdiagnostics::contract::*;

mod get_import_diagnostic_severity_string {
    use super::*;

    #[test]
    fn returns_every_exact_ts_string() {
        assert_eq!(
            get_import_diagnostic_severity_string(ImportDiagnosticSeverity::Drop),
            "Drop"
        );
        assert_eq!(
            get_import_diagnostic_severity_string(ImportDiagnosticSeverity::Recover),
            "Recover"
        );
        assert_eq!(
            get_import_diagnostic_severity_string(ImportDiagnosticSeverity::Reject),
            "Reject"
        );
        assert_eq!(
            get_import_diagnostic_severity_string(ImportDiagnosticSeverity::Skip),
            "Skip"
        );
    }
}

#[test]
fn native_severity_projection_preserves_exact_labels_and_ordinals() {
    for (ordinal, label) in ["Drop", "Recover", "Reject", "Skip"]
        .into_iter()
        .enumerate()
    {
        let severity = flight_importdiagnostics::import_diagnostic_severity(label).unwrap();
        assert_eq!(get_import_diagnostic_severity_string(severity), label);
        assert_eq!(severity as usize, ordinal);
    }
    assert_eq!(
        flight_importdiagnostics::import_diagnostic_severity("drop"),
        None
    );
}

mod parse_import_diagnostic_severity {
    use super::*;

    #[test]
    fn parses_exact_ts_strings_and_rejects_other_spelling() {
        assert_eq!(
            parse_import_diagnostic_severity("Drop"),
            Some(ImportDiagnosticSeverity::Drop)
        );
        assert_eq!(
            parse_import_diagnostic_severity("Recover"),
            Some(ImportDiagnosticSeverity::Recover)
        );
        assert_eq!(
            parse_import_diagnostic_severity("Reject"),
            Some(ImportDiagnosticSeverity::Reject)
        );
        assert_eq!(
            parse_import_diagnostic_severity("Skip"),
            Some(ImportDiagnosticSeverity::Skip)
        );
        assert_eq!(parse_import_diagnostic_severity("drop"), None);
    }
}
