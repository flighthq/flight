use std::collections::{BTreeMap, BTreeSet};

use crate::c_surface::{DescribedFunction, DescribedParam, get_described_group};
use crate::ffi_surface::{
    CallbackSignatures, FfiSignature, FfiSurface, OwnedReturnFrees, callback_signatures,
    normalize_c_type, parse_owned_return_frees, split_top_level,
};

// The language-neutral binding model: what each C function, parameter and return of the Flight C
// surface is, classified once from what flight-ffi publishes (the C surface description and the
// enum table its compiled offsets binary prints), so every binding target spells the same
// classification and none re-derives it. Nothing here reads Rust source or matches symbol names:
// each decision follows from a lowering the generator recorded, a C type, or a published type.

pub const BINDING_MODEL_FILE: &str = "flight_binding_model.tsv";

pub const ENUM_TABLE_HEADER: &str = "flight-enums\t1";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BindingModel {
    /// Every described C function by symbol.
    pub functions: BTreeMap<String, ModelFunction>,
    /// Every enum the surface names, with each variant's compiled discriminant in declaration order.
    pub enums: BTreeMap<String, Vec<(String, u32)>>,
    /// Every type a pointer carrier points at, with the functions that free an owned one.
    pub handles: BTreeMap<String, ModelHandle>,
    /// Every record with field accessors: by record, then field, then role, the accessor's symbol.
    /// A field with `has`, `get`, `set` and `clear` is an optional field.
    pub records: BTreeMap<String, BTreeMap<String, BTreeMap<String, String>>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModelFunction {
    /// The host section guard the function is declared under, or `None` for the unguarded surface.
    pub section: Option<String>,
    /// The C return type, as declared.
    pub c_ret: String,
    pub ret: ReturnShape,
    /// The C parameters grouped by the one source value each group carries, in C order.
    pub values: Vec<ModelValue>,
    /// What the caller owns after a call and the function that releases it.
    pub ownership: Option<Ownership>,
    /// For a field accessor, the record and field it reaches and its role.
    pub field: Option<FieldAccess>,
    /// Output parameters whose written value the caller owns, by C name, with the function that
    /// releases it (an owned diagnostic written through `out_error`).
    pub releases: BTreeMap<String, String>,
    /// Every function pointer the caller passes, by its zero-based C position, with where its
    /// context and release are. Functions joined in one callback value share them.
    pub callbacks: BTreeMap<usize, ModelCallback>,
    /// Every vtable the caller passes, by its zero-based C position, with each function-pointer
    /// member of the table by name. The context is the `void *` beside the table.
    pub vtables: BTreeMap<usize, BTreeMap<String, ModelCallback>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModelCallback {
    /// `None` for a static function pointer, which carries no context.
    pub kind: Option<CallbackKind>,
    pub signature: CallbackSignature,
    /// The zero-based argument of the callback's own signature that receives the context.
    pub context_argument: Option<usize>,
    /// The zero-based C position of the context the caller passes beside it.
    pub context: Option<usize>,
    /// The zero-based C position of the release the library calls once with the context.
    pub release: Option<usize>,
    /// The Rust type each pointer argument points at where the C signature erases it to `void *`,
    /// by zero-based argument index. An erased argument missing here is one nothing describes.
    pub payloads: BTreeMap<usize, String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FieldAccess {
    /// The type the accessor's handle points at, when the description types it.
    pub record: Option<String>,
    pub field: String,
    /// `get`, `set`, `has`, `clear`, `len`, `at` or `at-mut`.
    pub role: String,
    /// The field's declared Rust type, when the description states it.
    pub ty: Option<String>,
    /// The crate that declares the record, when the description states it.
    pub origin: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ownership {
    pub kind: OwnershipKind,
    /// The function that releases the owned value; `None` for a borrowed return.
    pub free: Option<String>,
    /// For a borrowed return, the C parameter it borrows from: it stays valid while that argument
    /// does. `None` when the description does not name one.
    pub lender: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OwnershipKind {
    /// The return, freed once.
    Return,
    /// Each handle the call writes to its output, each freed once.
    Output,
    /// The value a successful completion hands its callback, freed once.
    Callback,
    /// A borrowed return the caller must not free.
    Borrowed,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModelValue {
    /// The source parameter's name, `return` for parameters a return appends, or the C name of a
    /// parameter no source parameter claims.
    pub name: String,
    /// The C parameters the value crosses as, as (name, C type), in C order.
    pub c_params: Vec<(String, String)>,
    /// The position of the first of them.
    pub first: usize,
    pub shape: ValueShape,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Scalar {
    Bool,
    I8,
    U8,
    I16,
    U16,
    I32,
    U32,
    I64,
    U64,
    Usize,
    F32,
    F64,
}

/// What a pointer or array element is.
#[derive(Clone, Debug, PartialEq)]
pub enum Element {
    Scalar(Scalar),
    /// An enum's discriminant, as a `uint32_t`.
    Enum(String),
    /// A NUL-terminated UTF-8 string.
    Text,
    /// A pointer to a value of the named type, or to something nothing types (`None`).
    Pointer(Option<String>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CallbackKind {
    /// Called only during the call: a function and its context.
    Borrowed,
    /// Kept after the call: a function, its context and the release the library calls once.
    Retained,
    /// Called once when an operation finishes, with its result: a function and its context.
    Completion,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CallbackSignature {
    /// The C return type.
    pub ret: String,
    /// The C parameter types; the caller context is one of them.
    pub params: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ValueShape {
    Scalar(Scalar),
    /// An enum's discriminant.
    Enum {
        name: String,
        scalar: Scalar,
    },
    /// An optional scalar or enum, with a reserved value meaning absent.
    Sentinel {
        scalar: Scalar,
        enum_name: Option<String>,
    },
    /// A borrowed NUL-terminated UTF-8 string.
    Text,
    /// One pointer to a value of the named type (`None` when nothing types it), mutable or not.
    Handle {
        pointee: Option<String>,
        mutable: bool,
    },
    /// A base pointer and an element count.
    Slice {
        element: Element,
        mutable: bool,
    },
    /// Several base pointers sharing one trailing element count: one array per element.
    ParallelSlices {
        elements: Vec<Element>,
        mutable: bool,
    },
    /// An untyped (`void *`) pointer to scalars the library reads or fills, whose length the C
    /// signature does not carry.
    Buffer {
        element: Element,
        mutable: bool,
    },
    /// A list carrier the caller owns.
    ListHandle {
        pointee: Option<String>,
    },
    /// A function pointer, its context and, when retained, its release.
    Callback {
        kind: CallbackKind,
        signature: CallbackSignature,
    },
    /// Pointers the call writes its results through.
    OutValues {
        elements: Vec<Element>,
    },
    /// A caller-allocated array of exactly `len` elements the call fills.
    OutArray {
        element: Element,
        len: usize,
    },
    /// Where the call writes the length of the borrowed array it returns.
    OutLength,
    /// A boxed value whose ownership the call takes.
    Taken {
        pointee: Option<String>,
    },
    /// A caller context beside a typed table of functions.
    VTable {
        c_type: String,
    },
    /// A bespoke multi-value encoding whose meaning only the function's contract states.
    Tagged,
    /// A pointer nothing types: a caller context, or a carrier the description leaves untyped.
    Untyped,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ReturnShape {
    Void,
    Scalar(Scalar),
    Enum {
        name: String,
        scalar: Scalar,
    },
    Sentinel {
        scalar: Scalar,
        enum_name: Option<String>,
    },
    /// A NUL-terminated UTF-8 string, owned (freed by the named function) or borrowed.
    Text {
        free: Option<String>,
    },
    /// A pointer to a value of the named type, owned (freed by the named function) or borrowed.
    Handle {
        pointee: Option<String>,
        free: Option<String>,
    },
    /// An owned list, freed by the named function.
    List {
        pointee: Option<String>,
        free: Option<String>,
    },
    /// A borrowed array whose length the call writes through its `OutLength` value.
    BorrowedArray {
        element: Element,
    },
    /// Whether the call wrote its `OutValues` (a `bool`), or nothing.
    Written(Option<Scalar>),
    /// Nothing returned; the result arrives through the `Completion` callback value.
    Completion,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModelHandle {
    /// The functions that free an owned value of this type.
    pub frees: BTreeSet<String>,
    /// The C types this type crosses as.
    pub c_types: BTreeSet<String>,
}

/// The model of `surface`, with `enums` as the enum table flight-offsets prints.
pub fn build_binding_model(
    surface: &FfiSurface,
    enums: &BTreeMap<String, Vec<(String, u32)>>,
) -> BindingModel {
    let mut model = BindingModel::default();
    for (symbol, described) in &surface.described {
        let function = get_model_function(described, surface);
        if let Some(FieldAccess {
            record: Some(record),
            field,
            role,
            ..
        }) = &function.field
        {
            model
                .records
                .entry(get_record_name(record))
                .or_default()
                .entry(field.clone())
                .or_default()
                .insert(role.clone(), symbol.clone());
        }
        model.functions.insert(symbol.clone(), function);
    }
    let mut named = BTreeSet::new();
    for function in model.functions.values() {
        for value in &function.values {
            match &value.shape {
                ValueShape::Enum { name, .. }
                | ValueShape::Sentinel {
                    enum_name: Some(name),
                    ..
                } => {
                    named.insert(name.clone());
                }
                _ => {}
            }
            for (_, c_type) in &value.c_params {
                if let ValueShape::Handle {
                    pointee: Some(name),
                    ..
                }
                | ValueShape::ListHandle {
                    pointee: Some(name),
                }
                | ValueShape::Taken {
                    pointee: Some(name),
                } = &value.shape
                {
                    let handle = model.handles.entry(name.clone()).or_default();
                    handle.c_types.insert(c_type.clone());
                }
            }
        }
        match &function.ret {
            ReturnShape::Enum { name, .. }
            | ReturnShape::Sentinel {
                enum_name: Some(name),
                ..
            } => {
                named.insert(name.clone());
            }
            ReturnShape::Handle {
                pointee: Some(name),
                free,
            }
            | ReturnShape::List {
                pointee: Some(name),
                free,
            } => {
                let handle = model.handles.entry(name.clone()).or_default();
                handle.c_types.insert(function.c_ret.clone());
                handle.frees.extend(free.iter().cloned());
            }
            _ => {}
        }
    }
    model.enums = enums
        .iter()
        .filter(|(name, _)| named.contains(*name))
        .map(|(name, variants)| (name.clone(), variants.clone()))
        .collect();
    return model;
}

// What one pointer C type points at: a scalar, a string, or the type the description names. A
// `void *` the description types as a scalar is that scalar's buffer.
// A fixed-length Rust array type, `[T; N]`, as its element type and length.
fn get_array_type(source_type: &str) -> Option<(&str, usize)> {
    let (element, len) = source_type
        .strip_prefix('[')?
        .strip_suffix(']')?
        .rsplit_once(';')?;
    return Some((element.trim(), len.trim().parse().ok()?));
}

pub(crate) fn get_callback_signature(c_type: &str) -> Option<CallbackSignature> {
    let (ret, tail) = c_type.split_once("(*)")?;
    let params = tail.trim().strip_prefix('(')?.strip_suffix(')')?;
    return Some(CallbackSignature {
        ret: ret.trim().to_string(),
        params: split_top_level(params)
            .into_iter()
            .map(|param| param.trim().to_string())
            .filter(|param| !param.is_empty() && param != "void")
            .collect(),
    });
}

/// The C signature of every function-pointer parameter, by symbol and C position.
pub fn get_callback_signatures(model: &BindingModel) -> CallbackSignatures {
    let mut signatures = CallbackSignatures::new();
    for (symbol, function) in &model.functions {
        for value in &function.values {
            for (offset, (_, c_type)) in value.c_params.iter().enumerate() {
                let Some(signature) = get_callback_signature(c_type) else {
                    continue;
                };
                signatures.insert(
                    (symbol.clone(), value.first + offset),
                    FfiSignature {
                        ret: normalize_c_type(&signature.ret),
                        params: signature
                            .params
                            .iter()
                            .map(|param| normalize_c_type(param))
                            .collect(),
                    },
                );
            }
        }
    }
    return signatures;
}

fn get_element(c_type: &str, source_type: Option<&str>) -> Element {
    if let Some(scalar) = source_type.and_then(get_rust_scalar) {
        return Element::Scalar(scalar);
    }
    // A scalar pointer the description types as something other than a scalar points at an enum's
    // discriminant: the description names only enums for scalar carriers.
    if let Some(name) = source_type.filter(|_| get_scalar(get_pointee_c_type(c_type)).is_some()) {
        return Element::Enum(get_type_name(name));
    }
    let pointee = c_type
        .trim_end()
        .strip_suffix('*')
        .unwrap_or(c_type)
        .trim()
        .trim_start_matches("const ")
        .trim_end_matches(" const")
        .trim();
    if let Some(scalar) = get_scalar(pointee) {
        return Element::Scalar(scalar);
    }
    if pointee == "char" {
        return Element::Text;
    }
    // An array of pointers: its elements are strings, or pointers to what the description names.
    if let Some(inner) = pointee.strip_suffix('*') {
        let inner = inner.trim().trim_start_matches("const ").trim();
        if inner == "char" {
            return Element::Text;
        }
        return Element::Pointer(get_pointee(inner, source_type));
    }
    return Element::Pointer(get_pointee(c_type, source_type));
}

fn get_list_text(items: &[&str]) -> String {
    return if items.is_empty() {
        "-".to_string()
    } else {
        items.join(",")
    };
}

// Every function pointer of `described` with its context and release. Within one callback group
// (the C parameters one source value lowers to), the function pointers before the `void *` context
// are the callbacks and the one after it is the release; a function pointer outside any group, or
// in a static group, carries no context.
fn get_model_callbacks(described: &DescribedFunction) -> BTreeMap<usize, ModelCallback> {
    let mut callbacks = BTreeMap::new();
    let mut start = 0;
    while start < described.params.len() {
        let group = get_described_group(described, start);
        let kind = match group[0].lowering.as_str() {
            "borrowed-callback" => Some(CallbackKind::Borrowed),
            "retained-callback" => Some(CallbackKind::Retained),
            "completion-callback" => Some(CallbackKind::Completion),
            _ => None,
        };
        let context = kind.and_then(|_| {
            group
                .iter()
                .position(|param| param.c_type == "void *")
                .map(|offset| start + offset)
        });
        let release = context.and_then(|context| {
            (context + 1 < start + group.len()
                && described.params[context + 1].c_type.contains("(*)"))
            .then_some(context + 1)
        });
        for (offset, param) in group.iter().enumerate() {
            let position = start + offset;
            if Some(position) == release {
                continue;
            }
            let Some(signature) = get_callback_signature(&param.c_type) else {
                continue;
            };
            callbacks.insert(
                position,
                ModelCallback {
                    kind,
                    signature,
                    context_argument: described.contexts.get(&param.name).copied(),
                    context,
                    release,
                    payloads: described
                        .payloads
                        .get(&param.name)
                        .cloned()
                        .unwrap_or_default(),
                },
            );
        }
        start += group.len();
    }
    return callbacks;
}

fn get_model_function(described: &DescribedFunction, surface: &FfiSurface) -> ModelFunction {
    let mut values = Vec::new();
    let mut index = 0;
    while index < described.params.len() {
        let group = get_described_group(described, index);
        let (shape, len) =
            get_value_shape(group, &described.params[index..], &described.ret_lowering);
        let group = &described.params[index..index + len];
        values.push(ModelValue {
            name: group[0]
                .rust
                .clone()
                .unwrap_or_else(|| group[0].name.clone())
                .trim_start_matches("r#")
                .to_string(),
            c_params: group
                .iter()
                .map(|param| (param.name.clone(), param.c_type.clone()))
                .collect(),
            first: index,
            shape,
        });
        index += len;
    }
    // `borrowed(<param>)` names the C parameter a borrowed return borrows from.
    let ownership = described.ownership.as_deref().unwrap_or("-");
    let (ownership, lender) = match ownership
        .strip_prefix("borrowed(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        Some(lender) => ("borrowed", Some(lender.to_string())),
        None => (ownership, None),
    };
    let kind = match ownership {
        "owned-return" => Some(OwnershipKind::Return),
        "owned-output" => Some(OwnershipKind::Output),
        "owned-callback" => Some(OwnershipKind::Callback),
        "borrowed" => Some(OwnershipKind::Borrowed),
        _ => None,
    };
    return ModelFunction {
        section: described.section.clone(),
        c_ret: described.ret.clone(),
        ret: get_return_shape(described, surface),
        values,
        ownership: kind.map(|kind| Ownership {
            kind,
            free: described.free.clone(),
            lender,
        }),
        field: described.field.as_ref().map(|field| FieldAccess {
            // An accessor's first parameter is the handle to the record it reaches.
            record: described
                .params
                .first()
                .and_then(|param| get_pointee(&param.c_type, param.source_type.as_deref())),
            field: field.field.clone(),
            role: field.role.clone(),
            ty: field.ty.clone(),
            origin: field.origin.clone(),
        }),
        releases: described.releases.clone(),
        callbacks: get_model_callbacks(described),
        vtables: get_model_vtables(described),
    };
}

// Every vtable parameter of `described` with its members, each borrowed for the call and given
// the context beside the table in the same group.
fn get_model_vtables(
    described: &DescribedFunction,
) -> BTreeMap<usize, BTreeMap<String, ModelCallback>> {
    let mut vtables = BTreeMap::new();
    for (position, param) in described.params.iter().enumerate() {
        let Some(members) = described.members.get(&param.name) else {
            continue;
        };
        let context = described
            .params
            .iter()
            .enumerate()
            .find(|(_, other)| {
                other.lowering == param.lowering
                    && other.rust == param.rust
                    && other.c_type == "void *"
            })
            .map(|(index, _)| index);
        let table = members
            .iter()
            .filter_map(|(member, c_type, context_argument)| {
                let signature = get_callback_signature(c_type)?;
                return Some((
                    member.clone(),
                    ModelCallback {
                        kind: Some(CallbackKind::Borrowed),
                        signature,
                        context_argument: Some(*context_argument),
                        context,
                        release: None,
                        payloads: BTreeMap::new(),
                    },
                ));
            })
            .collect();
        vtables.insert(position, table);
    }
    return vtables;
}

/// The function that frees each owned return, by symbol.
pub fn get_owned_return_frees(model: &BindingModel) -> OwnedReturnFrees {
    return model
        .functions
        .iter()
        .filter_map(|(symbol, function)| {
            let ownership = function.ownership.as_ref()?;
            if ownership.kind != OwnershipKind::Return {
                return None;
            }
            return Some((symbol.clone(), vec![ownership.free.clone()?]));
        })
        .collect();
}

// The type a pointer carrier points at, when anything types it: the description's type, or the
// opaque C struct its C type names.
fn get_pointee(c_type: &str, source_type: Option<&str>) -> Option<String> {
    if let Some(source_type) = source_type {
        // `c_void` is a caller's own context, untyped by design.
        if source_type.ends_with("c_void") && !source_type.contains('<') {
            return None;
        }
        return Some(get_type_name(source_type));
    }
    let base = c_type
        .trim_start_matches("const ")
        .split([' ', '*'])
        .next()
        .unwrap_or_default();
    return base.starts_with("Flight").then(|| base.to_string());
}

// What a C pointer type points at, without its qualifiers: `const uint32_t *` points at `uint32_t`.
fn get_pointee_c_type(c_type: &str) -> &str {
    return c_type
        .trim_end()
        .strip_suffix('*')
        .unwrap_or(c_type)
        .trim()
        .trim_start_matches("const ")
        .trim_end_matches(" const")
        .trim();
}

/// Every record's fields that have accessors, with each field's declared Rust type, by record then
/// field: the records as the description shows them, read from no Rust source. With `origins`, only
/// records one of those crates declares.
pub fn get_record_fields(
    model: &BindingModel,
    origins: Option<&[&str]>,
) -> BTreeMap<String, BTreeMap<String, String>> {
    let mut records: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for function in model.functions.values() {
        let Some(FieldAccess {
            record: Some(record),
            field,
            ty: Some(ty),
            origin,
            ..
        }) = &function.field
        else {
            continue;
        };
        if let Some(origins) = origins
            && !origin
                .as_deref()
                .is_some_and(|origin| origins.contains(&origin))
        {
            continue;
        }
        records
            .entry(get_record_name(record))
            .or_default()
            .entry(field.clone())
            .or_insert_with(|| ty.clone());
    }
    return records;
}

// The record a handle type reaches: a shared handle (`Ref<T>`) reaches `T`.
fn get_record_name(handle: &str) -> String {
    return handle
        .strip_prefix("Ref<")
        .and_then(|inner| inner.strip_suffix('>'))
        .unwrap_or(handle)
        .to_string();
}

fn get_return_shape(described: &DescribedFunction, surface: &FfiSurface) -> ReturnShape {
    let c_ret = described.ret.as_str();
    let source_type = described.source_type.as_deref();
    // Only an owned return names its free here; an output's or a completion's is the function's.
    let free = described
        .free
        .clone()
        .filter(|_| described.ownership.as_deref() == Some("owned-return"));
    let pointee = || -> Option<String> {
        // An owned value nothing types at its return is the type its free function takes.
        return get_pointee(c_ret, source_type).or_else(|| {
            let free = surface.described.get(described.free.as_deref()?)?;
            let param = free.params.first()?;
            return get_pointee(&param.c_type, param.source_type.as_deref());
        });
    };
    return match described.ret_lowering.as_str() {
        "void" => ReturnShape::Void,
        "completion-callback" => ReturnShape::Completion,
        "out-values" | "out-array" => ReturnShape::Written(get_scalar(c_ret)),
        "borrowed-pointer-length" => ReturnShape::BorrowedArray {
            element: get_element(c_ret, source_type),
        },
        "enum" => ReturnShape::Enum {
            name: source_type.map(get_type_name).unwrap_or_default(),
            scalar: get_scalar(c_ret).unwrap_or(Scalar::U32),
        },
        "sentinel" => ReturnShape::Sentinel {
            scalar: get_scalar(c_ret).unwrap_or(Scalar::U32),
            enum_name: source_type.map(get_type_name),
        },
        "owned-text" => ReturnShape::Text { free },
        "owned-list" => ReturnShape::List {
            pointee: pointee(),
            free,
        },
        "owned-handle" | "owned-value" | "borrowed-handle" => ReturnShape::Handle {
            pointee: pointee(),
            free,
        },
        _ => {
            if c_ret == "void" {
                ReturnShape::Void
            } else if let (Some(scalar), Some(name)) = (get_scalar(c_ret), source_type) {
                ReturnShape::Enum {
                    name: get_type_name(name),
                    scalar,
                }
            } else if let Some(scalar) = get_scalar(c_ret) {
                ReturnShape::Scalar(scalar)
            } else if c_ret.ends_with("char *") {
                ReturnShape::Text { free }
            } else {
                ReturnShape::Handle {
                    pointee: pointee(),
                    free,
                }
            }
        }
    };
}

// The scalar a Rust scalar type names, as flight-ffi writes it in the description.
fn get_rust_scalar(source_type: &str) -> Option<Scalar> {
    let scalar = match source_type {
        "bool" => Scalar::Bool,
        "i8" => Scalar::I8,
        "u8" => Scalar::U8,
        "i16" => Scalar::I16,
        "u16" => Scalar::U16,
        "i32" => Scalar::I32,
        "u32" => Scalar::U32,
        "i64" => Scalar::I64,
        "u64" => Scalar::U64,
        "usize" => Scalar::Usize,
        "f32" => Scalar::F32,
        "f64" => Scalar::F64,
        _ => return None,
    };
    return Some(scalar);
}

/// The scalar a C type carries by value, or `None` for anything else.
pub fn get_scalar(c_type: &str) -> Option<Scalar> {
    let scalar = match c_type {
        "bool" => Scalar::Bool,
        "int8_t" => Scalar::I8,
        "uint8_t" => Scalar::U8,
        "int16_t" => Scalar::I16,
        "uint16_t" => Scalar::U16,
        "int32_t" => Scalar::I32,
        "uint32_t" => Scalar::U32,
        "int64_t" => Scalar::I64,
        "uint64_t" => Scalar::U64,
        "size_t" => Scalar::Usize,
        "float" => Scalar::F32,
        "double" => Scalar::F64,
        _ => return None,
    };
    return Some(scalar);
}

/// A Rust type as flight-ffi names it, without module paths: `flight_sdk::Ref<flight_sdk::Node>`
/// is `Ref<Node>`, `dyn flight_sdk::MaterialData` is `dyn MaterialData`.
pub fn get_type_name(source_type: &str) -> String {
    let mut out = String::new();
    let mut segment = String::new();
    for ch in source_type.chars() {
        if ch.is_alphanumeric() || ch == '_' || ch == ':' {
            segment.push(ch);
            continue;
        }
        out.push_str(segment.rsplit("::").next().unwrap_or_default());
        segment.clear();
        out.push(ch);
    }
    out.push_str(segment.rsplit("::").next().unwrap_or_default());
    return out;
}

// The shape of one described group and how many C parameters it spans (`rest` holds the group and
// every parameter after it). Unclaimed (`direct`) carriers are read from their C shape: array bases
// immediately followed by a count are one slice (several share it in parallel), and a mutable
// scalar pointer typed in C is an out value, the one case the C layer types it.
fn get_value_shape(
    group: &[DescribedParam],
    rest: &[DescribedParam],
    ret_lowering: &str,
) -> (ValueShape, usize) {
    let first = &group[0];
    let source_type = first.source_type.as_deref();
    let c_type = first.c_type.as_str();
    let mutable = !c_type.starts_with("const ");
    let shape = match first.lowering.as_str() {
        "value" if get_scalar(c_type).is_none() => ValueShape::Untyped,
        "enum" => ValueShape::Enum {
            name: source_type.map(get_type_name).unwrap_or_default(),
            scalar: get_scalar(c_type).unwrap_or(Scalar::U32),
        },
        "sentinel" => ValueShape::Sentinel {
            scalar: get_scalar(c_type).unwrap_or(Scalar::U32),
            enum_name: source_type.map(get_type_name),
        },
        "text" => ValueShape::Text,
        // A value is never a handle, whatever lowering names it: a scalar the description types
        // is an enum's discriminant.
        "handle" | "value" if get_scalar(c_type).is_some() => match source_type {
            Some(name) if get_rust_scalar(name).is_none() => ValueShape::Enum {
                name: get_type_name(name),
                scalar: get_scalar(c_type).unwrap(),
            },
            _ => ValueShape::Scalar(get_scalar(c_type).unwrap()),
        },
        "handle" => match get_pointee(c_type, source_type) {
            None if c_type.ends_with("char *") => ValueShape::Text,
            pointee => ValueShape::Handle { pointee, mutable },
        },
        "list-handle" => ValueShape::ListHandle {
            pointee: get_pointee(c_type, source_type),
        },
        "taken" => ValueShape::Taken {
            pointee: get_pointee(c_type, source_type),
        },
        "pointer-length" => ValueShape::Slice {
            element: get_element(c_type, source_type),
            mutable,
        },
        "borrowed-callback" | "retained-callback" | "completion-callback" => {
            let kind = match first.lowering.as_str() {
                "borrowed-callback" => CallbackKind::Borrowed,
                "retained-callback" => CallbackKind::Retained,
                _ => CallbackKind::Completion,
            };
            match get_callback_signature(c_type) {
                Some(signature) => ValueShape::Callback { kind, signature },
                None => ValueShape::Untyped,
            }
        }
        "out-array" => match source_type.and_then(get_array_type) {
            Some((element, len)) => ValueShape::OutArray {
                element: Element::Pointer(Some(get_type_name(element))),
                len,
            },
            None => ValueShape::Untyped,
        },
        "out-values" => ValueShape::OutValues {
            elements: group
                .iter()
                .map(|param| get_element(&param.c_type, param.source_type.as_deref()))
                .collect(),
        },
        "borrowed-pointer-length" if ret_lowering == "borrowed-pointer-length" => {
            ValueShape::OutLength
        }
        "vtable" => ValueShape::VTable {
            c_type: group
                .iter()
                .map(|param| param.c_type.as_str())
                .find(|c_type| c_type.contains("VTable"))
                .unwrap_or(c_type)
                .to_string(),
        },
        "tagged" => ValueShape::Tagged,
        _ => {
            if let (Some(scalar), Some(name)) = (get_scalar(c_type), source_type) {
                // The description names an enum for a scalar carrier no generator lowered.
                ValueShape::Enum {
                    name: get_type_name(name),
                    scalar,
                }
            } else if let Some(scalar) = get_scalar(c_type) {
                ValueShape::Scalar(scalar)
            } else if c_type.contains("(*)") {
                ValueShape::Untyped
            } else if c_type == "const char *" {
                ValueShape::Text
            } else {
                let run = rest.iter().take_while(|param| is_array_base(param)).count();
                let counted = run > 0
                    && rest.get(run).is_some_and(|count| {
                        count.lowering == "direct" && count.c_type == "size_t"
                    });
                let element = get_element(c_type, source_type);
                if counted {
                    let bases = &rest[..run];
                    let mutable = bases.iter().any(|base| !base.c_type.starts_with("const "));
                    let mut elements: Vec<Element> = bases
                        .iter()
                        .map(|base| get_element(&base.c_type, base.source_type.as_deref()))
                        .collect();
                    let shape = if run == 1 {
                        ValueShape::Slice {
                            element: elements.remove(0),
                            mutable,
                        }
                    } else {
                        ValueShape::ParallelSlices { elements, mutable }
                    };
                    return (shape, run + 1);
                }
                match element {
                    Element::Scalar(_) | Element::Enum(_) | Element::Text
                        if c_type.starts_with("void") =>
                    {
                        ValueShape::Buffer { element, mutable }
                    }
                    Element::Scalar(_) | Element::Enum(_) | Element::Text if mutable => {
                        ValueShape::OutValues {
                            elements: vec![element],
                        }
                    }
                    Element::Scalar(_) | Element::Enum(_) | Element::Text => {
                        ValueShape::Buffer { element, mutable }
                    }
                    Element::Pointer(None) => ValueShape::Untyped,
                    Element::Pointer(pointee) => ValueShape::Handle { pointee, mutable },
                }
            }
        }
    };
    return (shape, group.len());
}

// Whether a C parameter is an array base a count can follow: a read-only pointer to scalars, a
// `void *` the description types as a scalar (the C layer passes mutable scalar arrays untyped), or
// a pointer to strings (a single `char *` is one string). A mutable scalar pointer typed in C is an
// out value, never an array.
fn is_array_base(param: &DescribedParam) -> bool {
    if param.lowering != "direct" {
        return false;
    }
    if param.c_type == "void *" {
        return param
            .source_type
            .as_deref()
            .and_then(get_rust_scalar)
            .is_some();
    }
    return match get_element(&param.c_type, None) {
        Element::Scalar(_) => param.c_type.starts_with("const ") && param.c_type.ends_with('*'),
        Element::Text => param.c_type.matches('*').count() == 2,
        Element::Enum(_) | Element::Pointer(_) => false,
    };
}

/// The enum table `flight-offsets --enums` prints: each enum's variants and compiled discriminants,
/// in declaration order.
pub fn parse_enum_table(text: &str) -> Result<BTreeMap<String, Vec<(String, u32)>>, String> {
    let mut lines = text.lines().enumerate();
    if lines.next().map(|(_, line)| line) != Some(ENUM_TABLE_HEADER) {
        return Err(format!("missing `{ENUM_TABLE_HEADER}` header"));
    }
    let mut enums: BTreeMap<String, Vec<(String, u32)>> = BTreeMap::new();
    for (index, line) in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        let ["variant", name, variant, value] = fields[..] else {
            return Err(format!("line {}: malformed row", index + 1));
        };
        let value = value
            .parse()
            .map_err(|_| format!("line {}: discriminant {value} is not a u32", index + 1))?;
        enums
            .entry(name.to_string())
            .or_default()
            .push((variant.to_string(), value));
    }
    return Ok(enums);
}

/// The model's text form, one row per function, value and return, tab-separated: what a target's
/// author reads to see how each C symbol is classified.
pub fn render_binding_model(model: &BindingModel) -> String {
    let mut out = String::from("flight-binding-model\t1\n");
    for (name, variants) in &model.enums {
        for (variant, value) in variants {
            out.push_str(&format!("enum\t{name}\t{variant}\t{value}\n"));
        }
    }
    for (name, handle) in &model.handles {
        let frees: Vec<&str> = handle.frees.iter().map(String::as_str).collect();
        let c_types: Vec<&str> = handle.c_types.iter().map(String::as_str).collect();
        out.push_str(&format!(
            "handle\t{name}\t{}\t{}\n",
            get_list_text(&frees),
            c_types.join(",")
        ));
    }
    for (record, fields) in &model.records {
        for (field, roles) in fields {
            let roles: Vec<String> = roles
                .iter()
                .map(|(role, symbol)| format!("{role}={symbol}"))
                .collect();
            out.push_str(&format!("record\t{record}\t{field}\t{}\n", roles.join(",")));
        }
    }
    for (symbol, function) in &model.functions {
        out.push_str(&format!(
            "function\t{symbol}\t{}\t{}\t{}\t{}\n",
            function.section.as_deref().unwrap_or("-"),
            function.c_ret,
            render_return_shape(&function.ret),
            function
                .ownership
                .as_ref()
                .map_or_else(|| "-".to_string(), render_ownership)
        ));
        for value in &function.values {
            let c_params: Vec<String> = value
                .c_params
                .iter()
                .map(|(name, c_type)| format!("{name}:{c_type}"))
                .collect();
            out.push_str(&format!(
                "value\t{symbol}\t{}\t{}\t{}\t{}\n",
                value.first,
                value.name,
                render_value_shape(&value.shape),
                c_params.join(";")
            ));
        }
        for (param, free) in &function.releases {
            out.push_str(&format!("release\t{symbol}\t{param}\t{free}\n"));
        }
        for (position, callback) in &function.callbacks {
            let optional = |value: Option<usize>| value.map_or("-".to_string(), |v| v.to_string());
            let payloads: Vec<String> = callback
                .payloads
                .iter()
                .map(|(index, ty)| format!("{index}:{ty}"))
                .collect();
            out.push_str(&format!(
                "callback\t{symbol}\t{position}\tcontext-argument={}\tcontext={}\trelease={}\tpayloads={}\n",
                optional(callback.context_argument),
                optional(callback.context),
                optional(callback.release),
                get_list_text(&payloads.iter().map(String::as_str).collect::<Vec<_>>())
            ));
        }
        for (position, members) in &function.vtables {
            let optional = |value: Option<usize>| value.map_or("-".to_string(), |v| v.to_string());
            for (member, callback) in members {
                out.push_str(&format!(
                    "vtable\t{symbol}\t{position}\t{member}\tcontext-argument={}\tcontext={}\n",
                    optional(callback.context_argument),
                    optional(callback.context)
                ));
            }
        }
    }
    return out;
}

fn render_element(element: &Element) -> String {
    return match element {
        Element::Scalar(scalar) => render_scalar(*scalar).to_string(),
        Element::Enum(name) => format!("enum {name}"),
        Element::Text => "text".to_string(),
        Element::Pointer(pointee) => format!("*{}", pointee.as_deref().unwrap_or("?")),
    };
}

fn render_ownership(ownership: &Ownership) -> String {
    let kind = match ownership.kind {
        OwnershipKind::Return => "owned-return",
        OwnershipKind::Output => "owned-output",
        OwnershipKind::Callback => "owned-callback",
        OwnershipKind::Borrowed => "borrowed",
    };
    return match (&ownership.free, &ownership.lender) {
        (Some(free), _) => format!("{kind} {free}"),
        (None, Some(lender)) => format!("{kind} from={lender}"),
        (None, None) => kind.to_string(),
    };
}

fn render_return_shape(shape: &ReturnShape) -> String {
    let optional = |name: &Option<String>| name.as_deref().unwrap_or("-").to_string();
    return match shape {
        ReturnShape::Void => "void".to_string(),
        ReturnShape::Scalar(scalar) => render_scalar(*scalar).to_string(),
        ReturnShape::Enum { name, scalar } => format!("enum {name} {}", render_scalar(*scalar)),
        ReturnShape::Sentinel { scalar, enum_name } => {
            format!(
                "sentinel {} {}",
                render_scalar(*scalar),
                optional(enum_name)
            )
        }
        ReturnShape::Text { free } => format!("text free={}", optional(free)),
        ReturnShape::Handle { pointee, free } => {
            format!("handle {} free={}", optional(pointee), optional(free))
        }
        ReturnShape::List { pointee, free } => {
            format!("list {} free={}", optional(pointee), optional(free))
        }
        ReturnShape::BorrowedArray { element } => {
            format!("borrowed-array {}", render_element(element))
        }
        ReturnShape::Written(scalar) => {
            format!("written {}", scalar.map_or("void", render_scalar))
        }
        ReturnShape::Completion => "completion".to_string(),
    };
}

fn render_scalar(scalar: Scalar) -> &'static str {
    return match scalar {
        Scalar::Bool => "bool",
        Scalar::I8 => "i8",
        Scalar::U8 => "u8",
        Scalar::I16 => "i16",
        Scalar::U16 => "u16",
        Scalar::I32 => "i32",
        Scalar::U32 => "u32",
        Scalar::I64 => "i64",
        Scalar::U64 => "u64",
        Scalar::Usize => "usize",
        Scalar::F32 => "f32",
        Scalar::F64 => "f64",
    };
}

fn render_value_shape(shape: &ValueShape) -> String {
    let optional = |name: &Option<String>| name.as_deref().unwrap_or("-").to_string();
    let access = |mutable: bool| if mutable { "mut" } else { "const" };
    return match shape {
        ValueShape::Scalar(scalar) => render_scalar(*scalar).to_string(),
        ValueShape::Enum { name, scalar } => format!("enum {name} {}", render_scalar(*scalar)),
        ValueShape::Sentinel { scalar, enum_name } => {
            format!(
                "sentinel {} {}",
                render_scalar(*scalar),
                optional(enum_name)
            )
        }
        ValueShape::Text => "text".to_string(),
        ValueShape::Handle { pointee, mutable } => {
            format!("handle {} {}", access(*mutable), optional(pointee))
        }
        ValueShape::Slice { element, mutable } => {
            format!("slice {} {}", access(*mutable), render_element(element))
        }
        ValueShape::ParallelSlices { elements, mutable } => format!(
            "slices {} {}",
            access(*mutable),
            elements
                .iter()
                .map(render_element)
                .collect::<Vec<_>>()
                .join(",")
        ),
        ValueShape::Buffer { element, mutable } => {
            format!("buffer {} {}", access(*mutable), render_element(element))
        }
        ValueShape::ListHandle { pointee } => format!("list {}", optional(pointee)),
        ValueShape::Callback { kind, signature } => format!(
            "callback {} {}({})",
            match kind {
                CallbackKind::Borrowed => "borrowed",
                CallbackKind::Retained => "retained",
                CallbackKind::Completion => "completion",
            },
            signature.ret,
            signature.params.join(", ")
        ),
        ValueShape::OutValues { elements } => format!(
            "out {}",
            elements
                .iter()
                .map(render_element)
                .collect::<Vec<_>>()
                .join(",")
        ),
        ValueShape::OutArray { element, len } => {
            format!("out-array {} {len}", render_element(element))
        }
        ValueShape::OutLength => "out-length".to_string(),
        ValueShape::Taken { pointee } => format!("taken {}", optional(pointee)),
        ValueShape::VTable { c_type } => format!("vtable {c_type}"),
        ValueShape::Tagged => "tagged".to_string(),
        ValueShape::Untyped => "untyped".to_string(),
    };
}

/// Where the model, read from the description, disagrees with `header`, the C declarations the
/// compiler sees: every callback parameter's signature and every owned return's free must match.
pub fn verify_binding_model_against_header(model: &BindingModel, header: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let expected = callback_signatures(header);
    let actual = get_callback_signatures(model);
    for (key, signature) in &expected {
        if actual.get(key) != Some(signature) {
            errors.push(format!(
                "{} argument {}: header callback {signature:?}, model {:?}",
                key.0,
                key.1,
                actual.get(key)
            ));
        }
    }
    for key in actual.keys().filter(|key| !expected.contains_key(*key)) {
        errors.push(format!(
            "{} argument {}: model callback the header does not declare",
            key.0, key.1
        ));
    }
    let expected = parse_owned_return_frees(header);
    let actual = get_owned_return_frees(model);
    for (symbol, frees) in &expected {
        if actual.get(symbol) != Some(frees) {
            errors.push(format!(
                "{symbol}: header frees its return with {frees:?}, model with {:?}",
                actual.get(symbol)
            ));
        }
    }
    for symbol in actual
        .keys()
        .filter(|symbol| !expected.contains_key(*symbol))
    {
        errors.push(format!(
            "{symbol}: model owned return the header does not state"
        ));
    }
    return errors;
}
