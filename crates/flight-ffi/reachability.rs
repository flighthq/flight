use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use syn::fold::Fold;
use syn::visit::Visit;
use syn::{Expr, FnArg, Item, ReturnType, Type};

const OWNERSHIP_DOC_PREFIX: &str = "flight-ffi ownership|";
const NULLABLE_PARAM_DOC_PREFIX: &str = "flight-ffi nullable|";
const CALLBACK_LEND_DOC_PREFIX: &str = "flight-ffi callback-lend|";
const HOST_FACTORY_DOC_PREFIX: &str = "flight-ffi host-factory|";
const HOST_CAPABILITY_POLICY: &str = "host_capability";
const HOST_CAPABILITY_REASON: &str =
    "feature-gated native host crates supply borrowed Host*Capability carriers";
const PROVISIONAL_WGPU_HOST_POLICY: &str = "provisional_wgpu_host";
const PROVISIONAL_WGPU_HOST_REASON: &str = "native hosts must supply the borrowed WGPU device, abstract render target and surface carriers";
const PROVISIONAL_WGPU_HOST_CARRIERS: &[&str] = &[
    "*const flight_sdk::SurfaceRef",
    "*const flight_sdk::WgpuDevice",
    "*const flight_sdk::WgpuRenderTarget",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OwnershipKind {
    OwnedReturn,
    OwnedCallback,
    OwnedOutput,
    Borrowed,
}

#[derive(Debug)]
struct Ownership {
    kind: OwnershipKind,
    owned_type: Option<String>,
    // The generated function the doc names as the owned value's release.
    release: Option<String>,
}

#[derive(Debug, Default)]
struct FunctionCarriers {
    // Only unambiguous casts rooted in a particular erased argument identify its type.
    erased: BTreeMap<usize, String>,
    consumes: BTreeSet<String>,
    // Carriers of nullable parameters (Rust `Option` inputs): passing NULL is a valid call, so they
    // never block reachability. Reported separately as optional coverage.
    optional: BTreeSet<String>,
    produces: BTreeSet<String>,
    // A nullable owned return whose generated ABI hands out a freshly boxed value of a typed
    // pointer: (its carrier, the release its ownership doc names). It produces the carrier only once
    // that release is a generated function consuming the same carrier.
    nullable_owned: Option<(String, String)>,
}

#[derive(Debug)]
pub struct Reports {
    pub erased: String,
    pub graph: String,
    pub baseline: String,
}

fn function_doc_values(function: &syn::ItemFn, prefix: &str) -> BTreeSet<String> {
    return function
        .attrs
        .iter()
        .filter_map(|attribute| {
            let syn::Meta::NameValue(meta) = &attribute.meta else {
                return None;
            };
            if !meta.path.is_ident("doc") {
                return None;
            }
            let Expr::Lit(literal) = &meta.value else {
                return None;
            };
            let syn::Lit::Str(value) = &literal.lit else {
                return None;
            };
            return value.value().strip_prefix(prefix).map(str::to_string);
        })
        .collect();
}

fn callback_type(ty: &Type) -> Option<&syn::TypeBareFn> {
    match ty {
        Type::BareFn(callback) => Some(callback),
        Type::Path(path) => {
            let segment = path.path.segments.last()?;
            if segment.ident != "Option" {
                return None;
            }
            let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments else {
                return None;
            };
            if let Some(syn::GenericArgument::Type(Type::BareFn(callback))) = arguments.args.first()
            {
                return Some(callback);
            }
            None
        }
        _ => None,
    }
}

fn function_ownership(
    function: &syn::ItemFn,
    aliases: &BTreeMap<String, String>,
) -> Option<Ownership> {
    function.attrs.iter().find_map(|attribute| {
        if !attribute.path().is_ident("doc") {
            return None;
        }
        let syn::Meta::NameValue(meta) = &attribute.meta else {
            return None;
        };
        let Expr::Lit(literal) = &meta.value else {
            return None;
        };
        let syn::Lit::Str(value) = &literal.lit else {
            return None;
        };
        let value = value.value();
        let fields: Vec<_> = value
            .strip_prefix(OWNERSHIP_DOC_PREFIX)?
            .split('|')
            .collect();
        return match fields.as_slice() {
            ["owned-return", release, owned_type] => Some(Ownership {
                kind: OwnershipKind::OwnedReturn,
                owned_type: Some(canonical_type_with_aliases(owned_type, aliases)),
                release: Some(release.to_string()),
            }),
            ["owned-callback", release, owned_type] => Some(Ownership {
                kind: OwnershipKind::OwnedCallback,
                owned_type: Some(canonical_type_with_aliases(owned_type, aliases)),
                release: Some(release.to_string()),
            }),
            ["owned-output", release, owned_type] => Some(Ownership {
                kind: OwnershipKind::OwnedOutput,
                owned_type: Some(canonical_type_with_aliases(owned_type, aliases)),
                release: Some(release.to_string()),
            }),
            ["borrowed", _] => Some(Ownership {
                kind: OwnershipKind::Borrowed,
                owned_type: None,
                release: None,
            }),
            _ => panic!(
                "malformed ownership metadata on {}: {value}",
                function.sig.ident
            ),
        };
    })
}

fn is_generated_ffi_function(function: &syn::ItemFn) -> bool {
    function.sig.ident.to_string().starts_with("flight_")
        && function
            .sig
            .abi
            .as_ref()
            .and_then(|abi| abi.name.as_ref())
            .is_some_and(|name| name.value() == "C")
}

pub(crate) fn canonical_type(source: &str) -> String {
    canonical_type_with_aliases(source, &BTreeMap::new())
}

pub(crate) fn canonical_type_with_aliases(
    source: &str,
    aliases: &BTreeMap<String, String>,
) -> String {
    let ty: Type = syn::parse_str(source)
        .unwrap_or_else(|error| panic!("invalid reachability carrier {source}: {error}"));
    type_fingerprint_with_aliases(&ty, aliases)
}

pub(crate) fn unambiguous_alias_target(
    targets: impl IntoIterator<Item = Option<String>>,
) -> Option<String> {
    let mut targets = targets.into_iter();
    let first = targets.next()??;
    targets
        .all(|target| target.as_deref() == Some(first.as_str()))
        .then_some(first)
}

fn alias_name(path: &syn::TypePath) -> Option<String> {
    if path.qself.is_some() {
        return None;
    }
    let first = path.path.segments.first()?;
    let last = path.path.segments.last()?;
    if !matches!(last.arguments, syn::PathArguments::None) {
        return None;
    }
    match path.path.segments.len() {
        1 => Some(last.ident.to_string()),
        2 if first.ident == "flight_sdk" && matches!(first.arguments, syn::PathArguments::None) => {
            Some(last.ident.to_string())
        }
        _ => None,
    }
}

struct AliasExpander<'a> {
    aliases: &'a BTreeMap<String, String>,
    resolving: BTreeSet<String>,
}

