use super::*;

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
fn element(e: &Element) -> String {
    match e {
        Element::Scalar(s) => scalar(*s).into(),
        Element::Enum(n) => ident(n),
        Element::Text => "string".into(),
        Element::Pointer(_) => "unsafe.Pointer".into(),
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
        match &v.shape {
            Scalar(s)
            | Sentinel {
                scalar: s,
                enum_name: None,
            } => self.add(&n, scalar(*s), n.clone()),
            Enum { name, scalar: s }
            | Sentinel {
                scalar: s,
                enum_name: Some(name),
            } => self.add(&n, &ident(name), format!("{}({n})", scalar(*s))),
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
            // An erased contiguous record array has no Go stride. Treating it as
            // an array of pointers would pass the wrong memory to the library.
            Slice {
                element: Element::Pointer(_),
                ..
            } if v.c_params[0].1.matches('*').count() == 1 => {
                self.add(&n, "NativeArray", format!("{n}.Data"));
                self.args
                    .push(format!("{}({n}.Len)", native(&v.c_params[1].1)));
            }
            Tagged
                if v.c_params.len() == 2
                    && v.c_params[0].1 == "bool"
                    && v.c_params[1].1 == "const char *" =>
            {
                writeln!(self.setup,"var {n}Ptr unsafe.Pointer; if {n}!=nil {{p,free:=cString(*{n}); defer free(); {n}Ptr=p}}").unwrap();
                self.add(&n, "*string", format!("{n}!=nil"));
                self.args.push(format!("{n}Ptr"));
            }
            Tagged
                if v.c_params.len() == 3
                    && v.c_params[1].1 == "const uint8_t *"
                    && v.c_params[2].1 == "size_t" =>
            {
                self.add(&p(0), native(&v.c_params[0].1), p(0));
                self.array(&n, &Element::Scalar(crate::binding_model::Scalar::U8));
                self.args.push(format!("uintptr(len({n}))"));
            }
            Tagged
                if v.c_params.len() == 3
                    && v.c_params[0].1 == "const char * const *"
                    && v.c_params[1].1 == v.c_params[0].1
                    && v.c_params[2].1 == "size_t" =>
            {
                self.array(&p(0), &Element::Text);
                self.array(&p(1), &Element::Text);
                writeln!(
                    self.setup,
                    "if len({})!=len({}){{panic(\"parallel slices have different lengths\")}}",
                    p(0),
                    p(1)
                )
                .unwrap();
                self.args.push(format!("uintptr(len({}))", p(0)));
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
        Scalar(s)
        | Written(Some(s))
        | Sentinel {
            scalar: s,
            enum_name: None,
        } => (scalar(*s).into(), call.into()),
        Enum { name, .. }
        | Sentinel {
            enum_name: Some(name),
            ..
        } => (ident(name), format!("{}({call})", ident(name))),
        Text { free } => ("string".into(), format!("text({call},{})", release(free))),
        Handle { pointee, free } | List { pointee, free } => {
            let ty = handle(pointee);
            (
                ty.clone(),
                format!("{ty}{{manage({call},{})}}", release(free)),
            )
        }
        BorrowedArray {
            element: Element::Pointer(_),
        } => (
            "NativeArray".into(),
            format!("NativeArray{{Data:{call},Len:count}}"),
        ),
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
    let mut handles = m.handles.keys().cloned().collect::<BTreeSet<_>>();
    for callback in m.functions.values().flat_map(|f| f.callbacks.values()) {
        if callback.kind != Some(CallbackKind::Completion) {
            handles.extend(callback.payloads.values().map(|ty| get_type_name(ty)));
        }
    }
    for h in handles {
        writeln!(
            types,
            "type {} struct{{reference}}",
            handle(&Some(h.clone()))
        )
        .unwrap();
    }
    let mut enums = String::from("package raw\n");
    let mut signed = BTreeSet::new();
    for f in m.functions.values() {
        if let ReturnShape::Sentinel {
            enum_name: Some(n),
            scalar: Scalar::I32,
        } = &f.ret
        {
            signed.insert(n);
        }
        for v in &f.values {
            if let ValueShape::Sentinel {
                enum_name: Some(n),
                scalar: Scalar::I32,
            } = &v.shape
            {
                signed.insert(n);
            }
        }
    }
    for (name, variants) in &m.enums {
        let ty = ident(name);
        writeln!(enums, "type {ty} uint32").unwrap();
        let repr = if signed.contains(name) {
            "int32"
        } else {
            "uint32"
        };
        writeln!(types, "type {ty} {repr}").unwrap();
        for (v, n) in variants {
            let constant = format!("const {ty}{} {ty} = {n}", ident(v));
            writeln!(enums, "{constant}").unwrap();
            writeln!(types, "{constant}").unwrap();
        }
    }
    save(&dir.join("raw"), "enums.go", &enums);
    save(dir, "types.go", &types);
    let mut runtime = include_str!("runtime.go.txt").to_string();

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
    let mut members = BTreeMap::new();
    for f in m.functions.values() {
        for v in &f.values {
            if let ValueShape::VTable { c_type } = &v.shape {
                let table = &f.vtables[&(v.first + 1)];
                assert!(table.values().all(|cb| cb.context == Some(v.first)));
                if let Some(previous) = members.insert(c_type, table) {
                    assert_eq!(previous, table);
                }
            }
        }
    }
    for (name, record) in &header.records {
        let Some(table) = members.get(&format!("const {name} *")) else {
            continue;
        };
        let mut fields = String::new();
        let mut pointers = Vec::new();
        let mut functions = Vec::new();
        for (i, (field, _)) in record.fields.iter().enumerate() {
            let cb = &table[field];
            let id = callbacks.len();
            let (ty, ptr) = callbacks
                .entry(format!("table:{name}:{i}"))
                .or_insert_with(|| trampoline(&mut runtime, id, i, cb));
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
        let mut array_result = None;
        for v in &f.values {
            if let ValueShape::OutValues { elements } = &v.shape
                && elements == &[Element::Text]
                && v.c_params[0].1 == "char * *"
            {
                let n = format!("output{}", v.first);
                let free = f
                    .releases
                    .get(&v.c_params[0].0)
                    .or_else(|| {
                        f.ownership
                            .as_ref()
                            .filter(|o| o.kind == OwnershipKind::Output)?
                            .free
                            .as_ref()
                    })
                    .unwrap_or_else(|| panic!("missing text release for {symbol}"));
                let text_free = format!("raw.{}", ident(free));
                writeln!(call.setup,"var {n}Ptr unsafe.Pointer; defer func(){{s:=optionalText({n}Ptr,{text_free});if {n}!=nil{{*{n}=s}}}}()").unwrap();
                call.add(&n, "**string", format!("unsafe.Pointer(&{n}Ptr)"));
            } else if let Some(Ownership {
                kind: OwnershipKind::Output,
                free: Some(free),
                ..
            }) = &f.ownership
                && v.c_params[0].1 == "void * *"
            {
                let ty = owned_type(m, free);
                let n = format!("output{}", v.first);
                if let ValueShape::OutArray { element, len } = &v.shape {
                    assert!(
                        matches!(f.ret, ReturnShape::Written(None) | ReturnShape::Void)
                            && matches!(element, Element::Pointer(_))
                            && array_result.is_none(),
                        "unsupported owned array result for {symbol}"
                    );
                    // C fills a zeroed array of native addresses. Go ownership metadata
                    // must never be part of that buffer, even for an early return.
                    writeln!(call.setup, "var {n} [{len}]unsafe.Pointer").unwrap();
                    call.args.push(format!("unsafe.Pointer(&{n})"));
                    array_result = Some((
                        format!("[{len}]{ty}"),
                        format!(
                            "for i,p:=range {n} {{ values[i]={ty}{{manage(p,raw.{})}} }}",
                            ident(free)
                        ),
                    ));
                } else if matches!(v.shape, ValueShape::OutValues { .. }) {
                    // Legacy descriptions omit the capacity.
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
                let end = v.first + v.c_params.len();
                let group = f.callbacks.range(v.first..end);
                let mut values = Vec::new();
                for (i, (&position, cb)) in group.enumerate() {
                    assert_eq!(position, v.first + i);
                    assert_eq!(cb.kind, Some(kind));
                    let sig = &cb.signature;
                    let key = format!(
                        "{i}:{kind:?}:{sig:?}:{:?}:{:?}",
                        cb.context_argument, cb.payloads
                    );
                    let id = callbacks.len();
                    let (ty, ptr) = callbacks
                        .entry(key)
                        .or_insert_with(|| trampoline(&mut runtime, id, i, cb));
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
                let callback = &f.callbacks[&v.first];
                assert_eq!(callback.context, Some(call.args.len()));
                call.args.push(format!("{ctx}.ptr"));
                match kind {
                    CallbackKind::Retained => {
                        assert_eq!(callback.release, Some(call.args.len()));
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
        let (ty, body) = if let Some((ty, adopt)) = array_result {
            let body = format!("{invoke}\nvar values {ty}\n{adopt}\nreturn values");
            (ty, body)
        } else {
            result(&f.ret, &invoke)
        };
        writeln!(
            src,
            "func {name}({}) {ty} {{\n{}{body}\n}}",
            call.decl.join(", "),
            call.setup
        )
        .unwrap();
    }
    optionals(m, &mut files);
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
    sig: &CallbackSignature,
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
        ..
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

fn trampoline(out: &mut String, id: usize, index: usize, cb: &ModelCallback) -> (String, String) {
    let sig = &cb.signature;
    let kind = cb.kind.unwrap();
    let ctx = cb.context_argument.expect("callback context");
    assert_eq!(sig.params[ctx], "void *");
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
        // Completions transfer ownership through their separate wrapper.
        // Other typed payloads are valid only during the callback.
        if kind != CallbackKind::Completion
            && let Some(payload) = cb.payloads.get(&i)
        {
            let ty = handle(&Some(get_type_name(payload)));
            args.push(format!("{ty}{{manage(v{i},nil)}}"));
            types.push(ty);
        } else if i != ctx {
            args.push(cast(t, &format!("v{i}"), false));
            types.push(native(t).to_string());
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
// Preserve each individual accessor, and add paired accessors using *T.
// A nil input clears the field. A nil result means the field was absent.
fn optionals(m: &BindingModel, files: &mut BTreeMap<&str, String>) {
    let mut count = 0;
    for fields in m.records.values() {
        for roles in fields.values() {
            let (Some(has), Some(get), Some(set), Some(clear)) = (
                roles.get("has"),
                roles.get("get"),
                roles.get("set"),
                roles.get("clear"),
            ) else {
                continue;
            };
            let g = &m.functions[get];
            let s = &m.functions[set];
            let owner = match &g.values[0].shape {
                ValueShape::Handle {
                    pointee: Some(n), ..
                } => handle(&Some(n.clone())),
                _ => "unsafe.Pointer".into(),
            };
            let src = files
                .get_mut(g.section.as_deref().unwrap_or_default())
                .unwrap();
            let (get, set, clear, has) = (ident(get), ident(set), ident(clear), ident(has));
            let (ty, read) = match (&g.ret, g.values.get(1).map(|v| &v.shape)) {
                (ReturnShape::Scalar(Scalar::Bool), Some(ValueShape::OutValues { elements }))
                    if elements.len() == 1 =>
                {
                    let ty = element(&elements[0]);
                    (
                        ty.clone(),
                        format!("var value {ty}; if !{get}(owner,&value){{return nil}}"),
                    )
                }
                (
                    ReturnShape::Scalar(Scalar::Bool),
                    Some(ValueShape::Buffer { element: e, .. }),
                ) => {
                    let ty = element(e);
                    (
                        ty.clone(),
                        format!("var value {ty}; if !{get}(owner,&value){{return nil}}"),
                    )
                }
                (ReturnShape::Scalar(Scalar::Bool), Some(ValueShape::Slice { element: e, .. }))
                    if matches!(
                        g.values.get(2).map(|v| &v.shape),
                        Some(ValueShape::Buffer {
                            element: Element::Scalar(Scalar::Usize),
                            ..
                        })
                    ) =>
                {
                    let ty = format!("[]{}", element(e));
                    (
                        ty.clone(),
                        format!(
                            "var count uintptr; if !{get}(owner,nil,&count){{return nil}}; value:=make({ty},count); if !{get}(owner,value,&count)||count!=uintptr(len(value)){{return nil}}"
                        ),
                    )
                }
                (ReturnShape::Text { .. }, None) => {
                    ("string".into(), format!("value:={get}(owner)"))
                }
                (ReturnShape::Handle { pointee, .. }, None) => {
                    (handle(pointee), format!("value:={get}(owner)"))
                }
                _ => continue,
            };
            if s.values.len() != 2 {
                continue;
            }
            let arg = match &s.values[1].shape {
                ValueShape::Scalar(x) if scalar(*x) != ty => format!("{}(*value)", scalar(*x)),
                ValueShape::Enum { name, .. } if ident(name) != ty => {
                    format!("{}(*value)", ident(name))
                }
                ValueShape::Handle {
                    pointee: Some(n), ..
                } if handle(&Some(n.clone())) != ty => continue,
                _ => "*value".into(),
            };
            writeln!(src,"func {get}Optional(owner {owner}) *{ty} {{ if !{has}(owner){{return nil}}; {read}; return &value }}").unwrap();
            writeln!(src,"func {set}Optional(owner {owner},value *{ty}) bool {{if value==nil{{return {clear}(owner)}};return {set}(owner,{arg})}}").unwrap();
            count += 1;
        }
    }
    eprintln!("Go: {count} optional field pairs");
}
