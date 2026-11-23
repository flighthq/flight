use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use crate::ffi_surface::{FfiSignature, FfiSurface, HostSectionSurface};
use crate::haxe_common::write_if_changed;
use crate::parse::to_camel_case;

const HEADLESS_GUARD: &str = "FLIGHT_HOST_HEADLESS";

const HEADLESS_OPAQUE_TYPES: &[(&str, bool)] = &[
    ("HeadlessHost", false),
    ("HeadlessHostOptions", false),
    ("HeadlessHostExplanation", false),
    ("HeadlessReadBackExplanation", false),
    // These are registry tokens lent by the host. Their distinct Haxe types deliberately expose
    // no free/destroy method; the live HeadlessHost owns and invalidates them.
    ("HeadlessHostRenderTarget", true),
    ("HeadlessHostSurface", true),
    ("HeadlessHostWgpuCapability", true),
    ("HeadlessHostWgpuDevice", true),
];

const HEADLESS_ENUMS: &[(&str, &[(&str, i32)])] = &[
    (
        "HeadlessHostExplanationReason",
        &[
            ("Ready", 0),
            ("NoAdapter", 1),
            ("SoftwareAdapterRejected", 2),
            ("DeviceRequestFailed", 3),
        ],
    ),
    (
        "HeadlessHostPowerPreference",
        &[("None", 0), ("LowPower", 1), ("HighPerformance", 2)],
    ),
    (
        "HeadlessReadBackExplanationReason",
        &[
            ("Ready", 0),
            ("CaptureNotEnabled", 1),
            ("NoCapturedFrame", 2),
            ("MapFailed", 3),
        ],
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HostType {
    Void,
    Bool,
    U32,
    I64,
    OwnedString,
    Bitmap,
    HeadlessHost,
    HeadlessHostOptions,
    HeadlessHostExplanation,
    HeadlessReadBackExplanation,
    HeadlessHostRenderTarget,
    HeadlessHostSurface,
    HeadlessHostWgpuCapability,
    HeadlessHostWgpuDevice,
    HeadlessHostExplanationReason,
    HeadlessHostPowerPreference,
    HeadlessReadBackExplanationReason,
}

#[derive(Clone, Copy)]
struct Value {
    ty: HostType,
    nullable: bool,
}

#[derive(Clone)]
struct HostFunction {
    symbol: &'static str,
    params: Vec<(&'static str, Value)>,
    ret: Value,
}

const fn value(ty: HostType) -> Value {
    return Value {
        ty,
        nullable: false,
    };
}

const fn nullable(ty: HostType) -> Value {
    return Value { ty, nullable: true };
}

fn function(symbol: &'static str, params: Vec<(&'static str, Value)>, ret: Value) -> HostFunction {
    return HostFunction {
        symbol,
        params,
        ret,
    };
}

fn headless_functions() -> Vec<HostFunction> {
    use HostType::*;
    return vec![
        function(
            "flight_create_bitmap_from_headless_screen_render_target",
            vec![
                ("target", value(HeadlessHostRenderTarget)),
                ("timeoutMs", value(I64)),
            ],
            nullable(Bitmap),
        ),
        function(
            "flight_create_headless_host",
            vec![("options", nullable(HeadlessHostOptions))],
            nullable(HeadlessHost),
        ),
        function(
            "flight_create_headless_host_options",
            vec![],
            value(HeadlessHostOptions),
        ),
        function(
            "flight_create_headless_host_render_target",
            vec![
                ("host", value(HeadlessHost)),
                ("width", value(U32)),
                ("height", value(U32)),
            ],
            nullable(HeadlessHostRenderTarget),
        ),
        function(
            "flight_create_headless_host_surface",
            vec![
                ("host", value(HeadlessHost)),
                ("width", value(U32)),
                ("height", value(U32)),
            ],
            nullable(HeadlessHostSurface),
        ),
        function(
            "flight_destroy_headless_host",
            vec![("host", nullable(HeadlessHost))],
            value(Void),
        ),
        function(
            "flight_explain_headless_host",
            vec![("options", nullable(HeadlessHostOptions))],
            nullable(HeadlessHostExplanation),
        ),
        function(
            "flight_explain_headless_screen_render_target_read_back",
            vec![
                ("target", value(HeadlessHostRenderTarget)),
                ("timeoutMs", value(I64)),
            ],
            nullable(HeadlessReadBackExplanation),
        ),
        function(
            "flight_free_headless_host_explanation",
            vec![("explanation", nullable(HeadlessHostExplanation))],
            value(Void),
        ),
        function(
            "flight_free_headless_host_options",
            vec![("options", nullable(HeadlessHostOptions))],
            value(Void),
        ),
        function(
            "flight_free_headless_read_back_explanation",
            vec![("explanation", nullable(HeadlessReadBackExplanation))],
            value(Void),
        ),
        function(
            "flight_get_headless_host_adapter_backend",
            vec![("host", value(HeadlessHost))],
            nullable(OwnedString),
        ),
        function(
            "flight_get_headless_host_adapter_name",
            vec![("host", value(HeadlessHost))],
            nullable(OwnedString),
        ),
        function(
            "flight_get_headless_host_explanation_adapter_backend",
            vec![("explanation", value(HeadlessHostExplanation))],
            nullable(OwnedString),
        ),
        function(
            "flight_get_headless_host_explanation_adapter_name",
            vec![("explanation", value(HeadlessHostExplanation))],
            nullable(OwnedString),
        ),
        function(
            "flight_get_headless_host_explanation_message",
            vec![("explanation", value(HeadlessHostExplanation))],
            nullable(OwnedString),
        ),
        function(
            "flight_get_headless_host_explanation_reason",
            vec![("explanation", value(HeadlessHostExplanation))],
            value(HeadlessHostExplanationReason),
        ),
        function(
            "flight_get_headless_host_options_allow_dx12",
            vec![("options", value(HeadlessHostOptions))],
            value(Bool),
        ),
        function(
            "flight_get_headless_host_options_allow_metal",
            vec![("options", value(HeadlessHostOptions))],
            value(Bool),
        ),
        function(
            "flight_get_headless_host_options_allow_software_adapter",
            vec![("options", value(HeadlessHostOptions))],
            value(Bool),
        ),
        function(
            "flight_get_headless_host_options_allow_vulkan",
            vec![("options", value(HeadlessHostOptions))],
            value(Bool),
        ),
        function(
            "flight_get_headless_host_options_power_preference",
            vec![("options", value(HeadlessHostOptions))],
            value(HeadlessHostPowerPreference),
        ),
        function(
            "flight_get_headless_host_wgpu_capability",
            vec![("host", value(HeadlessHost))],
            nullable(HeadlessHostWgpuCapability),
        ),
        function(
            "flight_get_headless_host_wgpu_device",
            vec![("host", value(HeadlessHost))],
            nullable(HeadlessHostWgpuDevice),
        ),
        function(
            "flight_get_headless_read_back_explanation_message",
            vec![("explanation", value(HeadlessReadBackExplanation))],
            nullable(OwnedString),
        ),
        function(
            "flight_get_headless_read_back_explanation_reason",
            vec![("explanation", value(HeadlessReadBackExplanation))],
            value(HeadlessReadBackExplanationReason),
        ),
        function(
            "flight_is_headless_host_destroyed",
            vec![("host", nullable(HeadlessHost))],
            value(Bool),
        ),
        function(
            "flight_is_headless_host_software_adapter",
            vec![("host", value(HeadlessHost))],
            value(Bool),
        ),
        function(
            "flight_set_headless_host_options_allow_dx12",
            vec![
                ("options", value(HeadlessHostOptions)),
                ("value", value(Bool)),
            ],
            value(Bool),
        ),
        function(
            "flight_set_headless_host_options_allow_metal",
            vec![
                ("options", value(HeadlessHostOptions)),
                ("value", value(Bool)),
            ],
            value(Bool),
        ),
        function(
            "flight_set_headless_host_options_allow_software_adapter",
            vec![
                ("options", value(HeadlessHostOptions)),
                ("value", value(Bool)),
            ],
            value(Bool),
        ),
        function(
            "flight_set_headless_host_options_allow_vulkan",
            vec![
                ("options", value(HeadlessHostOptions)),
                ("value", value(Bool)),
            ],
            value(Bool),
        ),
        function(
            "flight_set_headless_host_options_power_preference",
            vec![
                ("options", value(HeadlessHostOptions)),
                ("value", value(HeadlessHostPowerPreference)),
            ],
            value(HeadlessHostPowerPreference),
        ),
    ];
}

impl HostType {
    fn c_type(self) -> &'static str {
        use HostType::*;
        return match self {
            Void => "void",
            Bool => "bool",
            U32
            | HeadlessHostExplanationReason
            | HeadlessHostPowerPreference
            | HeadlessReadBackExplanationReason => "uint32_t",
            I64 => "int64_t",
            OwnedString => "char *",
            HeadlessHost => "FlightHeadlessHost *",
            Bitmap
            | HeadlessHostOptions
            | HeadlessHostExplanation
            | HeadlessReadBackExplanation
            | HeadlessHostRenderTarget
            | HeadlessHostSurface
            | HeadlessHostWgpuCapability
            | HeadlessHostWgpuDevice => "void *",
        };
    }

    fn hl_carrier(self) -> &'static str {
        use HostType::*;
        return match self {
            Void => "_VOID",
            Bool => "_BOOL",
            U32
            | HeadlessHostExplanationReason
            | HeadlessHostPowerPreference
            | HeadlessReadBackExplanationReason => "_I32",
            I64 => "_I64",
            OwnedString
            | Bitmap
            | HeadlessHost
            | HeadlessHostOptions
            | HeadlessHostExplanation
            | HeadlessReadBackExplanation
            | HeadlessHostRenderTarget
            | HeadlessHostSurface
            | HeadlessHostWgpuCapability
            | HeadlessHostWgpuDevice => "_BYTES",
        };
    }

    fn backend_type(self, backend: Backend, native: bool) -> String {
        use HostType::*;
        let package = backend.package();
        return match self {
            Void => "Void".to_string(),
            Bool => "Bool".to_string(),
            U32 => "Int".to_string(),
            I64 => "haxe.Int64".to_string(),
            OwnedString if native && backend == Backend::Hl => "hl.Bytes".to_string(),
            OwnedString if native => "cpp.ConstCharStar".to_string(),
            OwnedString => "String".to_string(),
            Bitmap => format!("{package}.Bitmap"),
            HeadlessHost => format!("{package}.HeadlessHost"),
            HeadlessHostOptions => format!("{package}.HeadlessHostOptions"),
            HeadlessHostExplanation => format!("{package}.HeadlessHostExplanation"),
            HeadlessReadBackExplanation => {
                format!("{package}.HeadlessReadBackExplanation")
            }
            HeadlessHostRenderTarget => format!("{package}.HeadlessHostRenderTarget"),
            HeadlessHostSurface => format!("{package}.HeadlessHostSurface"),
            HeadlessHostWgpuCapability => format!("{package}.HeadlessHostWgpuCapability"),
            HeadlessHostWgpuDevice => format!("{package}.HeadlessHostWgpuDevice"),
            HeadlessHostExplanationReason
            | HeadlessHostPowerPreference
            | HeadlessReadBackExplanationReason => "Int".to_string(),
        };
    }

    fn public_type(self) -> &'static str {
        use HostType::*;
        return match self {
            Void => "Void",
            Bool => "Bool",
            U32 => "Int",
            I64 => "haxe.Int64",
            OwnedString => "String",
            Bitmap => "Bitmap",
            HeadlessHost => "HeadlessHost",
            HeadlessHostOptions => "HeadlessHostOptions",
            HeadlessHostExplanation => "HeadlessHostExplanation",
            HeadlessReadBackExplanation => "HeadlessReadBackExplanation",
            HeadlessHostRenderTarget => "HeadlessHostRenderTarget",
            HeadlessHostSurface => "HeadlessHostSurface",
            HeadlessHostWgpuCapability => "HeadlessHostWgpuCapability",
            HeadlessHostWgpuDevice => "HeadlessHostWgpuDevice",
            HeadlessHostExplanationReason => "HeadlessHostExplanationReason",
            HeadlessHostPowerPreference => "HeadlessHostPowerPreference",
            HeadlessReadBackExplanationReason => "HeadlessReadBackExplanationReason",
        };
    }
}

