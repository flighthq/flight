use super::*;
use crate::ffi_surface::FfiSignature;

fn handle(name: &Option<String>) -> String {
    match name {
        Some(n) => format!("Handle{}", ident(&n.replace('[', "Array"))),
        None => "HandleOpaque".into(),
    }
}
fn release(f: &Option<String>) -> String {
    f.as_ref()
        .map_or("nil".into(), |n| format!("raw.{}", ident(n)))
}
fn element(e: &Element) -> &'static str {
    match e {
        Element::Scalar(s) => scalar(*s),
        Element::Text => "string",
        Element::Pointer(_) => "unsafe.Pointer",
    }
}
#[derive(Default)]
struct Call {
    decl: Vec<String>,
    setup: String,
    args: Vec<String>,
}
impl Call {
    fn add(&mut self, n: &str, t: &str, arg: String) {
        self.decl.push(format!("{n} {t}"));
        self.args.push(arg);
    }
    fn array(&mut self, n: &str, e: &Element) {
        let ty = format!("[]{}", element(e));
        if *e == Element::Text {
            writeln!(self.setup, "{n}Ptr,{n}Free:=cStrings({n}); defer {n}Free()").unwrap();
            self.add(n, &ty, format!("{n}Ptr"));
        } else {
            self.add(n, &ty, format!("unsafe.Pointer(unsafe.SliceData({n}))"));
        }
    }
    fn value(&mut self, v: &ModelValue) {
        use ValueShape::*;
        let n = format!("a{}{}", v.first, ident(&v.name));
        let p = |i: usize| format!("a{}{}", v.first + i, ident(&v.c_params[i].0));
        if let [(.., t)] = v.c_params.as_slice()
            && matches!(v.shape, Handle { .. })
            && let Some(s) = get_scalar(t)
        {
            self.add(&n, scalar(s), n.clone());
            return;
        }
        match &v.shape {
            Scalar(s) | Sentinel { scalar: s, .. } => self.add(&n, scalar(*s), n.clone()),
            Enum { name, scalar: s } => self.add(&n, &ident(name), format!("{}({n})", scalar(*s))),
            Text => {
                writeln!(self.setup, "{n}Ptr,{n}Free:=cString({n}); defer {n}Free()").unwrap();
                self.add(&n, "string", format!("{n}Ptr"));
            }
            Handle {
                pointee: Some(_), ..
            }
            | ListHandle { .. }
            | Taken { .. } => {
                let (name, method) = match &v.shape {
                    Taken { pointee } => (pointee, "take"),
                    Handle { pointee, .. } | ListHandle { pointee } => (pointee, "Pointer"),
                    _ => unreachable!(),
                };
                self.add(&n, &handle(name), format!("{n}.{method}()"));
            }
            Slice { element, .. } => {
                self.array(&n, element);
                self.args
                    .push(format!("{}(len({n}))", native(&v.c_params[1].1)));
            }
            ParallelSlices { elements, .. } => {
                for (i, e) in elements.iter().enumerate() {
                    self.array(&p(i), e);
                    if i > 0 {
                        writeln!(self.setup,"if len({})!=len({}) {{panic(\"parallel slices have different lengths\")}}",p(i),p(0)).unwrap();
                    }
                }
                self.args.push(format!(
                    "{}(len({}))",
                    native(&v.c_params.last().unwrap().1),
                    p(0)
                ));
            }
            OutLength => {
                self.setup.push_str("var count uintptr\n");
                self.args.push("unsafe.Pointer(&count)".into());
            }
            Buffer { element: e, .. } => self.add(
                &n,
                &format!("*{}", element(e)),
                format!("unsafe.Pointer({n})"),
            ),
            OutValues { elements } => {
                for (i, e) in elements.iter().enumerate() {
                    let ty = if *e == Element::Text {
                        "unsafe.Pointer".to_string()
                    } else {
                        format!("*{}", element(e))
                    };
                    self.add(&p(i), &ty, format!("unsafe.Pointer({})", p(i)));
                }
            }
            _ => {
                for (i, (_, t)) in v.c_params.iter().enumerate() {
                    self.add(&p(i), native(t), p(i));
                }
            }
        }
    }
}
fn result(r: &ReturnShape, call: &str) -> (String, String) {
    use ReturnShape::*;
    let (ty, expr) = match r {
        Void | Completion | Written(None) => return (String::new(), call.into()),
        Scalar(s) | Written(Some(s)) | Sentinel { scalar: s, .. } => {
            (scalar(*s).into(), call.into())
        }
        Enum { name, .. } => (ident(name), format!("{}({call})", ident(name))),
        Text { free } => ("string".into(), format!("text({call},{})", release(free))),
        Handle { pointee, free } | List { pointee, free } => {
            let ty = handle(pointee);
            (
                ty.clone(),
                format!("{ty}{{manage({call},{})}}", release(free)),
            )
        }
        BorrowedArray { element: e } => {
            let ty = element(e);
            (
                format!("[]{ty}"),
                format!("unsafe.Slice((*{ty})({call}),count)"),
            )
        }
    };
    (ty, format!("return {expr}"))
}
pub(super) fn generate(
    dir: &Path,
    module: &str,
    m: &BindingModel,
    header: &crate::c_layout::HeaderTypes,
) {
    let mut files = BTreeMap::new();
    let mut types = String::from("package flight\n");
    types.push_str("type HandleOpaque struct{reference}\n");
    for h in m.handles.keys() {
        writeln!(
            types,
            "type {} struct{{reference}}",
            handle(&Some(h.clone()))
        )
        .unwrap();
    }
    let mut enums = String::from("package raw\n");
    for (name, variants) in &m.enums {
        let ty = ident(name);
        writeln!(enums, "type {ty} uint32").unwrap();
        writeln!(types, "type {ty} uint32").unwrap();
        for (v, n) in variants {
            let constant = format!("const {ty}{} {ty} = {n}", ident(v));
            writeln!(enums, "{constant}").unwrap();
            writeln!(types, "{constant}").unwrap();
        }
    }
    save(&dir.join("raw"), "enums.go", &enums);
    save(dir, "types.go", &types);
    let mut runtime = include_str!("runtime.go.txt").to_string();
    let signatures = get_callback_signatures(m);
    let text_frees = m
        .functions
        .values()
        .filter_map(|f| match &f.ret {
            ReturnShape::Text { free: Some(name) } => Some(name),
            _ => None,
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(text_frees.len(), 1, "ambiguous C string ownership");
    let text_free = format!("raw.{}", ident(text_frees.first().unwrap()));
    let mut callbacks = BTreeMap::new();
    let mut tables = BTreeMap::new();
    for (name, record) in &header.records {
        if !record
            .fields
            .iter()
            .all(|(_, t)| get_callback_signature(t).is_some())
        {
            continue;
        }
        let mut fields = String::new();
        let mut pointers = Vec::new();
        let mut functions = Vec::new();
        for (i, (field, t)) in record.fields.iter().enumerate() {
            let sig = get_callback_signature(t).unwrap();
            let sig = FfiSignature {
                ret: sig.ret,
                params: sig.params,
            };
            let id = callbacks.len();
            let (ty, ptr) = callbacks
                .entry(format!("table:{name}:{i}"))
                .or_insert_with(|| trampoline(&mut runtime, id, i, &sig, CallbackKind::Borrowed));
            let field = ident(field);
            writeln!(fields, "{field} {ty}").unwrap();
            pointers.push(format!("{field}:{ptr}()"));
            functions.push(format!("table.{field}"));
        }
        let src = format!(
            "{}package flight\ntype {name} struct{{\n{fields}}}\n",
            guarded(record.section.as_deref().unwrap_or_default())
        );
        save(dir, &format!("table{name}.go"), &src);
        tables.insert(
            format!("const {name} *"),
            (name, pointers.join(","), functions.join(",")),
        );
    }
    for (symbol, f) in &m.functions {
        let section = f.section.as_deref().unwrap_or_default();
        let src = files.entry(section).or_insert_with(|| {
            format!(
                "{}package flight\nimport (\"unsafe\"; \"{module}/raw\")\nvar _ unsafe.Pointer\n",
                guarded(section)
            )
        });
        // Explicit typed deallocators share the same once-only release as Close.
        if let [v] = f.values.as_slice()
            && let ValueShape::Handle {
                pointee: Some(n), ..
            }
            | ValueShape::ListHandle { pointee: Some(n) } = &v.shape
            && m.handles.get(n).is_some_and(|h| h.frees.contains(symbol))
            && matches!(f.ret, ReturnShape::Void)
        {
            writeln!(
                src,
                "func {}(value {}) {{ value.Close() }}",
                ident(symbol),
                handle(&Some(n.clone()))
            )
            .unwrap();
            continue;
        }
        let mut call = Call::default();
        let mut refused = String::new();
        for v in &f.values {
            if let ValueShape::OutValues { elements } = &v.shape
                && elements == &[Element::Text]
                && v.c_params[0].1 == "char * *"
            {
                let n = format!("output{}", v.first);
                writeln!(call.setup,"var {n}Ptr unsafe.Pointer; defer func(){{s:=optionalText({n}Ptr,{text_free});if {n}!=nil{{*{n}=s}}}}()").unwrap();
                call.add(&n, "**string", format!("unsafe.Pointer(&{n}Ptr)"));
            } else if let Some(Ownership {
                kind: OwnershipKind::Output,
                free: Some(free),
            }) = &f.ownership
                && v.c_params[0].1 == "void * *"
            {
                let ty = owned_type(m, free);
                let n = format!("output{}", v.first);
                if matches!(v.shape, ValueShape::OutValues { .. }) {
                    // A caller-provided pointer keeps this visibly unsafe until the
                    // description supplies the required fixed array capacity.
                    call.add(&n, "unsafe.Pointer", n.clone());
                } else {
                    writeln!(call.setup,"var {n}Ptr unsafe.Pointer; defer func(){{value:={ty}{{manage({n}Ptr,raw.{})}};if {n}!=nil{{*{n}=value}}else{{value.Close()}}}}()",ident(free)).unwrap();
                    call.add(&n, &format!("*{ty}"), format!("unsafe.Pointer(&{n}Ptr)"));
                }
            } else if let ValueShape::VTable { c_type } = &v.shape {
                let (name, pointers, functions) = &tables[c_type];
                call.decl.push(format!("table {name}"));
                writeln!(call.setup,"ctx:=saveCallbacks(nil,{functions}); defer ctx.drop()\nslots:=raw.{name}{{{pointers}}}").unwrap();
                call.args
                    .extend(["ctx.ptr".into(), "unsafe.Pointer(&slots)".into()]);
            } else if let ValueShape::Handle {
                pointee: Some(name),
                ..
            } = &v.shape
                && header.records.contains_key(name)
            {
                let n = format!("a{}", v.first);
                call.add(&n, &format!("*raw.{name}"), format!("unsafe.Pointer({n})"));
            } else if let ValueShape::Callback { kind, .. } = v.shape {
                let count = v.c_params.len() - if kind == CallbackKind::Retained { 2 } else { 1 };
                let mut values = Vec::new();
                for i in 0..count {
                    let sig = &signatures[&(symbol.clone(), v.first + i)];
                    let key = format!("{i}:{kind:?}:{sig:?}");
                    let id = callbacks.len();
                    let (ty, ptr) = callbacks
                        .entry(key)
                        .or_insert_with(|| trampoline(&mut runtime, id, i, sig, kind));
                    let n = format!("a{}Callback", v.first + i);
                    if kind == CallbackKind::Completion {
                        let (typed, wrapper) = completion(m, f, sig, &n, &text_free);
                        call.add(&n, &typed, format!("{ptr}()"));
                        values.push(wrapper);
                    } else {
                        call.add(&n, ty, format!("{ptr}()"));
                        values.push(n);
                    }
                }
                let ctx = format!("ctx{}", v.first);
                let mut hook = "nil".to_owned();
                if kind == CallbackKind::Retained {
                    hook = format!("released{}", v.first);
                    call.decl.push(format!("{hook} func()"));
                }
                writeln!(
                    call.setup,
                    "{ctx}:=saveCallbacks({hook},{})",
                    values.join(",")
                )
                .unwrap();
                call.args.push(format!("{ctx}.ptr"));
                match kind {
                    CallbackKind::Retained => {
                        call.args.push("releasePointer()".into());
                        if matches!(f.ret, ReturnShape::Handle { .. }) {
                            writeln!(refused, "{ctx}.drop()").unwrap();
                        }
                    }
                    CallbackKind::Borrowed => writeln!(call.setup, "defer {ctx}.drop()").unwrap(),
                    CallbackKind::Completion => {}
                }
            } else {
                call.value(v);
            }
        }
        assert_eq!(call.args.len(), params(f).count(), "{symbol}");
        let name = ident(symbol);
        let mut invoke = format!("raw.{name}({})", call.args.join(", "));
        if !refused.is_empty() {
            writeln!(call.setup, "res:={invoke}\nif res==nil{{{refused}}}").unwrap();
            invoke = "res".into();
        }
        let (ty, body) = result(&f.ret, &invoke);
        writeln!(
            src,
            "func {name}({}) {ty} {{\n{}{body}\n}}",
            call.decl.join(", "),
            call.setup
        )
        .unwrap();
    }
    for (section, src) in files {
        save(dir, &format!("api{section}.go"), &src);
    }
    runtime.push_str("func releasePointer()unsafe.Pointer{return C.flightGoRelease}\n");
    save(dir, "runtime.go", &runtime);
}
// Owned pointer payloads carry the type accepted by their deallocator, even
// when the ABI spells every completion as void (*)(void *, void *, char *).
fn owned_type(m: &BindingModel, free: &str) -> String {
    match &m.functions[free].values[0].shape {
        ValueShape::Handle { pointee, .. } | ValueShape::ListHandle { pointee } => handle(pointee),
        shape => panic!("unrecognized release parameter {free}: {shape:?}"),
    }
}
fn completion(
    m: &BindingModel,
    f: &ModelFunction,
    sig: &FfiSignature,
    n: &str,
    text_free: &str,
) -> (String, String) {
    let [ctx, payload, error] = sig.params.as_slice() else {
        panic!("unsupported completion {sig:?}")
    };
    assert!(ctx == "void *" && error == "char *");
    let (ty, arg) = if let Some(Ownership {
        kind: OwnershipKind::Callback,
        free: Some(free),
    }) = &f.ownership
    {
        if payload == "char *" {
            ("string".into(), format!("text(value,raw.{})", ident(free)))
        } else {
            let ty = owned_type(m, free);
            (
                ty.clone(),
                format!("{ty}{{manage(value,raw.{})}}", ident(free)),
            )
        }
    } else {
        (native(payload).to_string(), "value".into())
    };
    let wrapper = format!(
        "func(value {}, diagnostic unsafe.Pointer) {{ {n}({arg},optionalText(diagnostic,{text_free})) }}",
        native(payload)
    );
    (format!("func({ty}, *string)"), wrapper)
}

fn trampoline(
    out: &mut String,
    id: usize,
    index: usize,
    sig: &FfiSignature,
    kind: CallbackKind,
) -> (String, String) {
    let ctx = sig
        .params
        .iter()
        .position(|p| p == "void *")
        .expect("callback context");
    let mut decl = Vec::new();
    let mut args = Vec::new();
    let mut types = Vec::new();
    let cgo = |t: &str| {
        if get_scalar(t).is_some() {
            format!("C.{t}")
        } else {
            native(t).into()
        }
    };
    for (i, t) in sig.params.iter().enumerate() {
        decl.push(format!("v{i} {}", cgo(t)));
        if i != ctx {
            args.push(cast(t, &format!("v{i}"), false));
            types.push(native(t));
        }
    }
    let ty = format!("func({}) {}", types.join(","), native(&sig.ret));
    let name = format!("flightGoCallback{id}");
    let ptr = format!("callbackPointer{id}");
    let declaration = format!(
        "extern {} {name}({});\n",
        abi(&sig.ret),
        sig.params
            .iter()
            .map(|t| abi(t))
            .collect::<Vec<_>>()
            .join(",")
    );
    out.insert_str(out.find("*/").unwrap(), &declaration);
    writeln!(
        out,
        "\n//export {name}\nfunc {name}({}) {} {{",
        decl.join(","),
        cgo(&sig.ret)
    )
    .unwrap();
    if kind == CallbackKind::Completion {
        writeln!(out, "defer flightGoRelease(v{ctx})").unwrap();
    }
    let call = cast(
        &sig.ret,
        &format!("callback(v{ctx},{index}).({ty})({})", args.join(",")),
        true,
    );
    let ret = if sig.ret == "void" { "" } else { "return " };
    writeln!(
        out,
        "{ret}{call}\n}}\nfunc {ptr}() unsafe.Pointer {{return C.{name}}}"
    )
    .unwrap();
    (ty, ptr)
}
