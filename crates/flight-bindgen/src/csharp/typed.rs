use super::*;

struct Context<'a> {
    names: &'a BTreeMap<String, String>,
    slots: BTreeMap<String, usize>,
    handles: BTreeMap<String, String>,
    frees: BTreeMap<String, String>,
    callbacks: BTreeMap<String, (String, String)>,
    tables: BTreeMap<String, String>,
    text_free: Option<usize>,
}

fn managed(ty: &str) -> String {
    if ty == "bool" {
        "bool".into()
    } else if ty.contains('*') {
        "nint".into()
    } else {
        raw_type(ty)
    }
}

fn element(ty: &Element) -> String {
    match ty {
        Element::Scalar(s) => scalar(*s).into(),
        Element::Enum(name) => pascal(name),
        Element::Text => "string?".into(),
        Element::Pointer(_) => "nint".into(),
    }
}

fn binding(value: &ValueShape) -> Option<&String> {
    match value {
        ValueShape::Handle { pointee, .. }
        | ValueShape::ListHandle { pointee }
        | ValueShape::Taken { pointee } => pointee.as_ref(),
        _ => None,
    }
}

pub fn generate(
    model: &BindingModel,
    names: &BTreeMap<String, String>,
    prelude: &str,
) -> Result<String, String> {
    let mut out = prelude.to_owned();
    out.push_str(include_str!("runtime.cs.in"));
    let mut cx = Context {
        names,
        slots: names
            .keys()
            .cloned()
            .enumerate()
            .map(|(i, s)| (s, i))
            .collect(),
        handles: BTreeMap::new(),
        frees: BTreeMap::new(),
        callbacks: BTreeMap::new(),
        tables: BTreeMap::new(),
        text_free: None,
    };
    let mut used = BTreeSet::new();
    let mut owned = BTreeSet::new();
    // Some payload types occur only inside a callback. Give those the same
    // distinct, non-owning tokens as handles lent to ordinary calls.
    let mut types: BTreeSet<_> = model.handles.keys().cloned().collect();
    for f in model.functions.values() {
        for callback in f.callbacks.values() {
            types.extend(callback.payloads.values().map(|ty| get_type_name(ty)));
        }
    }
    for ty in &types {
        let mut name = format!("{}Handle", pascal(ty));
        if !used.insert(name.clone()) {
            name = format!("{}_{}", name, used.len());
            used.insert(name.clone());
        }
        cx.handles.insert(ty.clone(), name);
        if model.handles.get(ty).is_some_and(|h| !h.frees.is_empty()) {
            owned.insert(ty.clone());
        }
    }
    for f in model.functions.values() {
        if let ReturnShape::Text { free: Some(free) } = &f.ret {
            let id = cx.slots[free];
            if cx.text_free.replace(id).is_some_and(|old| old != id) {
                return Err("inconsistent string release functions".into());
            }
        }
        if let Some(free) = f.ownership.as_ref().and_then(|o| o.free.as_ref()) {
            let release = &model.functions[free];
            if release.c_ret != "void"
                || release.values.len() != 1
                || !release.values[0].c_params[0].1.ends_with('*')
            {
                return Err(format!(
                    "{free}: ownership requires a unary pointer release"
                ));
            }
            let ty = binding(&release.values[0].shape);
            if let Some(t) = ty {
                owned.insert(t.clone());
            }
            cx.frees.insert(
                free.clone(),
                ty.map(|k| cx.handles[k].clone()).unwrap_or_default(),
            );
        }
    }
    for (ty, name) in &cx.handles {
        let disposable = owned.contains(ty);
        writeln!(out,"public readonly struct {name}{}\n{{\n    internal readonly Token Token;\n    internal {name}(Token token) => Token = token;\n    public bool IsNull => Token.Value == 0;",if disposable{" : IDisposable"}else{""}).unwrap();
        if disposable {
            out.push_str("    public void Dispose() => Token.Dispose();\n");
        }
        out.push_str("}\n");
    }
    out.push_str("public sealed unsafe partial class Api\n{\n");
    if let Some(i) = cx.text_free {
        writeln!(
            out,
            r#"    private string? TakeString(nint p)
    {{
        using var lifetime = new Token(p, Raw, {i});
        return Marshal.PtrToStringUTF8(p);
    }}"#
        )
        .unwrap();
    }
    for (symbol, f) in &model.functions {
        if cx.frees.contains_key(symbol) {
            continue;
        }
        let code = cx.method(symbol, f)?;
        guarded(&mut out, f.section.as_deref(), &code);
    }
    for fields in model.records.values() {
        for roles in fields.values() {
            let (Some(get), Some(set), Some(clear), Some(has)) = (
                roles.get("get"),
                roles.get("set"),
                roles.get("clear"),
                roles.get("has"),
            ) else {
                continue;
            };
            let getter = &model.functions[get];
            let Some((receiver, outputs)) = getter.values.split_first() else {
                continue;
            };
            let Some(handle) = binding(&receiver.shape) else {
                continue;
            };
            let owner = &cx.handles[handle];
            let (get, set, clear, has) = (&names[get], &names[set], &names[clear], &names[has]);
            let (ty, read) = match (&getter.ret, outputs) {
                (ReturnShape::Text { .. }, []) => {
                    // string? already represents the nullable read.
                    guarded(
                        &mut out,
                        getter.section.as_deref(),
                        &format!(
                            "    public bool {set}OrClear({owner} record, string? value) => value is null ? {clear}(record) : {set}(record, value);"
                        ),
                    );
                    continue;
                }
                (
                    ReturnShape::Handle {
                        pointee: Some(t), ..
                    },
                    [],
                ) => {
                    let ty = cx.handles[t].clone();
                    let read = format!(
                        "public {ty}? {get}OrNull({owner} record) => {has}(record) ? {get}(record) : null;"
                    );
                    (ty, read)
                }
                (
                    _,
                    [
                        ModelValue {
                            shape: ValueShape::OutValues { elements },
                            ..
                        },
                    ],
                ) => {
                    let [elem] = elements.as_slice() else {
                        continue;
                    };
                    let ty = match elem {
                        Element::Scalar(Scalar::Bool) => "bool".to_owned(),
                        Element::Scalar(_) | Element::Enum(_) => element(elem),
                        _ => continue,
                    };
                    let read = format!(
                        "public {ty}? {get}({owner} record) => {get}(record, out var value) ? value : null;"
                    );
                    (ty, read)
                }
                (
                    _,
                    [
                        ModelValue {
                            shape:
                                ValueShape::Buffer {
                                    element: Element::Scalar(s),
                                    mutable: true,
                                },
                            ..
                        },
                    ],
                ) => {
                    let ty = scalar(*s);
                    let read = format!(
                        "public {ty}? {get}({owner} record) {{ Span<{ty}> value = stackalloc {ty}[1]; return {get}(record, value) ? value[0] : null; }}"
                    );
                    (ty.to_owned(), read)
                }
                (
                    _,
                    [
                        ModelValue {
                            shape:
                                ValueShape::Slice {
                                    element: Element::Scalar(s),
                                    mutable: true,
                                },
                            ..
                        },
                        ModelValue {
                            shape:
                                ValueShape::Buffer {
                                    element: Element::Scalar(Scalar::Usize),
                                    mutable: true,
                                },
                            ..
                        },
                    ],
                ) => {
                    let ty = scalar(*s);
                    guarded(
                        &mut out,
                        getter.section.as_deref(),
                        &format!(
                            "    public nuint? {get}({owner} record, Span<{ty}> destination) {{ Span<nuint> length = stackalloc nuint[1]; return {get}(record, destination, length) ? length[0] : null; }}\n    public bool {set}OrClear({owner} record, {ty}[]? values) => values is null ? {clear}(record) : {set}(record, values.AsSpan());"
                        ),
                    );
                    continue;
                }
                _ => continue,
            };
            guarded(
                &mut out,
                getter.section.as_deref(),
                &format!(
                    "    {read}\n    public bool {set}({owner} record, {ty}? value) => value.HasValue ? {set}(record, value.Value) : {clear}(record);"
                ),
            );
        }
    }
    for table in cx.tables.values() {
        out.push_str(table);
    }
    for (_, (_, code)) in cx.callbacks {
        out.push_str(&code);
    }
    out.push_str("}\n");
    Ok(out)
}