impl Value {
    fn backend_type(self, backend: Backend, native: bool) -> String {
        return nullable_type(self.ty.backend_type(backend, native), self.nullable);
    }

    fn public_type(self) -> String {
        return nullable_type(self.ty.public_type().to_string(), self.nullable);
    }
}

fn nullable_type(ty: String, nullable: bool) -> String {
    if nullable && ty != "Void" {
        return format!("Null<{ty}>");
    }
    return ty;
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Backend {
    Hl,
    Cpp,
}

impl Backend {
    fn package(self) -> &'static str {
        return match self {
            Backend::Hl => "flight._hl",
            Backend::Cpp => "flight._cpp",
        };
    }

    fn handle(self) -> &'static str {
        return match self {
            Backend::Hl => "hl.Bytes",
            Backend::Cpp => "cpp.Star<cpp.Void>",
        };
    }
}

fn haxe_name(symbol: &str) -> String {
    return to_camel_case(symbol.strip_prefix("flight_").unwrap_or(symbol));
}

fn validate_headless_section(section: &HostSectionSurface, functions: &[HostFunction]) {
    let expected: BTreeSet<&str> = functions.iter().map(|function| function.symbol).collect();
    let c_symbols: BTreeSet<&str> = section.c.keys().map(String::as_str).collect();
    let hl_symbols: BTreeSet<&str> = section.hl.keys().map(String::as_str).collect();
    assert_eq!(
        c_symbols, expected,
        "{HEADLESS_GUARD} C section changed; update its typed Haxe profile"
    );
    assert_eq!(
        hl_symbols, expected,
        "{HEADLESS_GUARD} HashLink section changed; update its typed Haxe profile"
    );
    for function in functions {
        let expected_c = FfiSignature {
            ret: function.ret.ty.c_type().to_string(),
            params: function
                .params
                .iter()
                .map(|(_, value)| value.ty.c_type().to_string())
                .collect(),
        };
        let expected_hl = FfiSignature {
            ret: function.ret.ty.hl_carrier().to_string(),
            params: function
                .params
                .iter()
                .map(|(_, value)| value.ty.hl_carrier().to_string())
                .collect(),
        };
        assert_eq!(
            section.c.get(function.symbol),
            Some(&expected_c),
            "{} C signature changed",
            function.symbol
        );
        assert_eq!(
            section.hl.get(function.symbol),
            Some(&expected_hl),
            "{} HashLink signature changed",
            function.symbol
        );
    }
}

