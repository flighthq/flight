// The tagged Vec<T> handle family: each admitted element type has one FfiVecHandle<T> with
// an owned create, len, a borrowed get and free, plus a copying push for C-supplyable Clone values.
// Every consumer of that element, as a `&mut Vec<T>`, `&Vec<T>` or struct slice, takes that same
// handle and refuses a NULL or other-family handle before reading it.

const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));

const FAMILIES: [(&str, &str, bool); 21] = [
    ("bidi_run", "flight_sdk::textbidi::contract::BidiRun", true),
    (
        "collada_element_count",
        "flight_sdk::ColladaElementCount",
        false,
    ),
    (
        "collada_index_entry",
        "flight_sdk::scene3d_formats::contract::ColladaIndexEntry",
        false,
    ),
    ("color_keyframe", "flight_sdk::ColorKeyframe", true),
    ("curve_keyframe", "flight_sdk::CurveKeyframe", true),
    (
        "image_resource_reference",
        "flight_sdk::ImageResourceReference",
        true,
    ),
    ("packable_rectangle", "flight_sdk::PackableRectangle", true),
    ("scene3_dhit", "flight_sdk::Scene3DHit", true),
    (
        "scene3_ddocument_material",
        "flight_sdk::Scene3DDocumentMaterial",
        false,
    ),
    ("shape_command_token", "flight_sdk::ShapeCommandToken", true),
    ("shortcut_modifier", "flight_sdk::ShortcutModifier", true),
    ("text_format_range", "flight_sdk::TextFormatRange", true),
    (
        "text_selection_rectangle",
        "flight_sdk::TextSelectionRectangle",
        true,
    ),
    ("text_segment", "flight_sdk::TextSegment", true),
    (
        "three_ds_chunk_count",
        "flight_sdk::ThreeDsChunkCount",
        false,
    ),
    (
        "three_ds_pivot_entry",
        "flight_sdk::ThreeDsPivotEntry",
        false,
    ),
    ("u32", "u32", true),
    ("u8", "u8", true),
    (
        "unpacked_rectangle_explanation",
        "flight_sdk::UnpackedRectangleExplanation",
        true,
    ),
    ("usize", "usize", true),
    ("video_resource_url", "flight_sdk::VideoResourceUrl", true),
];

fn body(name: &str) -> &'static str {
    return GENERATED
        .split_once(&format!("pub unsafe extern \"C\" fn {name}("))
        .unwrap_or_else(|| panic!("{name} is not generated"))
        .1
        .split_once("\n}\n")
        .unwrap()
        .0;
}

mod vec_handle_family {
    use super::*;

    #[test]
    fn generates_exactly_one_tagged_family_per_admitted_element() {
        let mut tags = std::collections::BTreeSet::new();
        for (slug, element, has_push) in FAMILIES {
            let handle = format!("FfiVecHandle<{element}>");
            assert!(
                body(&format!("flight_vec_{slug}_create"))
                    .starts_with(&format!(") -> *mut {handle} {{"))
            );
            if has_push {
                let push = body(&format!("flight_vec_{slug}_push"));
                if slug == "shortcut_modifier" {
                    assert!(push.starts_with(
                        "handle: *mut FfiVecHandle<flight_sdk::ShortcutModifier>, value: u32) -> bool {\n    if unsafe { ffi_vec_shortcut_modifier_values_ref(handle) }.is_none()"
                    ));
                    assert!(push.contains("ffi_enum_from_u32!(value, ["));
                    assert!(!push.contains("value.as_ref()"));
                } else {
                    let copied = push
                        .find(").cloned() else")
                        .unwrap_or_else(|| panic!("{slug} push does not copy"));
                    let checked = push
                        .find(&format!("ffi_vec_{slug}_values_ref(handle)"))
                        .unwrap_or_else(|| panic!("{slug} push skips the handle check"));
                    assert!(
                        checked < copied,
                        "{slug} push reads the item before checking the handle"
                    );
                    let mutable = push
                        .find(&format!("ffi_vec_{slug}_values(handle)"))
                        .unwrap();
                    assert!(
                        copied < mutable,
                        "{slug} push borrows the values mutably before copying: {push}"
                    );
                }
            } else {
                assert!(!GENERATED.contains(&format!("fn flight_vec_{slug}_push(")));
            }
            for part in ["len", "get", "free"] {
                assert!(
                    HEADER.contains(&format!(" flight_vec_{slug}_{part}(")),
                    "{slug} {part}"
                );
            }
            let tag = body(&format!("flight_vec_{slug}_create"))
                .split_once("tag: ")
                .unwrap()
                .1
                .split_once(',')
                .unwrap()
                .0;
            assert!(tags.insert(tag.to_string()), "{slug} shares a tag");
        }
        // Text has no by-value element pointer, so the plain family never admits String; the one
        // String list is the dedicated text family, which copies text in and out.
        for signature in [
            "flight_vec_string_create() -> *mut FfiVecHandle<String> {",
            "flight_vec_string_len(handle: *const FfiVecHandle<String>) -> usize {",
            "flight_vec_string_get(handle: *const FfiVecHandle<String>, index: usize) -> *mut std::ffi::c_char {",
            "flight_vec_string_free(handle: *mut FfiVecHandle<String>) {",
        ] {
            assert!(
                GENERATED.contains(&format!("pub unsafe extern \"C\" fn {signature}")),
                "{signature}"
            );
        }
        // Text C cannot represent (an interior NUL) reads as NULL, never as an empty string.
        assert!(GENERATED.contains(
            "Some(text) => std::ffi::CString::new(text.as_str()).map_or(std::ptr::null_mut(), std::ffi::CString::into_raw),"
        ));
        assert!(GENERATED.contains(
            "pub unsafe extern \"C\" fn flight_vec_string_push(handle: *mut FfiVecHandle<String>, text: *const std::ffi::c_char) -> bool {"
        ));
        assert!(
            !GENERATED.contains("fn flight_vec_f32_create("),
            "only admitted elements get a family"
        );
        let enum_get = body("flight_vec_shortcut_modifier_get");
        assert!(enum_get.starts_with(
            "handle: *const FfiVecHandle<flight_sdk::ShortcutModifier>, index: usize, out: *mut u32) -> bool {"
        ));
        assert!(!enum_get.contains("*const flight_sdk::ShortcutModifier"));
    }

