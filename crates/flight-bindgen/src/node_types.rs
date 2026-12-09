use std::{collections::BTreeMap, fs, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Node,
    Node2D,
    Node3D,
}

pub fn collect_node_types(crates_dir: &Path, scan_crates: &[&str]) -> BTreeMap<String, NodeKind> {
    fn insert(out: &mut BTreeMap<String, NodeKind>, name: String, kind: NodeKind) {
        match out.insert(name.clone(), kind) {
            Some(previous) if previous != kind => {
                panic!("node type {name} was classified as both {previous:?} and {kind:?}")
            }
            _ => {}
        }
    }

    fn simple_type_name(ty: &syn::Type) -> Option<String> {
        let syn::Type::Path(path) = ty else {
            return None;
        };
        return path
            .path
            .segments
            .last()
            .map(|segment| segment.ident.to_string());
    }

    fn first_macro_type(mac: &syn::Macro) -> Option<String> {
        let tokens = mac.tokens.to_string();
        let name: String = tokens
            .chars()
            .skip_while(|character| character.is_whitespace())
            .take_while(|character| character.is_alphanumeric() || *character == '_')
            .collect();
        return (!name.is_empty()).then_some(name);
    }

    fn visit_items(items: &[syn::Item], out: &mut BTreeMap<String, NodeKind>) {
        for item in items {
            match item {
                syn::Item::Macro(item) => {
                    let Some(name) = item
                        .mac
                        .path
                        .segments
                        .last()
                        .map(|part| part.ident.to_string())
                    else {
                        continue;
                    };
                    let kind = match name.as_str() {
                        "impl_node2d" | "impl_shape_node2d" => Some(NodeKind::Node2D),
                        "impl_node3d" => Some(NodeKind::Node3D),
                        _ => None,
                    };
                    if let Some(kind) = kind
                        && let Some(ty) = first_macro_type(&item.mac)
                    {
                        insert(out, ty, kind);
                    }
                }
                syn::Item::Impl(item) => {
                    let is_node = item
                        .trait_
                        .as_ref()
                        .and_then(|(_, path, _)| path.segments.last())
                        .is_some_and(|segment| segment.ident == "Node");
                    if is_node && let Some(ty) = simple_type_name(&item.self_ty) {
                        out.entry(ty).or_insert(NodeKind::Node);
                    }
                }
                syn::Item::Mod(item) => {
                    if let Some((_, items)) = &item.content {
                        visit_items(items, out);
                    }
                }
                _ => {}
            }
        }
    }

    let mut out = BTreeMap::new();
    for dir_name in scan_crates {
        let src_dir = crates_dir.join(dir_name).join("src");
        let Ok(entries) = fs::read_dir(src_dir) else {
            continue;
        };
        let mut entries: Vec<_> = entries
            .filter_map(Result::ok)
            .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "rs"))
            .collect();
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let content = fs::read_to_string(entry.path()).unwrap();
            if let Ok(file) = syn::parse_file(&content) {
                visit_items(&file.items, &mut out);
            }
        }
    }
    return out;
}
