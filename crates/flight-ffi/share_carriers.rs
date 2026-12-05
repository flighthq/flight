//! The share records C builds: the three content alternatives and a file descriptor.
//!
//! Each constructor takes only the record's required field; optional fields are set through the
//! record's generated accessors. These are plain data. Sharing a record into the `Ref` a host
//! capability takes is deliberately absent: no native host lends share capabilities, so the
//! capability-bound share rows stay actionable until a real provider exists.

use std::fmt::Write;

/// (record, constructor stem, the required field the constructor copies).
const RECORDS: &[(&str, &str, &str)] = &[
    ("ShareTextContent", "share_text_content", "text"),
    ("ShareTitleContent", "share_title_content", "title"),
    ("ShareUrlContent", "share_url_content", "url"),
];

pub fn source() -> String {
    let mut out = String::new();
    for (record, stem, field) in RECORDS {
        let ty = format!("flight_sdk::{record}");
        let optional: Vec<&str> = ["text", "title", "url"]
            .into_iter()
            .filter(|name| name != field)
            .collect();
        let rest = optional
            .iter()
            .map(|name| format!("{name}: None"))
            .collect::<Vec<_>>()
            .join(", ");
        writeln!(
            out,
            r#"#[doc = "flight-ffi contract|Creates a caller-owned {record} with a copy of {field} and no {first} or {second}; set those through its accessors. NULL or invalid UTF-8 {field} returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_{stem}|{ty}"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_{stem}({field}: *const std::ffi::c_char) -> *mut {ty} {{
    let Some({field}) = (unsafe {{ ffi_c_str({field}) }}) else {{ return std::ptr::null_mut(); }};
    Box::into_raw(Box::new({ty} {{ {field}: {field}.to_owned(), {rest} }}))
}}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_{stem}(content: *mut {ty}) {{
    if !content.is_null() {{
        unsafe {{ drop(Box::from_raw(content)); }}
    }}
}}"#,
            first = optional[0],
            second = optional[1],
        )
        .unwrap();
    }
    out.push_str(FILE_SOURCE);
    return out;
}

const FILE_SOURCE: &str = r#"#[doc = "flight-ffi contract|Creates a caller-owned ShareFile descriptor from copies of name, mime_type and data_url. A NULL or invalid UTF-8 argument returns NULL; whether the descriptor is shareable is is_share_file_valid's answer."]
#[doc = "flight-ffi ownership|owned-return|flight_free_share_file|flight_sdk::ShareFile"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_share_file(name: *const std::ffi::c_char, mime_type: *const std::ffi::c_char, data_url: *const std::ffi::c_char) -> *mut flight_sdk::ShareFile {
    let (Some(name), Some(mime_type), Some(data_url)) = (unsafe { ffi_c_str(name) }, unsafe { ffi_c_str(mime_type) }, unsafe { ffi_c_str(data_url) }) else {
        return std::ptr::null_mut();
    };
    Box::into_raw(Box::new(flight_sdk::ShareFile { name: name.to_owned(), mime_type: mime_type.to_owned(), data_url: data_url.to_owned() }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_share_file(file: *mut flight_sdk::ShareFile) {
    if !file.is_null() {
        unsafe { drop(Box::from_raw(file)); }
    }
}
"#;
