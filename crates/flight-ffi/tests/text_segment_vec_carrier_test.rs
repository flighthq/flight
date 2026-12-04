//! Pins the three segmentation outputs to one declared tagged Vec<TextSegment> family.

const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const ROOT_CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));

#[test]
fn text_segment_vec_has_one_declared_tagged_carrier() {
    let element = "flight_sdk::TextSegment";
    let handle = format!("FfiVecHandle<{element}>");
    assert!(GENERATED.contains(&format!(
        "fn flight_vec_text_segment_create() -> *mut {handle}"
    )));
    assert!(GENERATED.contains(&format!(
        "fn flight_segment_graphemes(out: *mut {handle}"
    )));

    for line in [
        format!("produce|flight_vec_text_segment_create|Box<{handle}>"),
        "function|flight_vec_text_segment_create|support|reachable|-".to_string(),
        "function|flight_segment_graphemes|surface|reachable|-".to_string(),
        "function|flight_segment_sentences|surface|reachable|-".to_string(),
        "function|flight_segment_words|surface|reachable|-".to_string(),
        "function|flight_vec_text_segment_free|support|reachable|-".to_string(),
    ] {
        assert!(GRAPH.lines().any(|candidate| candidate == line), "{line}");
    }
    for symbol in [
        "flight_vec_text_segment_create",
        "flight_vec_text_segment_len",
        "flight_vec_text_segment_get",
        "flight_vec_text_segment_free",
    ] {
        assert!(HEADER.contains(symbol), "{symbol}");
    }
    for line in [
        "textsegment\tsegmentGraphemes\tgenerated\t",
        "textsegment\tsegmentSentences\tgenerated\t",
        "textsegment\tsegmentWords\tgenerated\t",
    ] {
        assert!(
            ROOT_CENSUS.lines().any(|candidate| candidate == line),
            "{line}"
        );
    }
}