fn emit_backend_module(backend: Backend, functions: &[HostFunction]) -> String {
    let mut output = String::new();
    writeln!(output, "package {}._fn;\n", backend.package()).unwrap();
    writeln!(output, "private extern class HostHeadlessNative {{").unwrap();
    for function in functions {
        let name = haxe_name(function.symbol);
        let params = function
            .params
            .iter()
            .map(|(name, value)| format!("{name}:{}", value.backend_type(backend, true)))
            .collect::<Vec<_>>()
            .join(", ");
        let ret = function.ret.backend_type(backend, true);
        match backend {
            Backend::Hl => writeln!(
                output,
                "\t@:hlNative(\"flight\", \"{}\")\n\tpublic static function {name}({params}):{ret};",
                function.symbol
            )
            .unwrap(),
            Backend::Cpp => writeln!(
                output,
                "\t@:native(\"{}\")\n\tpublic static function {name}({params}):{ret};",
                function.symbol
            )
            .unwrap(),
        }
    }
    writeln!(output, "}}\n\nclass HostHeadless {{").unwrap();
    for function in functions {
        let name = haxe_name(function.symbol);
        let params = function
            .params
            .iter()
            .map(|(name, value)| format!("{name}:{}", value.backend_type(backend, false)))
            .collect::<Vec<_>>()
            .join(", ");
        let args = function
            .params
            .iter()
            .map(|(name, _)| *name)
            .collect::<Vec<_>>()
            .join(", ");
        let ret = function.ret.backend_type(backend, false);
        if function.ret.ty == HostType::Void {
            writeln!(
                output,
                "\tpublic static inline function {name}({params}):Void HostHeadlessNative.{name}({args});"
            )
            .unwrap();
        } else if function.ret.ty == HostType::OwnedString {
            writeln!(
                output,
                "\tpublic static inline function {name}({params}):{ret} return __takeOwnedString(HostHeadlessNative.{name}({args}));"
            )
            .unwrap();
        } else {
            writeln!(
                output,
                "\tpublic static inline function {name}({params}):{ret} return HostHeadlessNative.{name}({args});"
            )
            .unwrap();
        }
    }
    match backend {
        Backend::Hl => {
            writeln!(
                output,
                "\n\tprivate static inline function __takeOwnedString(value:hl.Bytes):Null<String> {{\n\t\tif (value == null) return null;\n\t\tvar result = @:privateAccess String.fromUTF8(value);\n\t\tApp.freeString(value);\n\t\treturn result;\n\t}}"
            )
            .unwrap();
        }
        Backend::Cpp => {
            writeln!(
                output,
                "\n\tprivate static inline function __takeOwnedString(value:cpp.ConstCharStar):Null<String> {{\n\t\tif (value == null) return null;\n\t\tvar result:String = (cast value : cpp.ConstCharStar);\n\t\tApp.freeString(value);\n\t\treturn result;\n\t}}"
            )
            .unwrap();
        }
    }
    writeln!(output, "}}").unwrap();
    return output;
}

