use super::*;
use crate::c_layout::HeaderTypes;
use serde_json::Value;

fn source<'a>(files: &'a mut BTreeMap<String, String>, section: &Option<String>) -> &'a mut String {
    let key = section.as_deref().unwrap_or_default();
    files.entry(key.into()).or_insert_with(|| {
        format!(
            "{}package raw\nimport \"unsafe\"\nvar _ unsafe.Pointer\n",
            guarded(key)
        )
    })
}

fn size(layout: &Value, key: &str) -> u64 {
    layout[key]
        .as_u64()
        .unwrap_or_else(|| panic!("missing layout entry {key}"))
}
fn signature(ret: &str, params: &[String]) -> String {
    let args = params
        .iter()
        .map(|p| native(p))
        .collect::<Vec<_>>()
        .join(", ");
    format!("func({args}) {}", native(ret))
}

// Let the C compiler choose all offsets. Have the Go compiler reject a module
// generated on a different ABI, including a mismatch in trailing padding.
pub(super) fn emit(options: &BindgenOptions, m: &BindingModel, types: &HeaderTypes) {
    let path = options
        .offsets
        .as_ref()
        .expect("Go needs --offsets from the compiled flight_layout.c probe");
    let layout: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    let mut files = BTreeMap::new();
    let base = source(&mut files, &None);
    writeln!(
        base,
        "var _ [{}]byte = [unsafe.Sizeof(uintptr(0))]byte{{}}",
        size(&layout, "_pointer_size")
    )
    .unwrap();
    for (name, section) in &types.opaque {
        writeln!(
            source(&mut files, section),
            "type Opaque{name} struct{{ _ [0]byte }}"
        )
        .unwrap();
    }
    for (alias, target) in &types.aliases {
        writeln!(
            source(&mut files, &types.opaque[target]),
            "type Opaque{alias} = Opaque{target}"
        )
        .unwrap();
    }
    for (name, record) in &types.records {
        let out = source(&mut files, &record.section);
        let info = &layout[name];
        let mut fields = String::new();
        for (field, t) in &record.fields {
            let field_name = ident(field);
            let ty = if let Some(cb) = get_callback_signature(t) {
                writeln!(
                    out,
                    "type {name}{field_name}Func {}",
                    signature(&cb.ret, &cb.params)
                )
                .unwrap();
                "unsafe.Pointer"
            } else if t == "uintptr_t" {
                "uintptr"
            } else {
                native(abi(t))
            };
            writeln!(fields, "{field_name} {ty}").unwrap();
            writeln!(
                out,
                "var _ [{}]byte = [unsafe.Offsetof({name}{{}}.{field_name})]byte{{}}",
                size(info, field)
            )
            .unwrap();
        }
        writeln!(out,"type {name} struct {{\n{fields}}}\nvar _ [{}]byte = [unsafe.Sizeof({name}{{}})]byte{{}}",size(info,"_size")).unwrap();
    }
    for ((symbol, position), cb) in get_callback_signatures(m) {
        writeln!(
            source(&mut files, &m.functions[&symbol].section),
            "type {}Arg{position}Func {}",
            ident(&symbol),
            signature(&cb.ret, &cb.params)
        )
        .unwrap();
    }
    for (key, text) in files {
        save(
            &options.out_dir.join("raw"),
            &format!("types{key}.go"),
            &text,
        );
    }
}
