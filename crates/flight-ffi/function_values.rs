// Function values: a public SDK function whose signature is exactly that of a public callable
// alias (`pub type WgpuEffectRunner = fn(..)`, `pub type LottieLayerHandler = Arc<dyn Fn(..)>`) is,
// in the TypeScript root lane, a value a caller passes to a registration (`registerWgpuEffect(state,
// kind, wgpuBevelEffectRunner)`). Its C counterpart is that value: `flight_<name>()` returns a fresh
// owned box of the alias, released by the alias's generated free and accepted by every generated
// function that takes the alias. The match is derived from the two signatures, never declared, and
// the generated binding `let value: Alias = <function>` makes the compiler prove it.

use std::collections::BTreeMap;

use quote::ToTokens;

/// Handles C sees as a distinct opaque struct rather than `void *`: callable aliases, so a GL
/// runner, a resolver or a velocity writer cannot be passed (or freed) as a WGPU effect runner, and
/// a record beside its shared handle, so a node's interaction-state cell cannot be passed where the
/// owned record is expected or freed by the other's free. Only the C type changes: the Rust carrier
/// is the same pointer.
pub const TYPED_C_HANDLES: &[(&str, &str)] = &[
    (
        "DragonBonesSectionHandler",
        "FlightDragonBonesSectionHandler",
    ),
    (
        "DragonBonesTimelineHandler",
        "FlightDragonBonesTimelineHandler",
    ),
    ("GlShapeRasterizer", "FlightGlShapeRasterizer"),
    ("GlVelocityWriter", "FlightGlVelocityWriter"),
    ("LayoutResolver", "FlightLayoutResolver"),
    ("NodeInteractionState", "FlightNodeInteractionState"),
    ("NodeInteractionStateRef", "FlightNodeInteractionStateRef"),
    ("SpineJsonSectionHandler", "FlightSpineJsonSectionHandler"),
    ("SpineJsonTimelineHandler", "FlightSpineJsonTimelineHandler"),
    ("WgpuEffectResolver", "FlightWgpuEffectResolver"),
    ("WgpuEffectRunner", "FlightWgpuEffectRunner"),
    ("WgpuShapeRasterizer", "FlightWgpuShapeRasterizer"),
    ("WgpuVelocityWriter", "FlightWgpuVelocityWriter"),
];

/// The format registries C holds as `KindMap<Entry>` handles, each its own opaque C struct, so a
/// tileset registry cannot be passed where a tilemap registry is expected.
pub const TYPED_C_REGISTRIES: &[(&str, &str)] = &[
    ("TilemapFormatEntry", "FlightTilemapRegistry"),
    ("TilesetFormatEntry", "FlightTilesetRegistry"),
];

/// The C struct a `KindMap<entry>` registry crosses as, when it has one.
pub fn get_typed_c_registry(entry: &str) -> Option<&'static str> {
    return TYPED_C_REGISTRIES
        .iter()
        .find(|(rust, _)| return *rust == entry)
        .map(|(_, c)| return *c);
}

/// The C struct a callable alias's box crosses as, when it has one.
pub fn get_typed_c_handle(alias: &str) -> Option<&'static str> {
    return TYPED_C_HANDLES
        .iter()
        .find(|(rust, _)| return *rust == alias)
        .map(|(_, c)| return *c);
}

/// How the alias holds a function: a bare `fn` pointer, or a shared `Arc<dyn Fn(..)>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AliasKind {
    FnPointer,
    SharedFn,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionValueAlias {
    pub name: String,
    pub kind: AliasKind,
}

/// Records every public non-generic callable alias in `file` under its canonical signature.
pub fn collect_function_value_aliases(
    file: &syn::File,
    out: &mut BTreeMap<String, Vec<FunctionValueAlias>>,
) {
    for item in &file.items {
        let syn::Item::Type(alias) = item else {
            continue;
        };
        if !matches!(alias.vis, syn::Visibility::Public(_)) || !alias.generics.params.is_empty() {
            continue;
        }
        let Some((kind, inputs, output)) = get_callable_shape(&alias.ty) else {
            continue;
        };
        let inputs: Vec<String> = inputs
            .iter()
            .map(|ty| return ty.to_token_stream().to_string())
            .collect();
        let output = output.map(|ty| return ty.to_token_stream().to_string());
        let signature = get_canonical_signature(&inputs, output.as_deref());
        let entry = out.entry(signature).or_default();
        let found = FunctionValueAlias {
            name: alias.ident.to_string(),
            kind,
        };
        if !entry.contains(&found) {
            entry.push(found);
        }
    }
}

/// The one alias whose canonical signature equals `params -> ret`. Two aliases with the same
/// signature make the value ambiguous, so neither is chosen.
pub fn find_function_value_alias<'a>(
    aliases: &'a BTreeMap<String, Vec<FunctionValueAlias>>,
    params: &[String],
    ret: Option<&str>,
) -> Option<&'a FunctionValueAlias> {
    let found = aliases.get(&get_canonical_signature(params, ret))?;
    return (found.len() == 1).then(|| return &found[0]);
}

/// `(T1,T2)->R` with whitespace, lifetimes, empty generic lists and path qualifiers removed, so a
/// function's spelling and an alias's spelling of the same signature compare equal.
pub fn get_canonical_signature(params: &[String], ret: Option<&str>) -> String {
    let params: Vec<String> = params
        .iter()
        .map(|param| return canonicalize_type(param))
        .collect();
    let ret = ret
        .map(canonicalize_type)
        .filter(|ret| return !ret.is_empty() && ret != "()");
    return match ret {
        Some(ret) => format!("({})->{ret}", params.join(",")),
        None => format!("({})", params.join(",")),
    };
}

