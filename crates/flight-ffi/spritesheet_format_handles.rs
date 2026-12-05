// The spritesheet registry's behavior-bearing format entry crosses as one caller-owned Arc box.
// The generic mapper deliberately renders generic parameters as c_void. Retype this established
// registrar input in generated Rust; header generation still projects it as void *, while the
// reachability graph can connect the dedicated built-in producer to the cloned input and free.

const ENTRY_ARC: &str = "std::sync::Arc<flight_sdk::SpritesheetFormatEntry>";

fn wrapper_range(source: &str, name: &str) -> std::ops::Range<usize> {
    let marker = format!("pub unsafe extern \"C\" fn {name}(");
    let start = source
        .find(&marker)
        .unwrap_or_else(|| panic!("{name} must be generated"));
    let end = start
        + source[start..]
            .find("\n}\n")
            .unwrap_or_else(|| panic!("{name} wrapper must end"))
        + 3;
    start..end
}

/// Retypes the spritesheet registrar around its shared Arc carrier. The registrar borrows the box
/// for the call and clones the Arc, so the caller retains and may immediately free its handle. NULL
/// is refused before any dereference.
pub fn type_entry_arc_handles(source: &str) -> String {
    let mut output = source.to_string();

    let range = wrapper_range(&output, "flight_register_spritesheet_format");
    let wrapper = &output[range.clone()];
    let raw_param = "entry: *const std::ffi::c_void";
    let registry_guard = "    if registry.is_null() { return; }\n";
    // The shared-handle mapper refuses a NULL entry after the other guards; the typed carrier refuses
    // it directly after the registry, so the guard moves there rather than appearing twice.
    let entry_guard = "    if entry.is_null() { return; }\n";
    let raw_clone = format!("unsafe {{ (*(entry as *const {ENTRY_ARC})).clone() }}");
    assert_eq!(wrapper.matches(raw_param).count(), 1);
    assert_eq!(wrapper.matches(registry_guard).count(), 1);
    assert!(wrapper.matches(entry_guard).count() <= 1);
    assert_eq!(wrapper.matches(&raw_clone).count(), 1);
    let typed = wrapper
        .replacen(entry_guard, "", 1)
        .replacen(raw_param, &format!("entry: *const {ENTRY_ARC}"), 1)
        .replacen(
            registry_guard,
            &(registry_guard.to_string() + entry_guard),
            1,
        )
        .replacen(&raw_clone, "unsafe { (*entry).clone() }", 1);
    output.replace_range(range, &typed);

    return output;
}
