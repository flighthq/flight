use super::*;

#[test]
fn synthetic_flight_document_reaches_text_consumer() {
    unsafe {
        let document = flight_create_synthetic_flight_document();
        assert!(!document.is_null());
        assert_eq!(flight_get_flight_document_default_scene(document), 0);
        assert_eq!(flight_get_flight_document_version(document), 1.0);

        let text = flight_format_flight_document_text(document);
        assert!(!text.is_null());
        let text_ref = &*text;
        assert!(text_ref.contains("kind: Scene2D"));
        assert!(text_ref.contains("kind: DisplayObject"));

        flight_free_flight_document_text(text);
        flight_free_flight_document(document);
    }
}