fn emit_backend_opaque_type(backend: Backend, name: &str, borrowed: bool) -> String {
    let borrowed_note = if borrowed {
        "\n/** Borrowed from a live HeadlessHost; do not free or retain after host destruction. */"
    } else {
        ""
    };
    let conversion = if borrowed {
        format!(" to {}", backend.handle())
    } else {
        String::new()
    };
    return format!(
        "package {};{borrowed_note}\nabstract {name}({}){conversion} {{}}\n",
        backend.package(),
        backend.handle()
    );
}

fn emit_type_dispatch(name: &str) -> String {
    return format!(
        "package flight;\n\n#if hl\ntypedef {name} = flight._hl.{name};\n#elseif cpp\ntypedef {name} = flight._cpp.{name};\n#else\n#error \"flight.{name} is available only for native host builds.\"\n#end\n"
    );
}

fn emit_enum(name: &str, values: &[(&str, i32)]) -> String {
    let mut output = format!("package flight;\n\nabstract {name}(Int) from Int to Int {{\n");
    for (variant, value) in values {
        writeln!(
            output,
            "\tpublic static inline var {variant}:{name} = {value};"
        )
        .unwrap();
    }
    writeln!(output, "}}").unwrap();
    return output;
}

fn emit_public_module(functions: &[HostFunction]) -> String {
    let mut output = String::from("package flight;\n\n#if (hl || cpp)\n");
    for function in functions {
        let name = haxe_name(function.symbol);
        let params = function
            .params
            .iter()
            .map(|(name, value)| format!("{name}:{}", value.public_type()))
            .collect::<Vec<_>>()
            .join(", ");
        let args = function
            .params
            .iter()
            .map(|(name, _)| *name)
            .collect::<Vec<_>>()
            .join(", ");
        let ret = function.ret.public_type();
        writeln!(output, "extern inline function {name}({params}):{ret} {{").unwrap();
        writeln!(output, "#if hl").unwrap();
        if function.ret.ty == HostType::Void {
            writeln!(output, "\tflight._hl._fn.HostHeadless.{name}({args});").unwrap();
        } else {
            writeln!(
                output,
                "\treturn cast flight._hl._fn.HostHeadless.{name}({args});"
            )
            .unwrap();
        }
        writeln!(output, "#elseif cpp").unwrap();
        if function.ret.ty == HostType::Void {
            writeln!(output, "\tflight._cpp._fn.HostHeadless.{name}({args});").unwrap();
        } else {
            writeln!(
                output,
                "\treturn cast flight._cpp._fn.HostHeadless.{name}({args});"
            )
            .unwrap();
        }
        writeln!(output, "#end\n}}\n").unwrap();
    }
    writeln!(
        output,
        "#else\n#error \"flight.HostHeadless is available only for native host builds.\"\n#end"
    )
    .unwrap();
    return output;
}