impl Fold for AliasExpander<'_> {
    fn fold_type(&mut self, ty: Type) -> Type {
        let ty = syn::fold::fold_type(self, ty);
        let Type::Path(path) = &ty else {
            return ty;
        };
        let Some(name) = alias_name(path) else {
            return ty;
        };
        let Some(target) = self.aliases.get(&name) else {
            return ty;
        };
        if !self.resolving.insert(name.clone()) {
            return ty;
        }
        let target: Type = syn::parse_str(target).unwrap_or_else(|error| {
            panic!("invalid reachability alias {name} = {target}: {error}")
        });
        let expanded = self.fold_type(target);
        self.resolving.remove(&name);
        expanded
    }
}

fn type_fingerprint_with_aliases(ty: &Type, aliases: &BTreeMap<String, String>) -> String {
    let expanded = AliasExpander {
        aliases,
        resolving: BTreeSet::new(),
    }
    .fold_type(ty.clone());
    type_fingerprint(&expanded)
}

fn type_fingerprint(ty: &Type) -> String {
    match ty {
        Type::Path(path) => path
            .path
            .segments
            .iter()
            .map(|segment| {
                let mut value = segment.ident.to_string();
                if let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments {
                    let arguments: Vec<_> = arguments
                        .args
                        .iter()
                        .filter_map(|argument| match argument {
                            syn::GenericArgument::Type(ty) => Some(type_fingerprint(ty)),
                            _ => None,
                        })
                        .collect();
                    value.push('<');
                    value.push_str(&arguments.join(","));
                    value.push('>');
                }
                value
            })
            .collect::<Vec<_>>()
            .join("::"),
        Type::TraitObject(object) => {
            let bounds: Vec<_> = object
                .bounds
                .iter()
                .filter_map(|bound| match bound {
                    syn::TypeParamBound::Trait(bound) => Some(
                        bound
                            .path
                            .segments
                            .iter()
                            .map(|segment| segment.ident.to_string())
                            .collect::<Vec<_>>()
                            .join("::"),
                    ),
                    _ => None,
                })
                .collect();
            format!("dyn {}", bounds.join("+"))
        }
        Type::Ptr(pointer) => format!(
            "*{} {}",
            if pointer.mutability.is_some() {
                "mut"
            } else {
                "const"
            },
            type_fingerprint(&pointer.elem)
        ),
        Type::Tuple(tuple) => format!(
            "({})",
            tuple
                .elems
                .iter()
                .map(type_fingerprint)
                .collect::<Vec<_>>()
                .join(",")
        ),
        Type::Array(array) => {
            let length = &array.len;
            format!(
                "[{};{}]",
                type_fingerprint(&array.elem),
                quote::quote!(#length).to_string().replace(' ', "")
            )
        }
        Type::Slice(slice) => format!("[{}]", type_fingerprint(&slice.elem)),
        Type::Infer(_) => "_".to_string(),
        _ => quote::quote!(#ty).to_string().replace(' ', ""),
    }
}

fn pointer(ty: &Type) -> Option<&syn::TypePtr> {
    let Type::Ptr(pointer) = ty else {
        return None;
    };
    Some(pointer)
}

fn function_return(function: &syn::ItemFn) -> Option<&Type> {
    match &function.sig.output {
        ReturnType::Default => None,
        ReturnType::Type(_, ty) => Some(ty),
    }
}

fn parameter_name(argument: &FnArg) -> Option<String> {
    let FnArg::Typed(parameter) = argument else {
        return None;
    };
    let syn::Pat::Ident(ident) = &*parameter.pat else {
        return None;
    };
    Some(ident.ident.to_string())
}

fn is_scalar_fingerprint(ty: &str) -> bool {
    matches!(
        ty.rsplit("::").next().unwrap_or(ty),
        "bool"
            | "i8"
            | "u8"
            | "i16"
            | "u16"
            | "i32"
            | "u32"
            | "i64"
            | "u64"
            | "i128"
            | "u128"
            | "isize"
            | "usize"
            | "f32"
            | "f64"
            | "c_char"
    )
}

fn is_void(ty: &str) -> bool {
    ty.rsplit("::").next().is_some_and(|name| name == "c_void")
}

fn is_caller_producible(ty: &str, caller_producible: &BTreeSet<String>) -> bool {
    if ty == "()" || is_scalar_fingerprint(ty) || is_void(ty) || ty == "FfiShapeBoundsContextVTable"
    {
        return true;
    }
    let bare = ty.rsplit("::").next().unwrap_or(ty);
    caller_producible.contains(bare)
}

fn is_boxed_handle_type(ty: &str) -> bool {
    ty.starts_with("flight_sdk::Ref<")
        || ty.starts_with("std::sync::Arc<")
        || ty.starts_with("Vec<")
        || ty.starts_with("std::collections::HashMap<")
        || ty.starts_with("Ffi")
}

fn carrier_for_pointer(
    pointer: &syn::TypePtr,
    owned_types: &BTreeSet<String>,
    caller_producible: &BTreeSet<String>,
    aliases: &BTreeMap<String, String>,
) -> Option<String> {
    if matches!(&*pointer.elem, Type::BareFn(_)) {
        return None;
    }
    let pointee = type_fingerprint_with_aliases(&pointer.elem, aliases);
    if is_caller_producible(&pointee, caller_producible) {
        return None;
    }
    if owned_types.contains(&pointee) || is_boxed_handle_type(&pointee) {
        return Some(format!("Box<{pointee}>"));
    }
    Some(format!(
        "*{} {pointee}",
        if pointer.mutability.is_some() {
            "mut"
        } else {
            "const"
        }
    ))
}

fn root_parameter(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Path(path) if path.path.segments.len() == 1 => {
            Some(path.path.segments[0].ident.to_string())
        }
        Expr::Cast(cast) => root_parameter(&cast.expr),
        Expr::Group(group) => root_parameter(&group.expr),
        Expr::Paren(paren) => root_parameter(&paren.expr),
        Expr::Reference(reference) => root_parameter(&reference.expr),
        _ => None,
    }
}

struct CastVisitor<'a> {
    parameters: &'a BTreeSet<String>,
    aliases: &'a BTreeMap<String, String>,
    casts: BTreeMap<String, Vec<syn::TypePtr>>,
    all_casts: Vec<(Option<String>, syn::TypePtr)>,
}