#[derive(Default)]
struct Call {
    args: Vec<String>,
    params: Vec<String>,
    before: String,
    pins: String,
    after: String,
    cleanup: String,
    optional: Vec<String>,
}

impl Call {
    fn group(&mut self, v: &ModelValue, mut slots: BTreeMap<usize, String>) -> Result<(), String> {
        for pos in v.first..v.first + v.c_params.len() {
            self.args.push(
                slots
                    .remove(&pos)
                    .ok_or_else(|| format!("{}: missing callback group position {pos}", v.name))?,
            );
        }
        Ok(())
    }

    fn span(&mut self, name: &str, c_type: &str, elem: &Element, mutable: bool) {
        let kind = if mutable { "Span" } else { "ReadOnlySpan" };
        let ty = element(elem);
        self.params.push(format!("{kind}<{ty}> {name}"));
        if elem == &Element::Text {
            writeln!(
                self.before,
                "        using var s{name} = new Strings({name});"
            )
            .unwrap();
            writeln!(
                self.pins,
                "        fixed (nint* p{name} = s{name}.Pointers)"
            )
            .unwrap();
        } else {
            writeln!(self.pins, "        fixed ({ty}* p{name} = {name})").unwrap();
        }
        self.args.push(format!("({})p{name}", raw_type(c_type)));
    }
}

