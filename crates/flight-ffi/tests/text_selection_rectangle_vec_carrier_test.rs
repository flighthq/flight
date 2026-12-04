//! Pins both selection outputs to one declared tagged Vec<TextSelectionRectangle> family.

const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const ROOT_CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));

#[test]
fn text_selection_rectangle_vec_has_one_declared_tagged_carrier() {
    let element = "flight_sdk::TextSelectionRectangle";
    let handle = format!("FfiVecHandle<{element}>");
    assert!(GENERATED.contains(&format!(
        "fn flight_vec_text_selection_rectangle_create() -> *mut {handle}"
    )));
    for signature in [
        format!("fn flight_get_rich_text_selection_rectangles(out: *mut {handle}"),
        format!("fn flight_get_text_input_selection_rectangles(out: *mut {handle}"),
    ] {
        assert!(GENERATED.contains(&signature), "{signature}");
    }

    for line in [
        format!("produce|flight_vec_text_selection_rectangle_create|Box<{handle}>"),
        "function|flight_vec_text_selection_rectangle_create|support|reachable|-".to_string(),
        "function|flight_get_rich_text_selection_rectangles|surface|reachable|-".to_string(),
        "function|flight_get_text_input_selection_rectangles|surface|reachable|-".to_string(),
        "function|flight_vec_text_selection_rectangle_free|support|reachable|-".to_string(),
    ] {
        assert!(GRAPH.lines().any(|candidate| candidate == line), "{line}");
    }
    for symbol in [
        "flight_vec_text_selection_rectangle_create",
        "flight_vec_text_selection_rectangle_push",
        "flight_vec_text_selection_rectangle_len",
        "flight_vec_text_selection_rectangle_get",
        "flight_vec_text_selection_rectangle_free",
    ] {
        assert!(HEADER.contains(symbol), "{symbol}");
    }
    for line in [
        "textinput\tgetTextInputSelectionRectangles\tgenerated\t",
        "textlayout\tgetRichTextSelectionRectangles\tgenerated\t",
    ] {
        assert!(
            ROOT_CENSUS.lines().any(|candidate| candidate == line),
            "{line}"
        );
    }
}