impl<'ast> Visit<'ast> for CastVisitor<'_> {
    fn visit_expr_cast(&mut self, cast: &'ast syn::ExprCast) {
        let Type::Ptr(pointer) = &*cast.ty else {
            syn::visit::visit_expr_cast(self, cast);
            return;
        };
        let pointee = type_fingerprint_with_aliases(&pointer.elem, self.aliases);
        if !is_void(&pointee) && pointee != "_" {
            let parameter =
                root_parameter(&cast.expr).filter(|parameter| self.parameters.contains(parameter));
            self.all_casts.push((parameter.clone(), pointer.clone()));
            if let Some(parameter) = parameter {
                self.casts
                    .entry(parameter)
                    .or_default()
                    .push(pointer.clone());
            }
        }
        syn::visit::visit_expr_cast(self, cast);
    }
}

fn owned_carrier(owned_type: &str) -> Option<String> {
    (!is_caller_producible(owned_type, &BTreeSet::new())).then(|| format!("Box<{owned_type}>"))
}

// Whether `function` returns `*mut owned_type` (a typed pointer, not an opaque `void *`) whose
// non-null arm boxes the value it just produced, `Some(v) => Box::into_raw(Box::new(v))`.
fn returns_fresh_typed_box(
    function: &syn::ItemFn,
    owned_type: &str,
    aliases: &BTreeMap<String, String>,
) -> bool {
    let Some(pointer) = function_return(function).and_then(pointer) else {
        return false;
    };
    if pointer.mutability.is_none()
        || type_fingerprint_with_aliases(&pointer.elem, aliases) != owned_type
    {
        return false;
    }
    let body_block = &function.block;
    let body = quote::quote!(#body_block).to_string();
    // A fresh box, a fresh WGPU caller-value or texture token, or a fresh SDL GL object lent
    // through its host (each a registry entry the named free releases).
    return body.contains("Some (v) => Box :: into_raw (Box :: new (v)) ,")
        || body.contains("Some (v) => ffi_issue_wgpu_caller_value (v) . cast () ,")
        || body.contains("Some (v) => ffi_issue_wgpu_caller_value_on (v ,")
        || body.contains("Some (v) => ffi_issue_wgpu_texture_handle (v ,")
        || body.contains(
            "Some (v) => std :: ptr :: without_provenance_mut (ffi_lend_sdl_gl_object (",
        );
}

fn collect_function_carriers(
    function: &syn::ItemFn,
    owned_types: &BTreeSet<String>,
    caller_producible: &BTreeSet<String>,
    aliases: &BTreeMap<String, String>,
    callable_types: &BTreeSet<String>,
) -> FunctionCarriers {
    let ownership = function_ownership(function, aliases);
    let parameters: BTreeSet<_> = function
        .sig
        .inputs
        .iter()
        .filter_map(parameter_name)
        .collect();
    let mut visitor = CastVisitor {
        parameters: &parameters,
        aliases,
        casts: BTreeMap::new(),
        all_casts: Vec::new(),
    };
    visitor.visit_block(&function.block);
    let body = &function.block;
    let nullable_owned_return = quote::quote!(#body)
        .to_string()
        .contains("None => std :: ptr :: null");

    let nullable = function_doc_values(function, NULLABLE_PARAM_DOC_PREFIX);
    let mut carriers = FunctionCarriers::default();
    for (index, argument) in function.sig.inputs.iter().enumerate() {
        let FnArg::Typed(parameter) = argument else {
            continue;
        };
        if matches!(&*parameter.ty, Type::BareFn(_)) {
            continue;
        }
        let Type::Ptr(pointer) = &*parameter.ty else {
            continue;
        };
        let name = parameter_name(argument).expect("generated FFI parameter name");
        if matches!(
            ownership.as_ref().map(|ownership| ownership.kind),
            Some(OwnershipKind::OwnedOutput)
        ) && name == "out_values"
        {
            continue;
        }
        let required = if nullable.contains(&name) {
            &mut carriers.optional
        } else {
            &mut carriers.consumes
        };
        let pointee = type_fingerprint_with_aliases(&pointer.elem, aliases);
        if let Type::Ptr(inner) = &*pointer.elem {
            let inner_pointee = type_fingerprint_with_aliases(&inner.elem, aliases);
            if is_void(&inner_pointee) {
                for (_, cast) in visitor.all_casts.iter().filter(|(parameter, _)| {
                    parameter
                        .as_ref()
                        .is_none_or(|parameter| parameter == &name)
                }) {
                    if let Some(carrier) =
                        carrier_for_pointer(cast, owned_types, caller_producible, aliases)
                    {
                        required.insert(carrier);
                    }
                }
            } else if let Some(carrier) =
                carrier_for_pointer(inner, owned_types, caller_producible, aliases)
            {
                required.insert(carrier);
            }
            continue;
        }
        if is_void(&pointee) {
            let types: BTreeSet<_> = visitor
                .casts
                .get(&name)
                .into_iter()
                .flatten()
                .map(|cast| type_fingerprint_with_aliases(&cast.elem, aliases))
                .collect();
            if types.len() == 1 {
                carriers
                    .erased
                    .insert(index, types.into_iter().next().unwrap());
            }
            for cast in visitor.casts.get(&name).into_iter().flatten() {
                if let Some(carrier) =
                    carrier_for_pointer(cast, owned_types, caller_producible, aliases)
                {
                    required.insert(carrier);
                }
            }
        } else if let Some(carrier) =
            carrier_for_pointer(pointer, owned_types, caller_producible, aliases)
        {
            required.insert(carrier);
        }
    }

    // A synchronous callback can lend a live argument without returning or allocating it. An
    // explicit annotation must name a pointer the generated signature actually passes to C.
    for lent in function_doc_values(function, CALLBACK_LEND_DOC_PREFIX) {
        let expected = canonical_type_with_aliases(&lent, aliases);
        let lent_pointer = function
            .sig
            .inputs
            .iter()
            .filter_map(|argument| match argument {
                FnArg::Typed(parameter) => callback_type(&parameter.ty),
                _ => None,
            })
            .flat_map(|callback| &callback.inputs)
            .find(|parameter| type_fingerprint_with_aliases(&parameter.ty, aliases) == expected)
            .and_then(|parameter| pointer(&parameter.ty))
            .unwrap_or_else(|| {
                panic!(
                    "{} does not lend callback carrier {lent}",
                    function.sig.ident
                )
            });
        assert!(
            !matches!(&*lent_pointer.elem, Type::BareFn(_)),
            "{} declares a callback address as a lent value {lent}",
            function.sig.ident,
        );
        // Values C can already produce have no edge to add.
        if let Some(carrier) =
            carrier_for_pointer(lent_pointer, owned_types, caller_producible, aliases)
        {
            carriers.produces.insert(carrier);
        }
    }

    let factory_parameters = function_doc_values(function, HOST_FACTORY_DOC_PREFIX);
    assert!(
        factory_parameters.len() <= 1,
        "a host factory takes one capability"
    );
    let host_factory = factory_parameters.iter().next().is_some_and(|name| {
        let capability = function
            .sig
            .inputs
            .iter()
            .find(|argument| parameter_name(argument).as_ref() == Some(name))
            .and_then(|argument| match argument {
                FnArg::Typed(parameter) => pointer(&parameter.ty),
                _ => None,
            })
            .and_then(|pointer| {
                carrier_for_pointer(pointer, owned_types, caller_producible, aliases)
            })
            .unwrap_or_else(|| {
                panic!(
                    "{} has no host factory parameter {name}",
                    function.sig.ident
                )
            });
        assert!(
            !nullable.contains(name)
                && carriers.consumes.contains(&capability)
                && is_host_capability_carrier(&capability),
            "{} requires a host capability to produce its result",
            function.sig.ident,
        );
        assert!(
            nullable_owned_return
                && ownership.as_ref().is_some_and(|ownership| {
                    ownership.kind == OwnershipKind::OwnedReturn
                        && ownership
                            .owned_type
                            .as_ref()
                            .is_some_and(|ty| returns_fresh_typed_box(function, ty, aliases))
                }),
            "{} declares a host factory without a fresh typed result",
            function.sig.ident,
        );
        true
    });

    match ownership.as_ref().map(|ownership| ownership.kind) {
        Some(OwnershipKind::OwnedCallback | OwnershipKind::OwnedOutput) => {
            let owned_type = ownership
                .as_ref()
                .and_then(|ownership| ownership.owned_type.as_deref())
                .expect("owned FFI delivery type");
            if let Some(carrier) = owned_carrier(owned_type) {
                carriers.produces.insert(carrier);
            }
        }
        Some(OwnershipKind::OwnedReturn) => {
            let owned_type = ownership
                .as_ref()
                .and_then(|ownership| ownership.owned_type.as_deref())
                .expect("owned FFI delivery type");
            // A nullable Option return seeds its carrier only when the generated ABI proves the
            // non-null result is owned: a typed `*mut T` of the owned type built from a fresh box,
            // released by the generated function its doc names (checked once every function is
            // known). Opaque, borrowed and placeholder nullable returns never seed the fixed point,
            // nor does a callable-bearing lookup. A declared host factory can create a fresh
            // callback-bearing endpoint because success requires an already supplied capability.
            if let Some(carrier) = owned_carrier(owned_type) {
                if !nullable_owned_return {
                    carriers.produces.insert(carrier);
                } else if (host_factory || !callable_types.contains(owned_type))
                    && returns_fresh_typed_box(function, owned_type, aliases)
                    && let Some(release) = ownership
                        .as_ref()
                        .and_then(|ownership| ownership.release.clone())
                {
                    carriers.nullable_owned = Some((carrier, release));
                }
            }
        }
        Some(OwnershipKind::Borrowed) => {
            if let Some(pointer) = function_return(function).and_then(pointer)
                && let Some(carrier) =
                    carrier_for_pointer(pointer, owned_types, caller_producible, aliases)
            {
                carriers.produces.insert(carrier);
            }
        }
        None => {}
    }
    carriers
}

fn is_host_capability_carrier(carrier: &str) -> bool {
    return carrier == "*const flight_sdk::InputIngressSource"
        || carrier
            .split(|character: char| !character.is_ascii_alphanumeric() && character != '_')
            .any(|name| name.starts_with("Host") && name.ends_with("Capability"));
}

fn solve(
    functions: &BTreeMap<String, FunctionCarriers>,
    seed: impl IntoIterator<Item = String>,
) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut reachable = BTreeSet::new();
    let mut producible: BTreeSet<String> = seed.into_iter().collect();
    loop {
        let mut changed = false;
        for (name, function) in functions {
            if reachable.contains(name) || !function.consumes.is_subset(&producible) {
                continue;
            }
            reachable.insert(name.clone());
            changed = true;
            for carrier in &function.produces {
                changed |= producible.insert(carrier.clone());
            }
        }
        if !changed {
            return (reachable, producible);
        }
    }
}

// Every generated function reachable from what C itself can produce, with no policy seed: the
// functions `generate` classifies as reachable, never those only a host policy exempts.
pub fn get_reachable_functions(
    source: &str,
    caller_producible: &BTreeSet<String>,
    aliases: &BTreeMap<String, String>,
    callable_types: &BTreeSet<String>,
) -> BTreeSet<String> {
    let functions = collect_generated_functions(source, caller_producible, aliases, callable_types);
    let (reachable, _) = solve(&functions, std::iter::empty());
    return reachable;
}

fn collect_generated_functions(
    source: &str,
    caller_producible: &BTreeSet<String>,
    aliases: &BTreeMap<String, String>,
    callable_types: &BTreeSet<String>,
) -> BTreeMap<String, FunctionCarriers> {
    let file = syn::parse_file(source).expect("generated FFI Rust must parse for reachability");
    let generated: BTreeMap<_, _> = file
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Fn(function) if is_generated_ffi_function(function) => {
                Some((function.sig.ident.to_string(), function))
            }
            _ => None,
        })
        .collect();

    let owned_types: BTreeSet<_> = generated
        .values()
        .filter_map(|function| function_ownership(function, aliases))
        .filter_map(|ownership| ownership.owned_type)
        .filter(|ty| !is_caller_producible(ty, &BTreeSet::new()))
        .collect();
    let mut functions: BTreeMap<String, FunctionCarriers> = generated
        .into_iter()
        .map(|(name, function)| {
            (
                name,
                collect_function_carriers(
                    function,
                    &owned_types,
                    caller_producible,
                    aliases,
                    callable_types,
                ),
            )
        })
        .collect();
    let proven: Vec<(String, String)> = functions
        .iter()
        .filter_map(|(name, function)| {
            let (carrier, release) = function.nullable_owned.as_ref()?;
            functions
                .get(release)
                .is_some_and(|release| release.consumes.contains(carrier))
                .then(|| (name.clone(), carrier.clone()))
        })
        .collect();
    for (name, carrier) in proven {
        functions.get_mut(&name).unwrap().produces.insert(carrier);
    }
    return functions;
}

