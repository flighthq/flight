mod layout;
mod typed;
use crate::{binding_model::*, cli::BindgenOptions, ffi_surface::parse_ffi_header};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    fs,
    path::Path,
};

fn ident(name: &str) -> String {
    let mut out = String::new();
    for word in name
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        let mut chars = word.chars();
        let c = chars.next().unwrap();
        if c.is_ascii_digit() {
            out.push(if out.is_empty() { 'N' } else { '_' });
        }
        out.push(c.to_ascii_uppercase());
        out.push_str(chars.as_str());
    }
    out
}
fn scalar(s: Scalar) -> &'static str {
    use Scalar::*;
    match s {
        Bool => "bool",
        I8 => "int8",
        U8 => "uint8",
        I16 => "int16",
        U16 => "uint16",
        I32 => "int32",
        U32 => "uint32",
        I64 => "int64",
        U64 => "uint64",
        Usize => "uintptr",
        F32 => "float32",
        F64 => "float64",
    }
}
fn abi(t: &str) -> &str {
    if t.contains('*') {
        "void *"
    } else {
        assert!(
            t == "void" || get_scalar(t).is_some(),
            "unknown ABI type {t}"
        );
        t
    }
}
fn native(t: &str) -> &'static str {
    if t == "void" {
        ""
    } else {
        get_scalar(t).map_or("unsafe.Pointer", scalar)
    }
}
fn cast(t: &str, v: &str, to_c: bool) -> String {
    if let Some(s) = get_scalar(t) {
        if to_c {
            format!("C.{t}({v})")
        } else {
            format!("{}({v})", scalar(s))
        }
    } else {
        v.into()
    }
}
fn guarded(section: &str) -> String {
    if section.is_empty() {
        String::new()
    } else {
        format!("//go:build {section}\n\n")
    }
}
fn save(dir: &Path, name: &str, content: &str) {
    fs::write(dir.join(name), content).unwrap();
}
fn params(f: &ModelFunction) -> impl Iterator<Item = &str> {
    f.values
        .iter()
        .flat_map(|v| v.c_params.iter().map(|(_, t)| t.as_str()))
}
pub fn generate(options: &BindgenOptions, model: &BindingModel, header: &str) {
    assert!(!model.enums.is_empty(), "Go needs --enums");
    let errors = verify_binding_model_against_header(model, header);
    assert!(errors.is_empty(), "{errors:?}");
    let symbols = parse_ffi_header(header);
    for name in symbols.keys() {
        assert!(
            model.functions.contains_key(name),
            "unbound C function {name}"
        );
    }
    let dir = &options.out_dir;
    let raw = dir.join("raw");
    fs::create_dir_all(&raw).unwrap();
    let module = &options.module_path;
    assert!(
        module
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"./_-~".contains(&b))
            && !module.is_empty(),
        "invalid Go module path"
    );
    save(dir, "go.mod", &format!("module {module}\n\ngo 1.23\n"));
    save(&raw, "flight_ffi.h", header);
    save(dir, "README.md", include_str!("go/README.md"));
    let mut groups = BTreeMap::new();
    let mut names = BTreeSet::new();
    let mut files = BTreeMap::new();
    for (name, f) in &model.functions {
        assert!(
            names.insert(ident(name)),
            "duplicate Go function {}",
            ident(name)
        );
        let section = f.section.as_deref().unwrap_or_default();
        files.entry(section).or_insert_with(|| {
            format!(
                "{}package raw\nimport \"unsafe\"\nvar _ unsafe.Pointer\n",
                guarded(section)
            )
        });
        groups
            .entry((abi(&f.c_ret), params(f).map(abi).collect::<Vec<_>>()))
            .or_insert_with(Vec::new)
            .push((name, f, section));
    }
    let mut c =
        String::from("#include \"flight_ffi.h\"\n#include <stdlib.h>\n#include \"bridge.h\"\n");
    let mut h = String::from("#include <stdint.h>\n#include <stddef.h>\n#include <stdbool.h>\n");
    let mut go = String::from("package raw\n/*\n#cgo CFLAGS: -O0\n#cgo LDFLAGS: -lflight_ffi\n");
    for section in files.keys().filter(|k| !k.is_empty()) {
        writeln!(go, "#cgo {section} CFLAGS: -D{section}").unwrap();
    }
    go.push_str("#include \"bridge.h\"\n*/\nimport \"C\"\nimport \"unsafe\"\n");
    // Share the expensive cgo transition stub across every identical ABI signature.
    // The C compiler still checks each call against the original header.
    for (id, ((r, p), functions)) in groups.into_iter().enumerate() {
        let mut decl = format!("{r} fg{id}(uint32_t op");
        let mut args = String::new();
        let mut gargs = String::new();
        let mut cargs = String::new();
        for (i, t) in p.iter().enumerate() {
            write!(decl, ", {t} a{i}").unwrap();
            write!(args, ", a{i} {}", native(t)).unwrap();
            write!(gargs, ", a{i}").unwrap();
            write!(cargs, ", {}", cast(t, &format!("a{i}"), true)).unwrap();
        }
        decl.push(')');
        writeln!(h, "{decl};").unwrap();
        writeln!(c, "{decl} {{ switch(op) {{").unwrap();
        let ret = if r == "void" { "" } else { "return " };
        let result = native(r);
        let call = cast(r, &format!("C.fg{id}(C.uint32_t(op){cargs})"), false);
        writeln!(
            go,
            "func call{id}(op uint32{args}) {result} {{ {ret}{call} }}"
        )
        .unwrap();
        for (op, (name, f, section)) in functions.into_iter().enumerate() {
            if !section.is_empty() {
                writeln!(c, "#ifdef {section}").unwrap();
            }
            let values = params(f)
                .enumerate()
                .map(|(i, t)| format!("({t})a{i}"))
                .collect::<Vec<_>>()
                .join(", ");
            let end = if r == "void" { " return;" } else { "" };
            let convert = if r == "void *" { "(void *)" } else { "" };
            writeln!(c, "case {op}: {ret}{convert}{name}({values});{end}").unwrap();
            if !section.is_empty() {
                c.push_str("#endif\n");
            }
            writeln!(
                files.get_mut(section).unwrap(),
                "func {}({}) {result} {{ {ret}call{id}({op}{gargs}) }}",
                ident(name),
                args.trim_start_matches(", ")
            )
            .unwrap();
        }
        c.push_str("default: abort(); } }\n");
    }
    save(&raw, "bridge.h", &h);
    save(&raw, "bridge.c", &c);
    save(&raw, "bridge.go", &go);
    save(
        dir,
        "guards.txt",
        &files
            .keys()
            .copied()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(","),
    );
    for (section, src) in files {
        save(&raw, &format!("api{section}.go"), &src);
    }
    let types = crate::c_layout::parse(header);
    layout::emit(options, model, &types);
    typed::generate(dir, module, model, &types);
    eprintln!("Go: {} C functions, 0 missing", names.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exported_names_keep_numeric_boundaries() {
        assert_eq!(ident("shape_3d"), "Shape_3d");
        assert_eq!(ident("shape3d"), "Shape3d");
        assert_eq!(ident("Ref<NodeSignals>"), "RefNodeSignals");
    }
    #[test]
    fn sharing_stubs_erases_pointer_types_only() {
        assert_eq!(abi("const char * const *"), "void *");
        assert_eq!(abi("void (*)(void *, bool)"), "void *");
        assert_ne!(abi("uint64_t"), abi("uint32_t"));
        assert_eq!(native("size_t"), "uintptr");
    }
}