/// The value binding for `path` as `alias`: the function item itself, or an `Arc` of it.
pub fn get_function_value_expression(alias: &FunctionValueAlias, path: &str) -> String {
    return match alias.kind {
        AliasKind::FnPointer => path.to_string(),
        AliasKind::SharedFn => format!("std::sync::Arc::new({path})"),
    };
}

fn canonicalize_type(ty: &str) -> String {
    // Paths go first, while whitespace still separates `&mut` from the path it qualifies.
    let unqualified = strip_paths(&ty.replace(" ::", "::").replace(":: ", "::"));
    let compact: String = unqualified
        .chars()
        .filter(|c| return !c.is_whitespace())
        .collect();
    let mut out = String::new();
    let mut chars = compact.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\'' {
            while chars
                .peek()
                .is_some_and(|next| return next.is_alphanumeric() || *next == '_')
            {
                chars.next();
            }
            continue;
        }
        out.push(c);
    }
    loop {
        let before = out.len();
        out = out.replace("<,", "<").replace(",>", ">").replace(",,", ",");
        out = out.replace("<>", "");
        if out.len() == before {
            break;
        }
    }
    return out;
}

fn get_callable_shape(ty: &syn::Type) -> Option<(AliasKind, Vec<syn::Type>, Option<syn::Type>)> {
    if let syn::Type::BareFn(bare) = ty {
        if bare.variadic.is_some() || bare.abi.is_some() || bare.unsafety.is_some() {
            return None;
        }
        let inputs = bare
            .inputs
            .iter()
            .map(|arg| return arg.ty.clone())
            .collect();
        return Some((AliasKind::FnPointer, inputs, get_return_type(&bare.output)));
    }
    let syn::Type::Path(path) = ty else {
        return None;
    };
    let last = path.path.segments.last()?;
    if last.ident != "Arc" {
        return None;
    }
    let syn::PathArguments::AngleBracketed(arguments) = &last.arguments else {
        return None;
    };
    let [syn::GenericArgument::Type(syn::Type::TraitObject(object))] =
        &arguments.args.iter().collect::<Vec<_>>()[..]
    else {
        return None;
    };
    for bound in &object.bounds {
        let syn::TypeParamBound::Trait(bound) = bound else {
            continue;
        };
        let Some(segment) = bound.path.segments.last() else {
            continue;
        };
        if segment.ident != "Fn" {
            continue;
        }
        let syn::PathArguments::Parenthesized(arguments) = &segment.arguments else {
            return None;
        };
        let inputs = arguments.inputs.iter().cloned().collect();
        return Some((
            AliasKind::SharedFn,
            inputs,
            get_return_type(&arguments.output),
        ));
    }
    return None;
}

fn get_return_type(output: &syn::ReturnType) -> Option<syn::Type> {
    return match output {
        syn::ReturnType::Default => None,
        syn::ReturnType::Type(_, ty) => Some((**ty).clone()),
    };
}

// `flight_render::WgpuEffectContext` and `WgpuEffectContext` name the same type here: every SDK
// type is re-exported once by name, and the two spellings meet only through this comparison.
fn strip_paths(ty: &str) -> String {
    let mut out = String::new();
    let mut segment = String::new();
    let mut chars = ty.chars().peekable();
    while let Some(c) = chars.next() {
        if c == ':' && chars.peek() == Some(&':') {
            chars.next();
            segment.clear();
            continue;
        }
        if c.is_alphanumeric() || c == '_' {
            segment.push(c);
            continue;
        }
        out.push_str(&segment);
        segment.clear();
        out.push(c);
    }
    out.push_str(&segment);
    return out;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aliases(source: &str) -> BTreeMap<String, Vec<FunctionValueAlias>> {
        let mut out = BTreeMap::new();
        collect_function_value_aliases(&syn::parse_file(source).unwrap(), &mut out);
        return out;
    }

    #[test]
    fn function_values_match_fn_pointer_and_shared_aliases_by_signature() {
        let found = aliases(
            "pub type Runner = fn(&mut Context<'_>, &dyn Effect);\n\
             pub type Handler = Arc<dyn for<'a, 'b> Fn(&mut Item<'a, 'b>) -> Option<NodeRef> + Send + Sync>;\n\
             type Private = fn(&mut Context<'_>);\n\
             pub type Generic<T> = fn(T);",
        );
        let runner = find_function_value_alias(
            &found,
            &[
                "&mut flight_render::Context<'_>".into(),
                "& dyn Effect".into(),
            ],
            None,
        )
        .unwrap();
        assert_eq!(
            (runner.name.as_str(), runner.kind),
            ("Runner", AliasKind::FnPointer)
        );
        let handler = find_function_value_alias(
            &found,
            &["&mut Item<'_, '_>".into()],
            Some("Option<NodeRef>"),
        )
        .unwrap();
        assert_eq!(
            (handler.name.as_str(), handler.kind),
            ("Handler", AliasKind::SharedFn)
        );
        assert!(find_function_value_alias(&found, &["&mut Context<'_>".into()], None).is_none());
        assert!(find_function_value_alias(&found, &["&mut Item<'_, '_>".into()], None).is_none());
    }

    #[test]
    fn function_values_refuse_ambiguous_signatures() {
        let found = aliases("pub type A = fn(&mut Context);\npub type B = fn(&mut Context);");
        assert!(find_function_value_alias(&found, &["&mut Context".into()], None).is_none());
    }
}