pub fn generate(
    source: &str,
    caller_producible: &BTreeSet<String>,
    aliases: &BTreeMap<String, String>,
    callable_types: &BTreeSet<String>,
    surface: &BTreeSet<String>,
) -> Reports {
    let functions = collect_generated_functions(source, caller_producible, aliases, callable_types);
    let missing_surface: Vec<_> = surface
        .iter()
        .filter(|name| !functions.contains_key(*name))
        .collect();
    assert!(
        missing_surface.is_empty(),
        "reachability surface names missing from generated Rust: {missing_surface:?}"
    );

    let (reachable, _) = solve(&functions, std::iter::empty());
    let policy_carriers: BTreeSet<_> = functions
        .values()
        .flat_map(|function| function.consumes.iter())
        .filter(|carrier| is_host_capability_carrier(carrier))
        .cloned()
        .collect();
    let (reachable_with_host_policy, _) = solve(&functions, policy_carriers.iter().cloned());
    let host_exempt: BTreeSet<_> = reachable_with_host_policy
        .difference(&reachable)
        .cloned()
        .collect();
    let provisional_wgpu_carriers: BTreeSet<_> = PROVISIONAL_WGPU_HOST_CARRIERS
        .iter()
        .map(|carrier| canonical_type(carrier))
        .collect();
    let combined_policy_carriers = policy_carriers
        .union(&provisional_wgpu_carriers)
        .cloned()
        .collect::<BTreeSet<_>>();
    let (reachable_with_policy, producible_with_policy) =
        solve(&functions, combined_policy_carriers.iter().cloned());
    let provisional_wgpu_exempt: BTreeSet<_> = reachable_with_policy
        .difference(&reachable_with_host_policy)
        .cloned()
        .collect();
    let exempt = host_exempt
        .union(&provisional_wgpu_exempt)
        .cloned()
        .collect::<BTreeSet<_>>();
    let unreachable: BTreeMap<_, _> = functions
        .iter()
        .filter(|(name, _)| !reachable_with_policy.contains(*name))
        .map(|(name, function)| {
            let first = function
                .consumes
                .difference(&producible_with_policy)
                .next()
                .unwrap_or_else(|| panic!("{name} is unresolved without a blocking carrier"));
            (name.clone(), first.clone())
        })
        .collect();
    let surface_exempt: BTreeSet<_> = exempt.intersection(surface).cloned().collect();
    let surface_unreachable: BTreeMap<_, _> = unreachable
        .iter()
        .filter(|(name, _)| surface.contains(*name))
        .map(|(name, carrier)| (name.clone(), carrier.clone()))
        .collect();

    let mut carrier_counts = BTreeMap::<String, usize>::new();
    for carrier in surface_unreachable.values() {
        *carrier_counts.entry(carrier.clone()).or_default() += 1;
    }

    let mut graph = String::new();
    writeln!(graph, "format|ffi-reachability-graph|1").unwrap();
    writeln!(
        graph,
        "policy|{HOST_CAPABILITY_POLICY}|{HOST_CAPABILITY_REASON}"
    )
    .unwrap();
    writeln!(
        graph,
        "policy|{PROVISIONAL_WGPU_HOST_POLICY}|{PROVISIONAL_WGPU_HOST_REASON}"
    )
    .unwrap();
    for carrier in &provisional_wgpu_carriers {
        writeln!(graph, "seed|{PROVISIONAL_WGPU_HOST_POLICY}|{carrier}").unwrap();
    }
    for (name, function) in &functions {
        let (classification, blocker) = if reachable.contains(name) {
            ("reachable", "-")
        } else if host_exempt.contains(name) {
            ("policy-exempt", HOST_CAPABILITY_POLICY)
        } else if provisional_wgpu_exempt.contains(name) {
            ("policy-exempt", PROVISIONAL_WGPU_HOST_POLICY)
        } else {
            ("unreachable", unreachable[name].as_str())
        };
        let kind = if surface.contains(name) {
            "surface"
        } else {
            "support"
        };
        writeln!(graph, "function|{name}|{kind}|{classification}|{blocker}").unwrap();
        for carrier in &function.consumes {
            writeln!(graph, "consume|{name}|{carrier}").unwrap();
        }
        for carrier in &function.optional {
            writeln!(graph, "optional|{name}|{carrier}").unwrap();
        }
        for carrier in &function.produces {
            writeln!(graph, "produce|{name}|{carrier}").unwrap();
        }
    }
    writeln!(
        graph,
        "summary|functions|{}|reachable|{}|policy-exempt|{}|unreachable|{}|surface|{}|surface-policy-exempt|{}|surface-unreachable|{}",
        functions.len(),
        reachable.len(),
        exempt.len(),
        unreachable.len(),
        surface.len(),
        surface_exempt.len(),
        surface_unreachable.len()
    )
    .unwrap();

    let mut baseline = String::new();
    writeln!(baseline, "format|ffi-reachability-baseline|1").unwrap();
    writeln!(
        baseline,
        "policy|{HOST_CAPABILITY_POLICY}|{HOST_CAPABILITY_REASON}"
    )
    .unwrap();
    writeln!(
        baseline,
        "policy|{PROVISIONAL_WGPU_HOST_POLICY}|{PROVISIONAL_WGPU_HOST_REASON}"
    )
    .unwrap();
    for carrier in &provisional_wgpu_carriers {
        writeln!(baseline, "seed|{PROVISIONAL_WGPU_HOST_POLICY}|{carrier}").unwrap();
    }
    writeln!(
        baseline,
        "summary|policy-exempt|{}|unreachable|{}|blocking-carriers|{}",
        surface_exempt.len(),
        surface_unreachable.len(),
        carrier_counts.len()
    )
    .unwrap();
    for (carrier, count) in &carrier_counts {
        writeln!(baseline, "carrier|{count}|{carrier}").unwrap();
    }
    for name in surface_exempt.intersection(&host_exempt) {
        let direct: Vec<_> = functions[name]
            .consumes
            .intersection(&policy_carriers)
            .cloned()
            .collect();
        let evidence = if direct.is_empty() {
            "transitive".to_string()
        } else {
            direct.join(",")
        };
        writeln!(
            baseline,
            "exempt|{name}|{HOST_CAPABILITY_POLICY}|{evidence}"
        )
        .unwrap();
    }
    for name in surface_exempt.intersection(&provisional_wgpu_exempt) {
        let direct: Vec<_> = functions[name]
            .consumes
            .intersection(&provisional_wgpu_carriers)
            .cloned()
            .collect();
        let evidence = if direct.is_empty() {
            "transitive".to_string()
        } else {
            direct.join(",")
        };
        writeln!(
            baseline,
            "exempt|{name}|{PROVISIONAL_WGPU_HOST_POLICY}|{evidence}"
        )
        .unwrap();
    }
    for (name, carrier) in &surface_unreachable {
        writeln!(baseline, "unreachable|{name}|{carrier}").unwrap();
    }

    let mut erased = String::new();
    for (name, function) in &functions {
        for (index, ty) in &function.erased {
            writeln!(erased, "{name}\t{index}\t{ty}").unwrap();
        }
    }
    Reports {
        graph,
        baseline,
        erased,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aliases() -> BTreeMap<String, String> {
        BTreeMap::from([
            ("Kind".to_string(), "String".to_string()),
            (
                "Node2DRef".to_string(),
                "flight_sdk::Ref<dyn flight_sdk::Node2D>".to_string(),
            ),
            (
                "NodeRef".to_string(),
                "flight_sdk::Ref<dyn flight_sdk::Node>".to_string(),
            ),
            (
                "NodeRefAlias".to_string(),
                "flight_sdk::NodeRef".to_string(),
            ),
        ])
    }

    #[test]
    fn nested_aliases_expand_recursively_to_a_fixed_point() {
        let aliases = aliases();
        assert_eq!(
            canonical_type_with_aliases("Vec<Kind>", &aliases),
            canonical_type_with_aliases("Vec<String>", &aliases)
        );
        assert_eq!(
            canonical_type_with_aliases("Vec<NodeRef>", &aliases),
            "Vec<flight_sdk::Ref<dyn flight_sdk::Node>>"
        );
        assert_eq!(
            canonical_type_with_aliases("Option<Node2DRef>", &aliases),
            "Option<flight_sdk::Ref<dyn flight_sdk::Node2D>>"
        );
        assert_eq!(
            canonical_type_with_aliases("Ref<Vec<Option<NodeRefAlias>>>", &aliases),
            "Ref<Vec<Option<flight_sdk::Ref<dyn flight_sdk::Node>>>>"
        );
    }

    #[test]
    fn only_unqualified_or_flight_sdk_alias_paths_expand() {
        let aliases = aliases();
        assert_eq!(
            canonical_type_with_aliases("flight_sdk::Kind", &aliases),
            "String"
        );
        assert_eq!(
            canonical_type_with_aliases("other_sdk::Kind", &aliases),
            "other_sdk::Kind"
        );
        assert_eq!(
            canonical_type_with_aliases("flight_sdk::other_module::Kind", &aliases),
            "flight_sdk::other_module::Kind"
        );
        assert_eq!(
            canonical_type_with_aliases("Vec<Option<flight_sdk::Kind>>", &aliases),
            "Vec<Option<String>>"
        );
        assert_eq!(
            canonical_type_with_aliases("Vec<Option<flight_sdk::other_module::Kind>>", &aliases,),
            "Vec<Option<flight_sdk::other_module::Kind>>"
        );
        assert_eq!(
            canonical_type_with_aliases("Vec<AmbiguousAlias>", &aliases),
            "Vec<AmbiguousAlias>"
        );
    }

    #[test]
    fn missing_nested_alias_is_an_observable_mutation() {
        let aliases = aliases();
        let expanded = canonical_type_with_aliases("Vec<Kind>", &aliases);
        let mut mutated = aliases;
        mutated.remove("Kind");
        assert_ne!(canonical_type_with_aliases("Vec<Kind>", &mutated), expanded);
    }

    #[test]
    fn ambiguous_or_unproven_alias_targets_stay_out_of_the_registry() {
        assert_eq!(
            unambiguous_alias_target([
                Some("flight_sdk::Ref<dyn flight_sdk::Node>".to_string()),
                Some("flight_sdk::Ref<dyn flight_sdk::Node>".to_string()),
            ]),
            Some("flight_sdk::Ref<dyn flight_sdk::Node>".to_string())
        );
        assert_eq!(
            unambiguous_alias_target([
                Some("flight_sdk::Ref<dyn flight_sdk::Node>".to_string()),
                Some("flight_sdk::Ref<dyn flight_sdk::Node2D>".to_string()),
            ]),
            None
        );
        assert_eq!(
            unambiguous_alias_target([Some("String".to_string()), None]),
            None
        );
    }

    #[test]
    fn nullable_owned_returns_seed_only_fresh_typed_boxes_with_a_matching_release() {
        let source = r#"
            #[doc = "flight-ffi ownership|owned-return|flight_free_explained|flight_sdk::Explained"]
            pub unsafe extern "C" fn flight_explain() -> *mut flight_sdk::Explained {
                match flight_sdk::explain() {
                    Some(v) => Box::into_raw(Box::new(v)),
                    None => std::ptr::null_mut(),
                }
            }
            pub unsafe extern "C" fn flight_free_explained(ptr: *mut flight_sdk::Explained) {
                unsafe { drop(Box::from_raw(ptr)); }
            }
            pub unsafe extern "C" fn flight_read_explained(ptr: *const flight_sdk::Explained) -> i32 {
                unreachable!()
            }

            #[doc = "flight-ffi ownership|owned-return|flight_free_missing|flight_sdk::Orphan"]
            pub unsafe extern "C" fn flight_orphan() -> *mut flight_sdk::Orphan {
                match flight_sdk::orphan() {
                    Some(v) => Box::into_raw(Box::new(v)),
                    None => std::ptr::null_mut(),
                }
            }
            pub unsafe extern "C" fn flight_read_orphan(ptr: *const flight_sdk::Orphan) -> i32 {
                unreachable!()
            }

            #[doc = "flight-ffi ownership|owned-return|flight_free_explained|flight_sdk::Mismatched"]
            pub unsafe extern "C" fn flight_mismatched() -> *mut flight_sdk::Mismatched {
                match flight_sdk::mismatched() {
                    Some(v) => Box::into_raw(Box::new(v)),
                    None => std::ptr::null_mut(),
                }
            }
            pub unsafe extern "C" fn flight_read_mismatched(ptr: *const flight_sdk::Mismatched) -> i32 {
                unreachable!()
            }

            #[doc = "flight-ffi ownership|owned-return|flight_free_opaque|flight_sdk::Ref<flight_sdk::Opaque>"]
            pub unsafe extern "C" fn flight_opaque() -> *mut std::ffi::c_void {
                match flight_sdk::opaque() {
                    Some(arc) => Box::into_raw(Box::new(arc)) as *mut std::ffi::c_void,
                    None => std::ptr::null_mut(),
                }
            }
            pub unsafe extern "C" fn flight_free_opaque(ptr: *mut std::ffi::c_void) {
                unsafe { drop(Box::from_raw(ptr as *mut flight_sdk::Ref<flight_sdk::Opaque>)); }
            }
            pub unsafe extern "C" fn flight_read_opaque(ptr: *const std::ffi::c_void) -> i32 {
                let _ = ptr as *const flight_sdk::Ref<flight_sdk::Opaque>;
                unreachable!()
            }

            #[doc = "flight-ffi ownership|owned-return|flight_free_placeholder|flight_sdk::Placeholder"]
            pub unsafe extern "C" fn flight_placeholder() -> *mut flight_sdk::Placeholder {
                match flight_sdk::placeholder() {
                    Some(_) => std::ptr::null_mut(),
                    None => std::ptr::null_mut(),
                }
            }
            pub unsafe extern "C" fn flight_free_placeholder(ptr: *mut flight_sdk::Placeholder) {
                unsafe { drop(Box::from_raw(ptr)); }
            }
            pub unsafe extern "C" fn flight_read_placeholder(ptr: *const flight_sdk::Placeholder) -> i32 {
                unreachable!()
            }

            #[doc = "flight-ffi ownership|owned-return|flight_free_handler|flight_sdk::Handler"]
            pub unsafe extern "C" fn flight_get_handler() -> *mut flight_sdk::Handler {
                match flight_sdk::get_handler() {
                    Some(v) => Box::into_raw(Box::new(v)),
                    None => std::ptr::null_mut(),
                }
            }
            pub unsafe extern "C" fn flight_free_handler(ptr: *mut flight_sdk::Handler) {
                unsafe { drop(Box::from_raw(ptr)); }
            }
            pub unsafe extern "C" fn flight_register_handler(ptr: *const flight_sdk::Handler) {
                unreachable!()
            }
        "#;
        let reachable =
            get_reachable_functions(source, &BTreeSet::new(), &BTreeMap::new(), &BTreeSet::new());
        assert!(reachable.contains("flight_read_explained"), "{reachable:?}");
        assert!(reachable.contains("flight_free_explained"), "{reachable:?}");
        for refused in [
            "flight_read_orphan",
            "flight_read_mismatched",
            "flight_read_opaque",
            "flight_read_placeholder",
        ] {
            assert!(
                !reachable.contains(refused),
                "{refused} must stay unreachable"
            );
        }
        // A callable-bearing record is a registry lookup's result: it seeds only while the type is
        // not known to carry a callable.
        assert!(
            reachable.contains("flight_register_handler"),
            "{reachable:?}"
        );
        let callable = BTreeSet::from(["flight_sdk::Handler".to_string()]);
        let reachable =
            get_reachable_functions(source, &BTreeSet::new(), &BTreeMap::new(), &callable);
        assert!(
            !reachable.contains("flight_register_handler"),
            "{reachable:?}"
        );
        assert!(reachable.contains("flight_read_explained"), "{reachable:?}");
    }

    #[test]
    fn a_callback_bearing_host_result_requires_a_real_capability_and_a_release() {
        let factory = r#"
            #[doc = "flight-ffi ownership|owned-return|flight_free_endpoint|flight_sdk::Endpoint"]
            #[doc = "flight-ffi host-factory|host"]
            pub unsafe extern "C" fn flight_open_endpoint(
                host: *const flight_sdk::HostEndpointCapability,
            ) -> *mut flight_sdk::Endpoint {
                let Some(host) = (unsafe { host.as_ref() }) else {
                    return std::ptr::null_mut();
                };
                match flight_sdk::open_endpoint(host) {
                    Some(v) => Box::into_raw(Box::new(v)),
                    None => std::ptr::null_mut(),
                }
            }
            pub unsafe extern "C" fn flight_free_endpoint(endpoint: *mut flight_sdk::Endpoint) {
                unsafe { drop(Box::from_raw(endpoint)); }
            }
            pub unsafe extern "C" fn flight_close_endpoint(endpoint: *const flight_sdk::Endpoint) {
                unreachable!()
            }
        "#;
        let native = r#"
            #[doc = "flight-ffi ownership|owned-return|flight_free_capability|flight_sdk::HostEndpointCapability"]
            pub unsafe extern "C" fn flight_get_capability() -> *mut flight_sdk::HostEndpointCapability {
                return Box::into_raw(Box::new(flight_sdk::create_capability()));
            }
            pub unsafe extern "C" fn flight_free_capability(host: *mut flight_sdk::HostEndpointCapability) {
                unsafe { drop(Box::from_raw(host)); }
            }
        "#;
        let callable = BTreeSet::from(["flight_sdk::Endpoint".to_string()]);
        let reachable = |source: &str| {
            get_reachable_functions(source, &BTreeSet::new(), &BTreeMap::new(), &callable)
        };
        assert!(!reachable(factory).contains("flight_close_endpoint"));
        assert!(reachable(&format!("{factory}{native}")).contains("flight_close_endpoint"));

        let missing_release = factory.replace("fn flight_free_endpoint(", "fn flight_other_free(");
        assert!(
            !reachable(&format!("{missing_release}{native}")).contains("flight_close_endpoint")
        );

        let nullable = factory.replace(
            "#[doc = \"flight-ffi host-factory|host\"]",
            "#[doc = \"flight-ffi host-factory|host\"]\n#[doc = \"flight-ffi nullable|host\"]",
        );
        assert!(std::panic::catch_unwind(|| reachable(&nullable)).is_err());
    }

    #[test]
    fn nullable_async_callback_results_seed_their_owned_carrier() {
        let source = r#"
            #[doc = "flight-ffi ownership|owned-callback|flight_free_surface_ref|flight_sdk::Ref<flight_sdk::Surface>"]
            pub unsafe extern "C" fn flight_create_surface(
                complete_fn: Option<extern "C" fn(*mut std::ffi::c_void)>,
            ) {
                let value: Option<flight_sdk::Ref<flight_sdk::Surface>> = unreachable!();
                let value = match value {
                    Some(arc) => Box::into_raw(Box::new(arc)) as *mut std::ffi::c_void,
                    None => std::ptr::null_mut(),
                };
                complete_fn.unwrap()(value);
            }
            pub unsafe extern "C" fn flight_destroy_surface(surface: *const std::ffi::c_void) {
                let _surface = unsafe {
                    &*(surface as *const flight_sdk::Ref<flight_sdk::Surface>)
                };
                unreachable!()
            }
            pub unsafe extern "C" fn flight_free_surface_ref(surface: *mut std::ffi::c_void) {
                unsafe {
                    drop(Box::from_raw(
                        surface as *mut flight_sdk::Ref<flight_sdk::Surface>,
                    ));
                }
            }
        "#;
        let surface = BTreeSet::from([
            "flight_create_surface".to_string(),
            "flight_destroy_surface".to_string(),
        ]);
        let reports = generate(
            source,
            &BTreeSet::new(),
            &BTreeMap::new(),
            &BTreeSet::new(),
            &surface,
        );
        assert!(
            reports.graph.contains(
                "produce|flight_create_surface|Box<flight_sdk::Ref<flight_sdk::Surface>>"
            )
        );
        assert!(
            reports
                .graph
                .contains("function|flight_destroy_surface|surface|reachable|-")
        );
        assert!(
            !reports
                .baseline
                .contains("unreachable|flight_destroy_surface|"),
            "{}",
            reports.baseline
        );
    }

    #[test]
    fn nullable_parameters_do_not_block_a_call_that_accepts_null() {
        let source = r#"
            #[doc = "flight-ffi nullable|guard"]
            pub unsafe extern "C" fn flight_nullable_consumer(
                guard: *const flight_sdk::Unproducible,
            ) {
                unreachable!()
            }
            pub unsafe extern "C" fn flight_required_consumer(
                guard: *const flight_sdk::Unproducible,
            ) {
                unreachable!()
            }
        "#;
        let surface = BTreeSet::from([
            "flight_nullable_consumer".to_string(),
            "flight_required_consumer".to_string(),
        ]);
        let reports = generate(
            source,
            &BTreeSet::new(),
            &BTreeMap::new(),
            &BTreeSet::new(),
            &surface,
        );
        assert!(
            reports
                .graph
                .contains("function|flight_nullable_consumer|surface|reachable|-")
        );
        assert!(
            reports
                .graph
                .contains("optional|flight_nullable_consumer|*const flight_sdk::Unproducible")
        );
        assert!(!reports.graph.contains("consume|flight_nullable_consumer|"));
        assert!(reports.graph.contains(
            "function|flight_required_consumer|surface|unreachable|*const flight_sdk::Unproducible"
        ));
    }

    #[test]
    fn erased_pointer_arrays_do_not_claim_casts_rooted_in_other_parameters() {
        let source = r#"
            #[doc = "flight-ffi nullable|diagnostics"]
            pub unsafe extern "C" fn flight_mixed_erased_consumer(
                handlers: *const *const std::ffi::c_void,
                diagnostics: *const std::ffi::c_void,
            ) {
                let _handler = unsafe {
                    &*(*handlers as *const flight_sdk::Ref<flight_sdk::Handler>)
                };
                let _diagnostics = if diagnostics.is_null() {
                    None
                } else {
                    Some(unsafe {
                        &*(diagnostics as *const flight_sdk::Ref<Vec<flight_sdk::Diagnostic>>)
                    })
                };
            }
        "#;
        let surface = BTreeSet::from(["flight_mixed_erased_consumer".to_string()]);
        let reports = generate(
            source,
            &BTreeSet::new(),
            &BTreeMap::new(),
            &BTreeSet::new(),
            &surface,
        );
        assert!(reports.graph.contains(
            "consume|flight_mixed_erased_consumer|Box<flight_sdk::Ref<flight_sdk::Handler>>"
        ));
        assert!(reports.graph.contains(
            "optional|flight_mixed_erased_consumer|Box<flight_sdk::Ref<Vec<flight_sdk::Diagnostic>>>"
        ));
        assert!(!reports.graph.contains(
            "consume|flight_mixed_erased_consumer|Box<flight_sdk::Ref<Vec<flight_sdk::Diagnostic>>>"
        ));
    }

    #[test]
    fn erased_pointer_arrays_ignore_internal_unit_pointer_casts() {
        let source = r#"
            pub unsafe extern "C" fn flight_unit_cast_consumer(
                handlers: *const *const std::ffi::c_void,
                owner: *const flight_sdk::Ref<flight_sdk::Owner>,
            ) {
                let _ordered = std::sync::Arc::as_ptr(unsafe { &*owner }) as *const () as usize;
                let _handler = unsafe {
                    &*(*handlers as *const flight_sdk::Ref<flight_sdk::Handler>)
                };
            }
        "#;
        let surface = BTreeSet::from(["flight_unit_cast_consumer".to_string()]);
        let reports = generate(
            source,
            &BTreeSet::new(),
            &BTreeMap::new(),
            &BTreeSet::new(),
            &surface,
        );
        assert!(reports.graph.contains(
            "consume|flight_unit_cast_consumer|Box<flight_sdk::Ref<flight_sdk::Handler>>"
        ));
        assert!(
            !reports
                .graph
                .contains("consume|flight_unit_cast_consumer|*const ()")
        );
    }

    #[test]
    fn ownership_aliases_are_expanded_before_boxing_and_fixed_point_solving() {
        let source = r#"
            #[doc = "flight-ffi ownership|owned-return|flight_free_alias_values|Vec<Kind>"]
            pub unsafe extern "C" fn flight_alias_producer() -> *mut std::ffi::c_void {
                unreachable!()
            }
            pub unsafe extern "C" fn flight_alias_consumer(
                values: *const Vec<String>,
            ) {
                unreachable!()
            }
        "#;
        let aliases = BTreeMap::from([("Kind".to_string(), "String".to_string())]);
        let surface = BTreeSet::from([
            "flight_alias_consumer".to_string(),
            "flight_alias_producer".to_string(),
        ]);
        let reports = generate(
            source,
            &BTreeSet::new(),
            &aliases,
            &BTreeSet::new(),
            &surface,
        );
        assert!(
            reports
                .graph
                .contains("produce|flight_alias_producer|Box<Vec<String>>")
        );
        assert!(
            reports
                .graph
                .contains("consume|flight_alias_consumer|Box<Vec<String>>")
        );
        assert!(
            reports
                .graph
                .contains("function|flight_alias_consumer|surface|reachable|-")
        );
    }
}
