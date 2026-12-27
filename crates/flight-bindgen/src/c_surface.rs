use std::collections::BTreeMap;

// The C surface description flight-ffi writes beside `flight_ffi.h` (`flight_c_surface.tsv`): every
// exported C function, each C parameter in order with its C type, the lowering the generator chose
// for it, and the Rust type a carrier stands for where its C type does not say (an enum lane's enum,
// a pointer's pointee). Native externs take their parameter lists from this description; bindgen never
// re-derives a C signature from a Rust one.

pub const C_SURFACE_FILE: &str = "flight_c_surface.tsv";

const C_SURFACE_HEADER: &str = "flight-c-surface\t2";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DescribedFunction {
    pub section: Option<String>,
    pub ret: String,
    pub ret_lowering: String,
    pub free: Option<String>,
    /// What `free` releases: `owned-return`, `owned-output` (each handle the call writes to its
    /// output), `owned-callback` (the value a successful completion hands its callback), or
    /// `borrowed` for a borrowed return; `None` when the function states none.
    pub ownership: Option<String>,
    /// The Rust type the return stands for where its C type does not say: the enum of an enum lane,
    /// or the type a pointer points at, as flight-ffi names it; `None` otherwise.
    pub source_type: Option<String>,
    pub params: Vec<DescribedParam>,
    /// For a field accessor, the field of the record its handle points at and its role.
    pub field: Option<DescribedField>,
    /// Output parameters whose written value the caller owns, by C name, with the function that
    /// releases it.
    pub releases: BTreeMap<String, String>,
    /// Function-pointer parameters, by C name, with the zero-based argument of their own signature
    /// that receives the caller's context.
    pub contexts: BTreeMap<String, usize>,
    /// Function-pointer parameters, by C name, then argument index, with the Rust type each pointer
    /// argument the C type erases to `void *` points at.
    pub payloads: BTreeMap<String, BTreeMap<usize, String>>,
    /// Vtable parameters, by C name, with each function-pointer member of the struct: (member, C
    /// function type, the argument receiving the caller's context).
    pub members: BTreeMap<String, Vec<(String, String, usize)>>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DescribedField {
    pub field: String,
    /// `get`, `set`, `has`, `clear`, `len`, `at` or `at-mut`.
    pub role: String,
    /// The field's declared Rust type, when the generator states it.
    pub ty: Option<String>,
    /// The crate that declares the record, when the generator states it.
    pub origin: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DescribedParam {
    pub name: String,
    pub c_type: String,
    pub lowering: String,
    // The Rust parameter the C parameter carries, `return` for one a return appended, or `None`.
    pub rust: Option<String>,
    /// The Rust type the carrier stands for where its C type does not say: the enum of an enum lane,
    /// or the type a pointer points at, as flight-ffi names it; `None` for any other value, a
    /// callback, or a `void *` nothing types.
    pub source_type: Option<String>,
}

/// One function of a test surface: symbol, C return, HashLink return code, return lowering, and each
/// C parameter as (name, C type, HashLink code, lowering, Rust parameter or `-`).
#[cfg(test)]
pub type FixtureFunction<'a> = (
    &'a str,
    &'a str,
    &'a str,
    &'a str,
    &'a [(&'a str, &'a str, &'a str, &'a str, &'a str)],
);

