//! flight-compiler: rust-only
use flight_capture::{
    CaptureBaselineField, CaptureBaselineProvenanceField, get_capture_baseline_field_string,
    get_capture_baseline_provenance_field_string, parse_capture_baseline_field,
    parse_capture_baseline_provenance_field,
};

mod get_capture_baseline_field_string {
    use super::*;

    #[test]
    fn maps_each_closed_field_to_its_source_name() {
        assert_eq!(
            get_capture_baseline_field_string(CaptureBaselineField::Fingerprint),
            "fingerprint"
        );
        assert_eq!(
            get_capture_baseline_field_string(CaptureBaselineField::Sha256),
            "sha256"
        );
    }
}

mod get_capture_baseline_provenance_field_string {
    use super::*;

    #[test]
    fn maps_each_closed_field_to_its_source_name() {
        assert_eq!(
            get_capture_baseline_provenance_field_string(
                CaptureBaselineProvenanceField::Fingerprint
            ),
            "fingerprint"
        );
        assert_eq!(
            get_capture_baseline_provenance_field_string(CaptureBaselineProvenanceField::Sha256),
            "sha256"
        );
    }
}

mod parse_capture_baseline_field {
    use super::*;

    #[test]
    fn parses_the_source_names_and_rejects_anything_else() {
        for field in [
            CaptureBaselineField::Fingerprint,
            CaptureBaselineField::Sha256,
        ] {
            assert_eq!(
                parse_capture_baseline_field(get_capture_baseline_field_string(field)),
                Some(field)
            );
        }
        assert_eq!(parse_capture_baseline_field("sourceHash"), None);
        assert_eq!(parse_capture_baseline_field(""), None);
    }
}

mod parse_capture_baseline_provenance_field {
    use super::*;

    #[test]
    fn parses_the_source_names_and_rejects_anything_else() {
        for field in [
            CaptureBaselineProvenanceField::Fingerprint,
            CaptureBaselineProvenanceField::Sha256,
        ] {
            assert_eq!(
                parse_capture_baseline_provenance_field(
                    get_capture_baseline_provenance_field_string(field)
                ),
                Some(field)
            );
        }
        assert_eq!(parse_capture_baseline_provenance_field("sourceHash"), None);
        assert_eq!(parse_capture_baseline_provenance_field(""), None);
    }
}
