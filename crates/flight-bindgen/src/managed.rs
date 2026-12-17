//! Native Haxe entry points grouped by the C verb. The C declaration determines the public
//! arity on both targets. Only the private extern knows about HashLink's packed float lanes.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

use crate::ffi_surface::{CallbackSignatures, FfiSignature, FfiSurface, hl_param_c_positions};
use crate::haxe_common::write_if_changed;
use crate::parse::to_pascal_case;
use crate::raw_extern::{RawExtern, plan_raw_externs};
use crate::record_list::EmittedRustFunctions;

const PREFIX: &str = "package flight.nativeapi;\n\n#if (hl || cpp)\n";

#[derive(Default)]
struct Module {
    hl: String,
    cpp: String,
    methods: String,
}

type Handles = BTreeMap<String, (String, String)>;

fn group(symbol: &str) -> String {
    let stem = symbol.strip_prefix("flight_").unwrap_or(symbol);
    let verb = stem.split('_').next().unwrap();
    return format!("Native{}", to_pascal_case(verb));
}

// A Rust pointer erased to void* still identifies a particular SDK record. Ignore address
// mutability, but retain the element of a vector and the identity of a reference's payload.
fn handle_name(c: &str, rust: Option<&str>) -> String {
    if matches!(c, "void *" | "const void *") {
        if let Some(rust) = rust {
            let compact: String = rust.split_whitespace().collect();
            let ty = compact
                .strip_prefix("*mut")
                .or_else(|| compact.strip_prefix("*const"));
            if let Some(ty) = ty {
                let ty = ty.replace("flight_sdk::", "").replace("std::ffi::", "");
                if ty != "c_void"
                    && ty.bytes().all(|b| {
                        b.is_ascii_alphanumeric() || matches!(b, b'_' | b'<' | b'>' | b':')
                    })
                {
                    return format!(
                        "Handle{}",
                        ty.replace("::", "_").replace('<', "Of").replace('>', "")
                    );
                }
            }
        }
        return "HandleOpaque".into();
    }
    if c == "fn *" {
        return "HandleCallback".into();
    }
    let stem = c
        .trim_start_matches("const ")
        .strip_suffix(" *")
        .unwrap_or(c);
    return format!(
        "Handle{}{}",
        to_pascal_case(&stem.replace(" *", "Ptr").replace(' ', "_")),
        if c.starts_with("const ") && !stem.starts_with("Flight") {
            "Const"
        } else {
            ""
        }
    );
}

fn declaration(ext: &RawExtern, hl: bool) -> String {
    let attr = if hl {
        "hlNative(\"flight\", "
    } else {
        "native("
    };
    let params = ext
        .params
        .iter()
        .enumerate()
        .map(|(i, ty)| format!("a{i}:{ty}"))
        .collect::<Vec<_>>()
        .join(", ");
    return format!(
        "\t@:{attr}\"{}\")\n\tpublic static function {}({params}):{};\n",
        ext.symbol, ext.name, ext.ret
    );
}

fn handle(handles: &mut Handles, c: &str, rust: Option<&str>, hl: &str, cpp: &str) -> String {
    let name = handle_name(c, rust);
    // A single family may be returned mutable and subsequently borrowed as const.
    let entry = handles
        .entry(name.clone())
        .or_insert_with(|| (hl.into(), cpp.into()));
    if cpp.starts_with("cpp.Star<") && entry.1.starts_with("cpp.ConstStar<") {
        entry.1 = cpp.into();
    }
    return format!("flight.nativeapi.Handles.{name}");
}

