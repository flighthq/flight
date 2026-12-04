use std::fs;
use std::path::Path;

use crate::haxe_common::write_if_changed;
use crate::option_field::NativeOptionTarget;

pub fn owned_string_type(target: NativeOptionTarget) -> &'static str {
    match target {
        NativeOptionTarget::Hl => "hl.Bytes",
        NativeOptionTarget::Cpp => "cpp.RawPointer<cpp.Char>",
    }
}

pub fn borrowed_string_type(target: NativeOptionTarget) -> &'static str {
    match target {
        NativeOptionTarget::Hl => "hl.Bytes",
        NativeOptionTarget::Cpp => "cpp.ConstCharStar",
    }
}

fn render_native_string_ffi(target: NativeOptionTarget) -> String {
    return format!(
        "package flight.{};\n\n@:noCompletion extern class NativeStringFfi {{\n\t{}\n\tpublic static function freeString(value:{}):Void;\n}}\n",
        target.backend(),
        target.attribute("flight_free_string"),
        owned_string_type(target)
    );
}

pub fn generate_native_string_ffi(out_dir: &Path, target: NativeOptionTarget) {
    let path = out_dir
        .join("flight")
        .join(target.backend())
        .join("NativeStringFfi.hx");
    write_if_changed(&path, &render_native_string_ffi(target));
}

pub fn verify_native_string_ffi(
    backend_dir: &Path,
    target: NativeOptionTarget,
) -> Option<String> {
    let helper = fs::read_to_string(backend_dir.join("NativeStringFfi.hx")).unwrap_or_default();
    let declaration = format!(
        "{}\n\tpublic static function freeString(value:{}):Void;",
        target.attribute("flight_free_string"),
        owned_string_type(target)
    );
    if helper.contains(&declaration) {
        None
    } else {
        Some(format!(
            "{} has no exact owned-pointer flight_free_string helper",
            target.backend()
        ))
    }
}