fn remove_if_present(path: &Path) {
    if path.exists() {
        fs::remove_file(path).unwrap();
    }
}

fn remove_headless_files(out_dir: &Path) {
    let flight_dir = out_dir.join("flight");
    remove_if_present(&flight_dir.join("HostHeadless.hx"));
    for (name, _) in HEADLESS_OPAQUE_TYPES {
        remove_if_present(&flight_dir.join(format!("{name}.hx")));
        remove_if_present(&flight_dir.join("_hl").join(format!("{name}.hx")));
        remove_if_present(&flight_dir.join("_cpp").join(format!("{name}.hx")));
    }
    for (name, _) in HEADLESS_ENUMS {
        remove_if_present(&flight_dir.join(format!("{name}.hx")));
    }
    remove_if_present(&flight_dir.join("_hl/_fn/HostHeadless.hx"));
    remove_if_present(&flight_dir.join("_cpp/_fn/HostHeadless.hx"));
}

pub fn generate(out_dir: &Path, surface: Option<&FfiSurface>, emit_hl: bool, emit_cpp: bool) {
    let Some(section) = surface.and_then(|surface| surface.host_sections.get(HEADLESS_GUARD))
    else {
        remove_headless_files(out_dir);
        return;
    };
    let functions = headless_functions();
    validate_headless_section(section, &functions);
    let flight_dir = out_dir.join("flight");
    fs::create_dir_all(&flight_dir).unwrap();
    if emit_hl {
        let dir = flight_dir.join("_hl");
        fs::create_dir_all(dir.join("_fn")).unwrap();
        write_if_changed(
            &dir.join("_fn/HostHeadless.hx"),
            &emit_backend_module(Backend::Hl, &functions),
        );
        for (name, borrowed) in HEADLESS_OPAQUE_TYPES {
            write_if_changed(
                &dir.join(format!("{name}.hx")),
                &emit_backend_opaque_type(Backend::Hl, name, *borrowed),
            );
        }
    }
    if emit_cpp {
        let dir = flight_dir.join("_cpp");
        fs::create_dir_all(dir.join("_fn")).unwrap();
        write_if_changed(
            &dir.join("_fn/HostHeadless.hx"),
            &emit_backend_module(Backend::Cpp, &functions),
        );
        for (name, borrowed) in HEADLESS_OPAQUE_TYPES {
            write_if_changed(
                &dir.join(format!("{name}.hx")),
                &emit_backend_opaque_type(Backend::Cpp, name, *borrowed),
            );
        }
    }
    write_if_changed(
        &flight_dir.join("HostHeadless.hx"),
        &emit_public_module(&functions),
    );
    for (name, _) in HEADLESS_OPAQUE_TYPES {
        write_if_changed(
            &flight_dir.join(format!("{name}.hx")),
            &emit_type_dispatch(name),
        );
    }
    for (name, values) in HEADLESS_ENUMS {
        write_if_changed(
            &flight_dir.join(format!("{name}.hx")),
            &emit_enum(name, values),
        );
    }
    eprintln!(
        "wrote {} {HEADLESS_GUARD} Haxe externs and {} typed carriers",
        functions.len(),
        HEADLESS_OPAQUE_TYPES.len()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrowed_carriers_have_no_release_surface_and_strings_are_copied_then_freed() {
        for backend in [Backend::Hl, Backend::Cpp] {
            let module = emit_backend_module(backend, &headless_functions());
            assert!(module.contains("__takeOwnedString"), "{module}");
            assert!(module.contains("App.freeString(value)"), "{module}");
            for (name, borrowed) in HEADLESS_OPAQUE_TYPES {
                let ty = emit_backend_opaque_type(backend, name, *borrowed);
                assert!(!ty.contains("function free"), "{ty}");
                assert!(!ty.contains("function destroy"), "{ty}");
                if *borrowed {
                    assert!(ty.contains("Borrowed from a live HeadlessHost"), "{ty}");
                    assert!(ty.contains(" to "), "{ty}");
                }
            }
        }
    }

    #[test]
    fn headless_profile_covers_the_generated_section_without_raw_void_carriers() {
        let functions = headless_functions();
        assert_eq!(functions.len(), 33);
        let hl = emit_backend_module(Backend::Hl, &functions);
        let cpp = emit_backend_module(Backend::Cpp, &functions);
        for output in [&hl, &cpp] {
            assert!(output.contains("flight_create_headless_host"), "{output}");
            assert!(output.contains("HeadlessHostRenderTarget"), "{output}");
            assert!(output.contains("HeadlessHostWgpuDevice"), "{output}");
        }
        assert!(!hl.contains("target:hl.Bytes"), "{hl}");
        assert!(!cpp.contains("target:cpp.Star<cpp.Void>"), "{cpp}");
    }
}