fn emit_method(
    c: &FfiSignature,
    h: &FfiSignature,
    hl: &RawExtern,
    cpp: &RawExtern,
    rust: &EmittedRustFunctions,
    handles: &mut Handles,
) -> String {
    let emitted = rust
        .get(&cpp.symbol)
        .and_then(|v| v.first())
        .filter(|f| f.params.len() == c.params.len());
    let positions = hl_param_c_positions(c, h).unwrap();
    let mut params = Vec::new();
    let mut cpp_args = Vec::new();
    let mut hl_args = Vec::new();
    let mut hl_pre = String::new();
    let mut cpp_pre = String::new();
    let mut after = String::new();
    let mut packed = Vec::new();
    for (i, ty) in c.params.iter().enumerate() {
        let arg = format!("a{i}");
        let ct = &cpp.params[i];
        let pos = positions.iter().position(|p| *p == Some(i));
        let Some(pos) = pos else {
            if packed.is_empty() {
                hl_args.push("lanes".to_string());
            }
            packed.push(arg.clone());
            params.push(format!("{arg}:{ct}"));
            cpp_args.push(arg);
            continue;
        };
        let ht = &hl.params[pos];
        let public =
            if let Some(inner) = ht.strip_prefix("hl.Ref<").and_then(|s| s.strip_suffix('>')) {
                let public = if inner.starts_with("hl.UI") {
                    "Int"
                } else {
                    inner
                };
                let storage = ct
                    .strip_prefix("cpp.RawPointer<")
                    .and_then(|s| s.strip_suffix('>'))
                    .unwrap();
                writeln!(hl_pre, "\t\tvar v{i}:{inner} = cast {arg}.value;").unwrap();
                writeln!(cpp_pre, "\t\tvar v{i}:{storage} = cast {arg}.value;").unwrap();
                writeln!(after, "\t\t{arg}.value = cast v{i};").unwrap();
                hl_args.push(format!("hl.Ref.make(v{i})"));
                cpp_args.push(format!("cpp.RawPointer.addressOf(v{i})"));
                format!("flight.nativeapi.Handles.Out<{public}>")
            } else if ty == "const char *" {
                hl_args.push(format!(
                    "({arg} == null ? null : @:privateAccess {arg}.toUtf8())"
                ));
                cpp_args.push(format!("(cast {arg} : cpp.ConstCharStar)"));
                "String".to_string()
            } else if ty.ends_with('*') {
                let name = if ty == "fn *" {
                    let name = format!("Callback{}Arg{i}", to_pascal_case(&cpp.name));
                    handles.insert(name.clone(), (ht.clone(), ct.clone()));
                    format!("flight.nativeapi.Handles.{name}")
                } else {
                    handle(handles, ty, emitted.map(|f| f.params[i].as_str()), ht, ct)
                };
                let raw = format!("({arg} == null ? null : {arg}.raw)");
                hl_args.push(raw.clone());
                cpp_args.push(raw);
                name
            } else {
                hl_args.push(arg.clone());
                cpp_args.push(arg.clone());
                ct.clone()
            };
        params.push(format!("{arg}:{public}"));
    }
    if !packed.is_empty() {
        writeln!(
            hl_pre,
            "\t\tvar lanes = new hl.NativeArray<Float>({});",
            packed.len()
        )
        .unwrap();
        for (i, arg) in packed.iter().enumerate() {
            writeln!(hl_pre, "\t\tlanes[{i}] = {arg};").unwrap();
        }
    }
    let pointer = c.ret.ends_with('*');
    let ret = if pointer {
        handle(
            handles,
            &c.ret,
            emitted.map(|f| f.ret.as_str()),
            &hl.ret,
            &cpp.ret,
        )
    } else {
        cpp.ret.clone()
    };
    let bind = if ret == "Void" { "" } else { "var result = " };
    let mut out = format!(
        "\tpublic static inline function {}({}):{ret} {{\n",
        cpp.name,
        params.join(", ")
    );
    for (guard, pre, args) in [("#if hl", hl_pre, hl_args), ("#else", cpp_pre, cpp_args)] {
        writeln!(
            out,
            "\t\t{guard}\n{pre}\t\t{bind}Bindings.{}({});",
            cpp.name,
            args.join(", ")
        )
        .unwrap();
    }
    writeln!(out, "\t\t#end").unwrap();
    out.push_str(&after);
    if pointer {
        writeln!(
            out,
            "\t\treturn result == null ? null : {ret}.fromRaw(result);"
        )
        .unwrap();
    } else if ret != "Void" {
        writeln!(out, "\t\treturn result;").unwrap();
    }
    out.push_str("\t}\n");
    return out;
}