    // A borrow into a handle's values, like _get, is anchored to the handle staying unwritten.
    #[test]
    fn anchors_borrowed_returns_into_a_handle_to_the_handle_staying_unwritten() {
        let selected = GENERATED
            .split_once("pub unsafe extern \"C\" fn flight_select_video_resource_url(")
            .unwrap()
            .0;
        let doc = selected
            .rsplit_once("#[doc = \"flight-ffi ownership|")
            .unwrap()
            .1;
        assert!(
            doc.starts_with("borrowed|the sources input handle remains alive, and the sources Vec handle is not pushed to or passed to a consumer that writes it\"]"),
            "{doc}"
        );
    }

    #[test]
    fn serves_the_picking_binpack_textbidi_and_video_consumers_through_the_same_handle() {
        for (wrapper, parameter, handle, accessor) in [
            (
                "flight_pick_scene3d_all",
                "out_array",
                "*mut FfiVecHandle<flight_sdk::Scene3DHit>",
                "ffi_vec_scene3_dhit_values(out_array)",
            ),
            (
                "flight_explain_unpacked_rectangles",
                "out",
                "*mut FfiVecHandle<flight_sdk::UnpackedRectangleExplanation>",
                "ffi_vec_unpacked_rectangle_explanation_values(out)",
            ),
            (
                "flight_explain_unpacked_rectangles",
                "rectangles",
                "*const FfiVecHandle<flight_sdk::PackableRectangle>",
                "ffi_vec_packable_rectangle_values_ref(rectangles)",
            ),
            (
                "flight_get_bidi_runs",
                "out",
                "*mut FfiVecHandle<flight_sdk::textbidi::contract::BidiRun>",
                "ffi_vec_bidi_run_values(out)",
            ),
            (
                "flight_particle_color_curve_to_keyframes",
                "out",
                "*mut FfiVecHandle<flight_sdk::ColorKeyframe>",
                "ffi_vec_color_keyframe_values(out)",
            ),
            (
                "flight_particle_curve_to_keyframes",
                "out",
                "*mut FfiVecHandle<flight_sdk::CurveKeyframe>",
                "ffi_vec_curve_keyframe_values(out)",
            ),
            (
                "flight_get_rich_text_format_ranges_in",
                "out",
                "*mut FfiVecHandle<flight_sdk::TextFormatRange>",
                "ffi_vec_text_format_range_values(out)",
            ),
            (
                "flight_reorder_bidi_line",
                "out",
                "*mut FfiVecHandle<usize>",
                "ffi_vec_usize_values(out)",
            ),
            (
                "flight_load_video_resource_from_urls",
                "sources",
                "*const FfiVecHandle<flight_sdk::VideoResourceUrl>",
                "ffi_vec_video_resource_url_values_ref(sources)",
            ),
        ] {
            let body = body(wrapper);
            assert!(
                body.contains(&format!("{parameter}: {handle}")),
                "{wrapper} {parameter}: {body}"
            );
            let refusal =
                format!("let Some({parameter}_values) = (unsafe {{ {accessor} }}) else {{");
            let refused_at = body
                .find(&refusal)
                .unwrap_or_else(|| panic!("{wrapper} reads {parameter} unchecked"));
            let call = format!("flight_sdk::{}(", wrapper.trim_start_matches("flight_"));
            let call_at = body
                .find(&call)
                .unwrap_or_else(|| panic!("{wrapper} never calls {call}"));
            assert!(
                refused_at < call_at,
                "{wrapper} calls before refusing {parameter}"
            );
        }
    }

    #[test]
    fn optional_mutable_vectors_use_the_same_tagged_family() {
        for wrapper in [
            "flight_create_embedded_texture_ref",
            "flight_create_external_texture_ref",
        ] {
            let body = body(wrapper);
            assert!(
                body.contains("resources: *mut FfiVecHandle<flight_sdk::ImageResourceReference>")
            );
            assert!(body.contains(
                "if resources.is_null() { None } else { let Some(values) = (unsafe { ffi_vec_image_resource_reference_values(resources) }) else { return std::ptr::null_mut(); }; Some(values) }"
            ));
            assert!(body.contains("resources_values"));
        }
    }

    #[test]
    fn leaves_no_admitted_element_on_an_opaque_or_struct_array_representation() {
        for (_, element, _) in FAMILIES {
            for stale in [
                format!("as *mut Vec<{element}>)"),
                format!("as *const Vec<{element}>)"),
            ] {
                assert!(!GENERATED.contains(&stale), "{stale}");
            }
            if element.starts_with("flight_sdk::") {
                assert!(
                    !GENERATED.contains(&format!("_ptr: *const {element}, ")),
                    "{element} slice"
                );
            }
        }
    }
}