impl Context<'_> {
    fn method(&mut self, symbol: &str, f: &ModelFunction) -> Result<String, String> {
        let mut c = Call::default();
        let mut length = None;
        let mut used = BTreeSet::new();
        let release = f.ownership.as_ref().and_then(|o| o.free.as_ref());
        for v in &f.values {
            let mut n = format!("arg{}", pascal(&v.name));
            if !used.insert(n.clone()) {
                n = format!("{n}_{}", v.first);
            }
            let ct = &v.c_params[0].1;
            let raw = raw_type(ct);
            let start = c.args.len();
            match &v.shape {
                ValueShape::Scalar(Scalar::Bool) => {
                    c.params.push(format!("bool {n}"));
                    c.args.push(format!("(byte)({n} ? 1 : 0)"));
                }
                ValueShape::Enum { name, .. } if !name.is_empty() => {
                    c.params.push(format!("{} {n}", pascal(name)));
                    c.args.push(format!("({raw}){n}"));
                }
                ValueShape::Tagged
                    if v.c_params.len() == 2
                        && ct == "bool"
                        && v.c_params[1].1 == "const char *" =>
                {
                    c.params.push(format!("string? {n}"));
                    writeln!(c.before, "        using var s{n} = new Utf8({n});").unwrap();
                    c.args.push(format!("(byte)({n} == null ? 0 : 1)"));
                    c.args.push(format!("(byte*)s{n}.Pointer"));
                }
                ValueShape::Text => {
                    c.params.push(format!("string? {n}"));
                    writeln!(c.before, "        using var s{n} = new Utf8({n});").unwrap();
                    c.args.push(format!("({raw})s{n}.Pointer"));
                }
                // A contiguous slice of opaque records has no managed stride.
                // Preserve the native address and element count as separate arguments.
                ValueShape::Slice { element, mutable }
                    if !matches!(element, Element::Pointer(_)) =>
                {
                    c.span(&n, ct, element, *mutable);
                    c.args
                        .push(format!("({}){n}.Length", raw_type(&v.c_params[1].1)));
                }
                ValueShape::Buffer { element, mutable } => c.span(&n, ct, element, *mutable),
                ValueShape::ParallelSlices { elements, mutable } => {
                    for (i, e) in elements.iter().enumerate() {
                        let id = format!("{n}{i}");
                        if i > 0 {
                            writeln!(c.before,"        if ({id}.Length != {n}0.Length) throw new ArgumentException(\"Parallel spans must have equal lengths.\");").unwrap();
                        }
                        c.span(&id, &v.c_params[i].1, e, *mutable);
                    }
                    c.args.push(format!(
                        "({}){n}0.Length",
                        raw_type(&v.c_params.last().unwrap().1)
                    ));
                }
                ValueShape::OutLength
                    if matches!(
                        f.ret,
                        ReturnShape::BorrowedArray {
                            element: Element::Scalar(_)
                        }
                    ) =>
                {
                    writeln!(c.before, "        nuint len = 0;").unwrap();
                    c.args.push(format!("({raw})&len"));
                    length = Some("len");
                }
                ValueShape::VTable { c_type } => {
                    self.table(&mut c, f, v, &n, c_type)?;
                }
                ValueShape::Callback { kind, .. } => {
                    self.callback(&mut c, f, v, &n, *kind, release)?;
                    if *kind == CallbackKind::Retained && f.c_ret.ends_with('*') {
                        writeln!(c.after, "            if (result == null) root{n}?.Drop();")
                            .unwrap();
                    }
                }
                shape if binding(shape).is_some() && ct.contains('*') => {
                    let name = &self.handles[binding(shape).unwrap()];
                    c.params.push(format!("{name} {n}"));
                    let get = if matches!(shape, ValueShape::Taken { .. }) {
                        "Take()"
                    } else {
                        "Value"
                    };
                    c.args.push(format!("({raw}){n}.Token.{get}"));
                }
                ValueShape::Untyped
                    if ct == "void * *"
                        && f.ownership
                            .as_ref()
                            .is_some_and(|o| o.kind == OwnershipKind::Output)
                        && release.is_some_and(|s| !self.frees[s].is_empty()) =>
                {
                    let free = release.unwrap();
                    let ty = &self.frees[free];
                    c.params.push(format!("out {ty} {n}"));
                    writeln!(c.before, "        nint p{n} = 0;").unwrap();
                    c.args.push(format!("({raw})&p{n}"));
                    writeln!(
                        c.after,
                        "            {n} = new {ty}(new Token(p{n}, Raw, {}));",
                        self.slots[free]
                    )
                    .unwrap();
                }
                ValueShape::OutValues { elements }
                    if elements.iter().all(|e| !matches!(e, Element::Pointer(_))) =>
                {
                    for (i, (e, (_, t))) in elements.iter().zip(&v.c_params).enumerate() {
                        let id = if elements.len() == 1 {
                            n.clone()
                        } else {
                            format!("{n}{i}")
                        };
                        let ty = element(e);
                        let (public, local, expr) = match e {
                            Element::Text => ("string?", "nint", format!("TakeString(p{id})")),
                            Element::Scalar(Scalar::Bool) => {
                                ("bool", "byte", format!("p{id} != 0"))
                            }
                            _ => (ty.as_str(), ty.as_str(), format!("p{id}")),
                        };
                        c.params.push(format!("out {public} {id}"));
                        writeln!(c.before, "        {local} p{id} = default;").unwrap();
                        c.args.push(format!("({})&p{id}", raw_type(t)));
                        writeln!(c.after, "            {id} = {expr};").unwrap();
                    }
                }
                _ => {
                    for (i, (_, t)) in v.c_params.iter().enumerate() {
                        let name = if v.c_params.len() == 1 {
                            n.clone()
                        } else {
                            format!("{n}{i}")
                        };
                        let ty = raw_type(t);
                        c.params.push(format!("{ty} {name}"));
                        c.args.push(name);
                    }
                }
            }
            if c.args.len() - start != v.c_params.len() {
                return Err(format!("{symbol}: unsupported parameter {v:?}"));
            }
        }
        c.params.extend(c.optional);
        let name = &self.names[symbol];
        let call = format!("Raw.{name}({})", c.args.join(", "));
        let (ret, expr) = match &f.ret {
            ReturnShape::Handle {
                pointee: Some(t),
                free,
            }
            | ReturnShape::List {
                pointee: Some(t),
                free,
            } => {
                let ty = self.handles[t].clone();
                let owner = free
                    .as_ref()
                    .map(|s| format!(", Raw, {}", self.slots[s]))
                    .unwrap_or_default();
                (
                    ty.clone(),
                    format!("new {ty}(new Token((nint)result{owner}))"),
                )
            }
            ReturnShape::Text { free: Some(_) } => {
                ("string?".into(), "TakeString((nint)result)".into())
            }
            ReturnShape::Text { free: None } => (
                "string?".into(),
                "Marshal.PtrToStringUTF8((nint)result)".into(),
            ),
            ReturnShape::Enum { name, .. } if !name.is_empty() => {
                (pascal(name), format!("({})result", pascal(name)))
            }
            ReturnShape::BorrowedArray {
                element: Element::Scalar(s),
            } if length.is_some() => {
                let ty = scalar(*s);
                (
                    format!("ReadOnlySpan<{ty}>"),
                    format!(
                        "result == null ? default : new ReadOnlySpan<{ty}>(result, checked((int)len))"
                    ),
                )
            }
            _ if f.c_ret == "bool" => ("bool".into(), "result != 0".into()),
            _ if f.c_ret.contains('*') => ("nint".into(), "(nint)result".into()),
            _ => (raw_type(&f.c_ret), "result".into()),
        };
        let mut code = format!(
            "    public {ret} {name}({})\n    {{\n{}{}",
            c.params.join(", "),
            c.before,
            c.pins
        );
        if !c.cleanup.is_empty() {
            code.push_str("        try\n");
        }
        code.push_str("        {\n");
        writeln!(
            code,
            "            {}{call};",
            if ret == "void" { "" } else { "var result = " }
        )
        .unwrap();
        code.push_str(&c.after);
        if ret != "void" {
            writeln!(code, "            return {expr};").unwrap();
        }
        code.push_str("        }\n");
        if !c.cleanup.is_empty() {
            writeln!(code, "        finally\n        {{\n{}        }}", c.cleanup).unwrap();
        }
        code.push_str("    }");
        Ok(code)
    }
    // Shared by direct callbacks, joined callbacks and function-table members.
    fn thunk(
        &mut self,
        callback: &ModelCallback,
        i: usize,
        release: Option<&String>,
    ) -> Result<(String, String), String> {
        let kind = callback.kind;
        let completion = kind == Some(CallbackKind::Completion);
        let ret = callback.signature.ret.as_str();
        let params = &callback.signature.params;
        let ctx = callback
            .context_argument
            .filter(|&j| params.get(j).is_some_and(|t| t == "void *"))
            .ok_or_else(|| format!("missing or invalid context argument: {callback:?}"))?;
        let mut args = Vec::new();
        let mut types = Vec::new();
        let mut declaration = Vec::new();
        for (j, t) in params.iter().enumerate() {
            declaration.push(format!("{} p{j}", raw_type(t)));
            if j == ctx {
                continue;
            }
            let (ty, expr) = match t.as_str() {
                "char *" if completion => {
                    ("string?".into(), format!("root.Api.TakeString((nint)p{j})"))
                }
                "const char *" => (
                    "string?".into(),
                    if params.get(j + 1).is_some_and(|t| t == "size_t") {
                        format!(
                            "Marshal.PtrToStringUTF8((nint)p{j}, checked((int)p{}))",
                            j + 1
                        )
                    } else {
                        format!("Marshal.PtrToStringUTF8((nint)p{j})")
                    },
                ),
                "void *" if completion && release.is_some_and(|s| !self.frees[s].is_empty()) => {
                    let ty = &self.frees[release.unwrap()];
                    (
                        ty.clone(),
                        format!("new {ty}(new Token((nint)p{j}, root.Api.Raw, root.Free))"),
                    )
                }
                _ if callback.payloads.contains_key(&j) => {
                    let ty = &self.handles[&get_type_name(&callback.payloads[&j])];
                    (ty.clone(), format!("new {ty}(new Token((nint)p{j}))"))
                }
                "bool" => ("bool".into(), format!("p{j} != 0")),
                _ if t.contains('*') => ("nint".into(), format!("(nint)p{j}")),
                _ => (managed(t), format!("p{j}")),
            };
            args.push(expr);
            types.push(ty);
        }
        let delegate = if ret != "void" {
            types.push(managed(ret));
            format!("Func<{}>", types.join(", "))
        } else if types.is_empty() {
            "Action".into()
        } else {
            format!("Action<{}>", types.join(", "))
        };
        let key = format!("{kind:?} {:?} {delegate} {ctx} {i}", callback.signature);
        let idx = self.callbacks.len();
        let (thunk, _) = self.callbacks.entry(key).or_insert_with(|| {
            let thunk = format!("Invoke{idx}");
            let mut code = format!(
                "    [UnmanagedCallersOnly(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]\n    private static {} {thunk}({})\n    {{\n        var root = Root.Get(p{ctx});\n",
                raw_type(ret), declaration.join(", ")
            );
            let invoke = format!("(({delegate})root.Functions[{i}]!)({})", args.join(", "));
            if completion {
                writeln!(code, "        try {{ {invoke}; }} finally {{ root.Drop(); }}").unwrap();
            } else if ret == "void" {
                writeln!(code, "        {invoke};").unwrap();
            } else if ret == "bool" {
                writeln!(code, "        return (byte)({invoke} ? 1 : 0);").unwrap();
            } else {
                writeln!(code, "        return ({}){invoke};", raw_type(ret)).unwrap();
            }
            code.push_str("    }\n");
            (thunk, code)
        });
        Ok((delegate, thunk.clone()))
    }

    fn table(
        &mut self,
        c: &mut Call,
        f: &ModelFunction,
        v: &ModelValue,
        n: &str,
        c_type: &str,
    ) -> Result<(), String> {
        let (position, members) = f
            .vtables
            .range(v.first..v.first + v.c_params.len())
            .next()
            .ok_or_else(|| format!("missing callback table for {c_type}"))?;
        let raw = raw_type(c_type);
        let record = raw
            .strip_suffix('*')
            .ok_or_else(|| format!("non-pointer table {raw}"))?;
        let ty = format!("{record}Callbacks");
        let mut declaration = format!("    public sealed class {ty}\n    {{\n");
        let mut delegates = Vec::new();
        let mut slots = BTreeMap::new();
        slots.insert(*position, format!("&table{n}"));
        c.params.push(format!("{ty} {n}"));
        writeln!(c.before, "        {record} table{n} = default;").unwrap();
        for (i, (field, cb)) in members.iter().enumerate() {
            let context = cb
                .context
                .ok_or_else(|| format!("missing context for {record}.{field}"))?;
            slots.insert(context, format!("ctx{n}"));
            let (delegate, thunk) = self.thunk(cb, i, None)?;
            let field = pascal(field);
            writeln!(
                declaration,
                "        public {delegate}? {field} {{ get; init; }}"
            )
            .unwrap();
            writeln!(
                c.before,
                "        table{n}.{field} = {n}.{field} == null ? null : &{thunk};"
            )
            .unwrap();
            delegates.push(format!("{n}.{field}"));
        }
        declaration.push_str("    }\n");
        self.tables.entry(ty).or_insert(declaration);
        writeln!(c.before, "        var root{n} = new Root(this, [{}], null, -1);\n        void* ctx{n} = root{n}.Pin();", delegates.join(", ")).unwrap();
        writeln!(c.cleanup, "            root{n}.Drop();").unwrap();
        c.group(v, slots)
    }

    fn callback(
        &mut self,
        c: &mut Call,
        f: &ModelFunction,
        v: &ModelValue,
        n: &str,
        kind: CallbackKind,
        release: Option<&String>,
    ) -> Result<(), String> {
        let retained = kind == CallbackKind::Retained;
        let callbacks = f
            .callbacks
            .range(v.first..v.first + v.c_params.len())
            .collect::<Vec<_>>();
        let mut slots = BTreeMap::new();
        let mut delegates = Vec::new();
        let count = callbacks.len();
        for (i, (position, callback)) in callbacks.into_iter().enumerate() {
            let context = callback
                .context
                .ok_or_else(|| format!("missing callback context for {n}"))?;
            slots.insert(context, format!("ctx{n}"));
            if let Some(release) = callback.release {
                slots.insert(release, format!("ctx{n} == null ? null : &Release"));
            }
            let (delegate, thunk) = self.thunk(callback, i, release)?;
            let id = if count == 1 {
                n.to_owned()
            } else {
                format!("{n}{i}")
            };
            c.params.push(format!("{delegate}? {id}"));
            slots.insert(*position, format!("{id} == null ? null : &{thunk}"));
            delegates.push(id);
        }
        let notify = if retained {
            let name = format!("released{n}");
            c.optional.push(format!("Action? {name} = null"));
            name
        } else {
            "null".into()
        };
        let free = release.map_or(-1, |s| self.slots[s] as i32);
        let absent = delegates
            .iter()
            .map(|d| format!("{d} == null"))
            .collect::<Vec<_>>()
            .join(" && ");
        writeln!(c.before,"        var root{n} = {absent} ? null : new Root(this, [{}], {notify}, {free});\n        void* ctx{n} = root{n} == null ? null : root{n}.Pin();",delegates.join(", ")).unwrap();
        c.group(v, slots)?;
        if kind == CallbackKind::Borrowed {
            writeln!(c.cleanup, "            root{n}?.Drop();").unwrap();
        }
        Ok(())
    }
}