// Preserve the types of canonical shared references even when both the Rust and C
// declarations use void pointers. The FFI generator already resolves argument casts
// for its reachability graph. Return allocations carry an explicit ownership claim.
pub fn resolve_erased_handles(rust: &mut EmittedRustFunctions, parameters: &str) {
    for line in parameters.lines() {
        let mut fields = line.splitn(3, '\t');
        let name = fields.next().unwrap();
        let index: usize = fields.next().unwrap().parse().unwrap();
        let ty = fields.next().unwrap();
        for function in rust.get_mut(name).into_iter().flatten() {
            if let Some(param) = function.params.get_mut(index)
                && param.ends_with("::c_void")
            {
                *param = format!("*const {ty}");
            }
        }
    }
    for function in rust.values_mut().flatten() {
        if function.ret.ends_with("::c_void")
            && let Some(claim) = function.ownership.iter().find(|c| c.kind == "owned-return")
            && let Some((_, ty)) = claim.scope.split_once('|')
        {
            function.ret = format!("*mut {ty}");
        }
    }
}

pub fn generate(
    out: &Path,
    surface: &FfiSurface,
    rust: &EmittedRustFunctions,
    callbacks: &CallbackSignatures,
) {
    let plan =
        |backend| plan_raw_externs(surface, backend, &BTreeSet::new(), &[], &BTreeMap::new());
    let hl = plan("_hl");
    let mut cpp = plan("_cpp");
    crate::raw_extern::bind_cpp_callbacks(&mut cpp, callbacks);
    assert!(hl.errors.is_empty(), "{:?}", hl.errors);
    assert!(cpp.errors.is_empty(), "{:?}", cpp.errors);
    assert_eq!(cpp.externs.len(), surface.c.len());
    assert_eq!(hl.externs.len(), cpp.externs.len());
    let mut modules = BTreeMap::<String, Module>::new();
    let mut handles = Handles::new();
    for (cpp, hl) in cpp.externs.iter().zip(&hl.externs) {
        assert_eq!(cpp.symbol, hl.symbol);
        let module = modules.entry(group(&cpp.symbol)).or_default();
        module.hl.push_str(&declaration(hl, true));
        module.cpp.push_str(&declaration(cpp, false));
        module.methods.push_str(&emit_method(
            &surface.c[&cpp.symbol],
            &surface.hl[&cpp.symbol],
            hl,
            cpp,
            rust,
            &mut handles,
        ));
    }
    let dir = out.join("flight/nativeapi");
    std::fs::create_dir_all(&dir).unwrap();
    let mut types = format!(
        "{PREFIX}\nclass Out<T> {{\n\tpublic var value:T;\n\tpublic inline function new(value:T) this.value = value;\n}}\n"
    );
    for (name, (hl, cpp)) in handles {
        // hxcpp emits a reflective constructor which receives Dynamic arguments.
        // Keep pointers out of that constructor, even for a handle used only in an array.
        writeln!(
            types,
            "\n@:unreflective\nclass {name} {{\n\tprivate inline function new() {{}}"
        )
        .unwrap();
        for (guard, ty) in [("#if hl", hl), ("#else", cpp)] {
            writeln!(types, "\t{guard}\n\t@:noCompletion public var raw(default, null):{ty};\n\tpublic static inline function fromRaw(value:{ty}):{name} {{\n\t\tvar handle = new {name}();\n\t\thandle.raw = value;\n\t\treturn handle;\n\t}}").unwrap();
        }
        types.push_str("\t#end\n");
        if name == "HandleChar" {
            types.push_str(
                r#"	/** Copy the UTF-8 text. The original pointer keeps its C ownership contract. */
	public inline function readUtf8():String {
		#if hl
		return @:privateAccess String.fromUTF8(raw);
		#else
		var text:cpp.ConstCharStar = untyped __cpp__("{0}", raw);
		return text;
		#end
	}
"#,
            );
        }
        types.push_str("}\n");
    }
    types.push_str("#end\n");
    write_if_changed(&dir.join("Handles.hx"), &types);
    // Remove modules belonging to a previously enabled feature in a reused output tree.
    for entry in std::fs::read_dir(&dir).unwrap().flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "hx")
            && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
            && stem.starts_with("Native")
            && !modules.contains_key(stem)
            && std::fs::read_to_string(&path).unwrap().starts_with(PREFIX)
        {
            std::fs::remove_file(path).unwrap();
        }
    }
    for (name, module) in modules {
        let source = format!(
            "{PREFIX}\nprivate extern class Bindings {{\n\t#if hl\n{}\t#else\n{}\t#end\n}}\n\nclass {name} {{\n{}}}\n#end\n",
            module.hl, module.cpp, module.methods
        );
        write_if_changed(&dir.join(format!("{name}.hx")), &source);
    }
}
