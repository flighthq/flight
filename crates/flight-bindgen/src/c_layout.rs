//! Header records are distinct from the Rust scalar fields in flight-offsets.
//! Let the consumer's C compiler measure the records, including callback slots.
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

#[derive(Default)]
pub struct HeaderTypes {
    pub records: BTreeMap<String, Record>,
    pub opaque: BTreeMap<String, Option<String>>,
    pub aliases: BTreeMap<String, String>,
}

pub struct Record {
    pub section: Option<String>,
    pub fields: Vec<(String, String)>,
}

pub fn parse(header: &str) -> HeaderTypes {
    let mut types = HeaderTypes::default();
    let mut section = None;
    let mut lines = header.lines().map(str::trim);
    while let Some(line) = lines.next() {
        if let Some(guard) = line.strip_prefix("#ifdef ") {
            section = Some(guard.to_owned());
        } else if line.starts_with("#endif") {
            section = None;
        }
        let Some(decl) = line.strip_prefix("typedef ") else {
            continue;
        };
        let Some(rest) = decl.strip_prefix("struct ") else {
            let (ty, name) = decl
                .trim_end_matches(';')
                .rsplit_once(' ')
                .expect("typedef");
            types.aliases.insert(name.into(), ty.into());
            continue;
        };
        let (name, end) = rest.split_once(' ').expect("struct name");
        if end != "{" {
            assert_eq!(
                end.trim_end_matches(';'),
                name,
                "unsupported declaration {line}"
            );
            types.opaque.insert(name.into(), section.clone());
            continue;
        }
        let mut fields = Vec::new();
        for field in lines.by_ref() {
            if field.starts_with('}') {
                break;
            }
            let Some((decl, _)) = field.split_once(';') else {
                panic!("unsupported field {name}: {field}")
            };
            let (id, ty) = if let Some((ret, suffix)) = decl.split_once("(*") {
                let (id, args) = suffix.split_once(")(").unwrap();
                let params = crate::ffi_surface::split_top_level(args.strip_suffix(')').unwrap())
                    .iter()
                    .map(|param| split_field(param).1)
                    .collect::<Vec<_>>();
                (
                    id.to_string(),
                    format!("{} (*)({})", ret.trim(), params.join(", ")),
                )
            } else {
                split_field(decl)
            };
            fields.push((id, ty));
        }
        types.records.insert(
            name.into(),
            Record {
                section: section.clone(),
                fields,
            },
        );
    }
    types
}

fn split_field(decl: &str) -> (String, String) {
    let index = decl.rfind([' ', '*']).expect("named C field") + 1;
    (
        decl[index..].into(),
        crate::ffi_surface::normalize_c_type(&decl[..index]),
    )
}

pub fn probe(types: &HeaderTypes) -> String {
    let mut out = String::from("#include <stdio.h>\n#include <stddef.h>\n");
    for guard in types
        .records
        .values()
        .filter_map(|r| r.section.as_ref())
        .collect::<BTreeSet<_>>()
    {
        writeln!(out, "#ifndef {guard}\n#define {guard}\n#endif").unwrap();
    }
    out.push_str("#include \"flight_ffi.h\"\nint main(void) {\n");
    out.push_str("  printf(\"{\\\"_pointer_size\\\":%zu\", sizeof(void *));\n");
    for (name, record) in &types.records {
        writeln!(
            out,
            r#"  printf(",\"{name}\":{{\"_size\":%zu", sizeof({name}));"#
        )
        .unwrap();
        for (field, _) in &record.fields {
            writeln!(
                out,
                r#"  printf(",\"{field}\":%zu", offsetof({name}, {field}));"#
            )
            .unwrap();
        }
        out.push_str("  putchar('}');\n");
    }
    out.push_str("  puts(\"}\");\n  return 0;\n}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn measures_named_members_and_preserves_callback_prototypes() {
        let types = parse(
            "#ifdef TEST\ntypedef struct Table {\nvoid *ctx;\nbool (*run)(void *ctx, int32_t value);\n} Table;\n#endif",
        );
        assert_eq!(
            types.records["Table"].fields[1].1,
            "bool (*)(void *, int32_t)"
        );
        let source = probe(&types);
        assert!(source.contains("#define TEST"));
        assert!(source.contains("offsetof(Table, run)"));
        assert!(source.contains("sizeof(Table)"));
    }
}