/// A native surface whose header, HashLink primitives and description all come from one spec, as
/// flight-ffi writes them: a function with more than six float lanes takes them as one HashLink
/// float array at the first float position.
#[cfg(test)]
pub fn build_fixture_surface(functions: &[FixtureFunction<'_>]) -> crate::ffi_surface::FfiSurface {
    let mut header = String::new();
    let mut hl = String::new();
    let mut description = String::from("flight-c-surface\t2\n");
    for (symbol, c_ret, hl_ret, ret_lowering, params) in functions {
        let c_params: Vec<String> = params
            .iter()
            .enumerate()
            .map(|(index, (_, c_type, ..))| match c_type.find("(*)") {
                Some(at) => format!("{}(*arg{index}){}", &c_type[..at], &c_type[at + 3..]),
                None => format!("{c_type} arg{index}"),
            })
            .collect();
        header.push_str(&format!("{c_ret} {symbol}({});\n", c_params.join(", ")));
        let floats = params
            .iter()
            .filter(|(_, _, code, ..)| matches!(*code, "_F32" | "_F64"))
            .count();
        let mut codes = Vec::new();
        for (_, _, code, ..) in *params {
            if floats > 6 && matches!(*code, "_F32" | "_F64") {
                if !codes.contains(&"_ARR") {
                    codes.push("_ARR");
                }
                continue;
            }
            codes.push(code);
        }
        let codes = if codes.is_empty() {
            "_NO_ARG".to_string()
        } else {
            codes.join(" ")
        };
        hl.push_str(&format!("DEFINE_PRIM({hl_ret}, {symbol}, {codes});\n"));
        description.push_str(&format!(
            "function\t{symbol}\t-\t{c_ret}\t{ret_lowering}\t-\t-\t-\n"
        ));
        for (index, (name, c_type, _, lowering, rust)) in params.iter().enumerate() {
            description.push_str(&format!(
                "param\t{symbol}\t{index}\t{name}\t{c_type}\t{lowering}\t{rust}\tgenerator\t-\n"
            ));
        }
    }
    return crate::ffi_surface::FfiSurface {
        c: crate::ffi_surface::parse_ffi_header(&header),
        hl: crate::ffi_surface::parse_hl_primitives(&hl),
        described: parse_c_surface(&description).unwrap(),
        ..Default::default()
    };
}

/// The C parameters a described function lowers from one source parameter, in C order, beginning
/// at `start`: consecutive parameters naming the same Rust parameter with the same lowering. A
/// parameter no source parameter claims stands alone.
pub fn get_described_group(function: &DescribedFunction, start: usize) -> &[DescribedParam] {
    let first = &function.params[start];
    if first.rust.is_none() {
        return &function.params[start..=start];
    }
    let len = function.params[start..]
        .iter()
        .take_while(|param| param.rust == first.rust && param.lowering == first.lowering)
        .count();
    return &function.params[start..start + len];
}

pub fn parse_c_surface(text: &str) -> Result<BTreeMap<String, DescribedFunction>, String> {
    let mut lines = text.lines().enumerate();
    if lines.next().map(|(_, line)| line) != Some(C_SURFACE_HEADER) {
        return Err(format!("missing `{C_SURFACE_HEADER}` header"));
    }
    let mut functions: BTreeMap<String, DescribedFunction> = BTreeMap::new();
    let optional = |value: &str| (value != "-").then(|| value.to_string());
    for (index, line) in lines {
        let line_number = index + 1;
        let fields: Vec<&str> = line.split('\t').collect();
        match fields.as_slice() {
            [
                "function",
                name,
                section,
                ret,
                ret_lowering,
                free,
                ownership,
                source_type,
            ] => {
                let described = DescribedFunction {
                    section: optional(section),
                    ret: ret.to_string(),
                    ret_lowering: ret_lowering.to_string(),
                    free: optional(free),
                    ownership: optional(ownership),
                    field: None,
                    releases: BTreeMap::new(),
                    contexts: BTreeMap::new(),
                    payloads: BTreeMap::new(),
                    members: BTreeMap::new(),
                    source_type: optional(source_type),
                    params: Vec::new(),
                };
                if functions.insert(name.to_string(), described).is_some() {
                    return Err(format!("line {line_number}: {name} is described twice"));
                }
            }
            [
                "param",
                function,
                position,
                name,
                c_type,
                lowering,
                rust,
                _claim,
                source_type,
            ] => {
                let Some(described) = functions.get_mut(*function) else {
                    return Err(format!(
                        "line {line_number}: {function} has no function row"
                    ));
                };
                if position.parse::<usize>() != Ok(described.params.len()) {
                    return Err(format!(
                        "line {line_number}: {function} parameter out of order"
                    ));
                }
                described.params.push(DescribedParam {
                    name: name.to_string(),
                    c_type: c_type.to_string(),
                    lowering: lowering.to_string(),
                    rust: optional(rust),
                    source_type: optional(source_type),
                });
            }
            ["context", function, param, index] => {
                let Some(described) = functions.get_mut(*function) else {
                    return Err(format!(
                        "line {line_number}: {function} has no function row"
                    ));
                };
                if !described
                    .params
                    .iter()
                    .any(|row| row.name == *param && row.c_type.contains("(*)"))
                {
                    return Err(format!(
                        "line {line_number}: {function} has no function pointer {param}"
                    ));
                }
                let index = index.parse().map_err(|_| {
                    format!("line {line_number}: context index {index} is not a number")
                })?;
                described.contexts.insert(param.to_string(), index);
            }
            ["payload", function, param, index, ty] => {
                let Some(described) = functions.get_mut(*function) else {
                    return Err(format!(
                        "line {line_number}: {function} has no function row"
                    ));
                };
                let index = index.parse().map_err(|_| {
                    format!("line {line_number}: payload index {index} is not a number")
                })?;
                described
                    .payloads
                    .entry(param.to_string())
                    .or_default()
                    .insert(index, ty.to_string());
            }
            ["member", function, param, member, c_type, context] => {
                let Some(described) = functions.get_mut(*function) else {
                    return Err(format!(
                        "line {line_number}: {function} has no function row"
                    ));
                };
                let context = context.parse().map_err(|_| {
                    format!("line {line_number}: context index {context} is not a number")
                })?;
                described
                    .members
                    .entry(param.to_string())
                    .or_default()
                    .push((member.to_string(), c_type.to_string(), context));
            }
            ["release", function, param, free] => {
                let Some(described) = functions.get_mut(*function) else {
                    return Err(format!(
                        "line {line_number}: {function} has no function row"
                    ));
                };
                if !described.params.iter().any(|row| row.name == *param) {
                    return Err(format!(
                        "line {line_number}: {function} has no parameter {param}"
                    ));
                }
                described
                    .releases
                    .insert(param.to_string(), free.to_string());
            }
            ["field", function, field, role, ty, origin] => {
                let Some(described) = functions.get_mut(*function) else {
                    return Err(format!(
                        "line {line_number}: {function} has no function row"
                    ));
                };
                let previous = described.field.replace(DescribedField {
                    field: field.to_string(),
                    role: role.to_string(),
                    ty: optional(ty),
                    origin: optional(origin),
                });
                if previous.is_some() {
                    return Err(format!(
                        "line {line_number}: {function} accesses two fields"
                    ));
                }
            }
            _ => return Err(format!("line {line_number}: malformed row")),
        }
    }
    return Ok(functions);
}
