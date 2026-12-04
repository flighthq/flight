// Borrowed handles to the GL effect backend's built-in runner and resolver function values. Rust
// function pointers do not have a C ABI, so C never receives or constructs one directly: each
// producer lends the address of a generated static, and the kind-taking registrar resolves that
// address against the complete built-in inventory before copying its function value into the SDK
// registry. A NULL, forged or wrong-family handle is refused without being dereferenced.

use std::collections::BTreeSet;
use std::fmt::Write as _;

/// One fixed-kind GL effect registration declared by flight-effects-gl.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuiltinGlEffect {
    pub kind: String,
    pub register: String,
    pub resolver: Option<String>,
    pub runner: String,
}

impl BuiltinGlEffect {
    /// The borrowed producer C calls for this runner, its root-lane value's C counterpart.
    pub fn runner_producer(&self) -> String {
        format!("flight_get_{}", self.runner)
    }

    fn runner_static(&self) -> String {
        format!("FFI_BUILTIN_{}", self.runner.to_ascii_uppercase())
    }

    fn resolver_producer(&self) -> Option<String> {
        self.resolver
            .as_ref()
            .map(|resolver| format!("flight_get_{resolver}"))
    }

    fn resolver_static(&self) -> Option<String> {
        self.resolver
            .as_ref()
            .map(|resolver| format!("FFI_BUILTIN_{}", resolver.to_ascii_uppercase()))
    }
}

fn path_name(expression: &syn::Expr) -> Option<String> {
    let syn::Expr::Path(path) = expression else {
        return None;
    };
    path.path
        .segments
        .last()
        .map(|segment| segment.ident.to_string())
}

fn resolver_name(expression: &syn::Expr) -> Option<Option<String>> {
    if path_name(expression).as_deref() == Some("None") {
        return Some(None);
    }
    let syn::Expr::Call(call) = expression else {
        return None;
    };
    if path_name(&call.func).as_deref() != Some("Some") || call.args.len() != 1 {
        return None;
    }
    return Some(Some(path_name(call.args.first().unwrap())?));
}

fn registration_call(function: &syn::ItemFn) -> Option<BuiltinGlEffect> {
    let mut calls = Vec::new();
    for statement in &function.block.stmts {
        let expression = match statement {
            syn::Stmt::Expr(expression, _) => expression,
            syn::Stmt::Local(local) => local.init.as_ref().map(|init| &*init.expr)?,
            syn::Stmt::Item(_) | syn::Stmt::Macro(_) => continue,
        };
        let syn::Expr::Call(call) = expression else {
            continue;
        };
        if path_name(&call.func).as_deref() == Some("register_gl_effect") {
            calls.push(call);
        }
    }
    let [call] = calls.as_slice() else {
        return None;
    };
    if call.args.len() != 4 {
        return None;
    }
    let mut arguments = call.args.iter();
    let _state = arguments.next()?;
    let kind = arguments.next()?;
    let runner = arguments.next()?;
    let resolver = arguments.next()?;
    let syn::Expr::Lit(kind) = kind else {
        return None;
    };
    let syn::Lit::Str(kind) = &kind.lit else {
        return None;
    };
    return Some(BuiltinGlEffect {
        kind: kind.value(),
        register: function.sig.ident.to_string(),
        resolver: resolver_name(resolver)?,
        runner: path_name(runner)?,
    });
}

/// Finds every fixed-kind built-in registration and proves that every runner and resolver it lends
/// is itself a public function in the same crate. The generic register_gl_effect function is not a
/// fixed registration and therefore contributes no handle.
/// The GL callable aliases this module gives their own opaque handle families. Their only producers
/// are the ones it types; a generic owned copy, such as a record field getter, would hand C a second
/// untyped box of the same alias.
pub const GL_EFFECT_FUNCTION_ALIASES: &[&str] = &["GlEffectResolver", "GlEffectRunner"];

pub fn collect_builtin_gl_effects(sources: &[String]) -> Vec<BuiltinGlEffect> {
    let mut functions = BTreeSet::new();
    let mut registrations = Vec::new();
    for content in sources {
        let file = syn::parse_file(content).expect("a flight-effects-gl source file parses");
        for item in file.items {
            let syn::Item::Fn(function) = item else {
                continue;
            };
            if !matches!(function.vis, syn::Visibility::Public(_)) {
                continue;
            }
            let name = function.sig.ident.to_string();
            functions.insert(name.clone());
            if name.starts_with("register_gl_")
                && name.ends_with("_effect")
                && name != "register_gl_effect"
            {
                registrations.push(
                    registration_call(&function).unwrap_or_else(|| {
                        panic!("built-in GL effect registrar {name} must call register_gl_effect once with a literal kind, runner and optional resolver")
                    }),
                );
            }
        }
    }
    registrations.sort_by(|left, right| left.runner.cmp(&right.runner));
    let mut kinds = BTreeSet::new();
    let mut runners = BTreeSet::new();
    for registration in &registrations {
        assert!(
            kinds.insert(registration.kind.clone()),
            "GL effect kind {} is registered twice",
            registration.kind
        );
        assert!(
            runners.insert(registration.runner.clone()),
            "GL effect runner {} is registered twice",
            registration.runner
        );
        assert!(
            functions.contains(&registration.runner),
            "GL effect runner {} must be public",
            registration.runner
        );
        if let Some(resolver) = &registration.resolver {
            assert!(
                functions.contains(resolver),
                "GL effect resolver {resolver} must be public"
            );
        }
    }
    return registrations;
}

pub struct EffectRunnerHandleOutput {
    pub output: String,
    pub producers: Vec<String>,
    pub report: Vec<String>,
}

/// Emits one typed borrowed producer per built-in runner and resolver, plus resolvers that compare
/// only handle addresses and copy the selected Rust function value. No borrowed handle has a free.
pub fn generate_gl_effect_runner_handles(effects: &[BuiltinGlEffect]) -> EffectRunnerHandleOutput {
    assert!(
        !effects.is_empty(),
        "the GL effect runner inventory is empty"
    );
    let mut output = String::from(
        "pub struct FfiBuiltinGlEffectRunner {\n    _borrowed_only: [u8; 0],\n}\n\
         pub struct FfiBuiltinGlEffectResolver {\n    _borrowed_only: [u8; 0],\n}\n",
    );
    output.push_str("pub struct FfiGlEffectRunner {\n    _owned_only: [u8; 0],\n}\n");
    let mut producers = Vec::new();
    let mut report = Vec::new();
    let mut runner_statics = Vec::new();
    let mut resolver_statics = Vec::new();
    let mut seen_resolvers = BTreeSet::new();
    for effect in effects {
        let runner_static = effect.runner_static();
        let producer = effect.runner_producer();
        writeln!(
            output,
            "static {runner_static}: flight_sdk::GlEffectRunner = flight_sdk::effects_gl::contract::{runner};\n\
             #[doc = \"flight-ffi contract|Borrows the built-in GL effect runner for {kind}. The SDK owns the function for the process lifetime; C never calls or frees it, and only the GL effect registrar accepts it.\"]\n\
             #[doc = \"flight-ffi ownership|borrowed|the process remains alive\"]\n\
             #[unsafe(no_mangle)]\n\
             pub unsafe extern \"C\" fn {producer}() -> *const FfiBuiltinGlEffectRunner {{\n\
                 return std::ptr::from_ref(&{runner_static}).cast();\n\
             }}",
            kind = effect.kind,
            runner = effect.runner,
        )
        .unwrap();
        runner_statics.push(runner_static);
        producers.push(producer.clone());
        report.push(format!("{producer} -> {} ({})", effect.runner, effect.kind));

        let Some(resolver) = &effect.resolver else {
            continue;
        };
        if !seen_resolvers.insert(resolver.clone()) {
            continue;
        }
        let resolver_static = effect.resolver_static().unwrap();
        let producer = effect.resolver_producer().unwrap();
        writeln!(
            output,
            "static {resolver_static}: flight_sdk::GlEffectResolver = flight_sdk::effects_gl::contract::{resolver};\n\
             #[doc = \"flight-ffi contract|Borrows the built-in GL effect resolver {resolver}. The SDK owns the function for the process lifetime; C never calls or frees it, and only the GL effect registrar accepts it.\"]\n\
             #[doc = \"flight-ffi ownership|borrowed|the process remains alive\"]\n\
             #[unsafe(no_mangle)]\n\
             pub unsafe extern \"C\" fn {producer}() -> *const FfiBuiltinGlEffectResolver {{\n\
                 return std::ptr::from_ref(&{resolver_static}).cast();\n\
             }}"
        )
        .unwrap();
        resolver_statics.push(resolver_static);
        producers.push(producer.clone());
        report.push(format!("{producer} -> {resolver}"));
    }
    writeln!(
        output,
        "fn ffi_resolve_builtin_gl_effect_runner(handle: *const FfiBuiltinGlEffectRunner) -> Option<flight_sdk::GlEffectRunner> {{\n\
             let candidates: [&'static flight_sdk::GlEffectRunner; {count}] = [\n        {candidates},\n    ];\n\
             return candidates.into_iter().find(|candidate| std::ptr::from_ref(*candidate).addr() == handle.addr()).copied();\n\
         }}",
        count = runner_statics.len(),
        candidates = runner_statics
            .iter()
            .map(|name| format!("&{name}"))
            .collect::<Vec<_>>()
            .join(",\n        "),
    )
    .unwrap();
    writeln!(
        output,
        "fn ffi_resolve_builtin_gl_effect_resolver(handle: *const FfiBuiltinGlEffectResolver) -> Option<flight_sdk::GlEffectResolver> {{\n\
             let candidates: [&'static flight_sdk::GlEffectResolver; {count}] = [\n        {candidates},\n    ];\n\
             return candidates.into_iter().find(|candidate| std::ptr::from_ref(*candidate).addr() == handle.addr()).copied();\n\
         }}",
        count = resolver_statics.len(),
        candidates = resolver_statics
            .iter()
            .map(|name| format!("&{name}"))
            .collect::<Vec<_>>()
            .join(",\n        "),
    )
    .unwrap();
    return EffectRunnerHandleOutput {
        output,
        producers,
        report,
    };
}

/// Gives the owned copy returned by get_gl_effect_runner its own opaque family. Without this,
/// native headers erase that copy to void *, so C can accidentally pass a borrowed built-in
/// static to its destructor and make Rust attempt to free static storage.
pub fn type_owned_gl_effect_runner(source: &str) -> String {
    let mut output = source.to_string();
    let ownership = "#[doc = \"flight-ffi ownership|owned-return|flight_free_gl_effect_runner|flight_sdk::GlEffectRunner\"]";
    let typed_ownership = "#[doc = \"flight-ffi ownership|owned-return|flight_free_gl_effect_runner|FfiGlEffectRunner\"]";
    let lookup_signature = "pub unsafe extern \"C\" fn flight_get_gl_effect_runner(state: *const flight_sdk::GlRenderState, kind: *const std::ffi::c_char) -> *mut flight_sdk::GlEffectRunner";
    let typed_lookup_signature = "pub unsafe extern \"C\" fn flight_get_gl_effect_runner(state: *const flight_sdk::GlRenderState, kind: *const std::ffi::c_char) -> *mut FfiGlEffectRunner";
    let owned_return = "Some(v) => Box::into_raw(Box::new(v)),";
    let typed_owned_return = "Some(v) => Box::into_raw(Box::new(v)).cast(),";
    let signature_start = output
        .find(lookup_signature)
        .expect("the GL effect runner lookup exists");
    let lookup_start = output[..signature_start]
        .rfind(ownership)
        .expect("the GL effect runner lookup has its ownership contract");
    assert!(
        !output[lookup_start + ownership.len()..signature_start]
            .contains("pub unsafe extern \"C\" fn")
    );
    let lookup_end = signature_start
        + output[signature_start..]
            .find("\n}\n")
            .expect("the GL effect runner lookup must end")
        + 3;
    let mut lookup = output[lookup_start..lookup_end].to_string();
    assert_eq!(lookup.matches(ownership).count(), 1);
    assert_eq!(lookup.matches(lookup_signature).count(), 1);
    assert_eq!(lookup.matches(owned_return).count(), 1);
    lookup = lookup.replacen(ownership, typed_ownership, 1);
    lookup = lookup.replacen(lookup_signature, typed_lookup_signature, 1);
    lookup = lookup.replacen(owned_return, typed_owned_return, 1);
    assert!(lookup.contains(typed_lookup_signature));
    output.replace_range(lookup_start..lookup_end, &lookup);

    return output;
}

/// Retypes the matching destructor after the general free-wrapper pass has emitted it.
pub fn type_owned_gl_effect_runner_free(source: &str) -> String {
    let mut output = source.to_string();
    let free_signature = "pub unsafe extern \"C\" fn flight_free_gl_effect_runner(ptr: *mut flight_sdk::GlEffectRunner)";
    let typed_free_signature =
        "pub unsafe extern \"C\" fn flight_free_gl_effect_runner(ptr: *mut FfiGlEffectRunner)";
    let free_start = output
        .find(free_signature)
        .expect("the GL effect runner free exists");
    let free_end = free_start
        + output[free_start..]
            .find("\n}\n")
            .expect("the GL effect runner free must end")
        + 3;
    let mut free = output[free_start..free_end].to_string();
    assert_eq!(free.matches(free_signature).count(), 1);
    assert_eq!(free.matches("Box::from_raw(ptr)").count(), 1);
    free = free.replacen(free_signature, typed_free_signature, 1);
    free = free.replacen(
        "Box::from_raw(ptr)",
        "Box::from_raw(ptr.cast::<flight_sdk::GlEffectRunner>())",
        1,
    );
    output.replace_range(free_start..free_end, &free);
    return output;
}

/// Replaces register_gl_effect's raw Rust function-pointer parameters with the two borrowed handle
/// families. The state and kind lowerings stay intact, so the later SDL host guard still claims the
/// state before this resolver runs.
pub fn guard_gl_effect_registrar(source: &str) -> String {
    let start_marker = "pub unsafe extern \"C\" fn flight_register_gl_effect(";
    let start = source
        .find(start_marker)
        .expect("flight_register_gl_effect must be generated");
    let end = start
        + source[start..]
            .find("\n}\n")
            .expect("flight_register_gl_effect wrapper must end")
        + 3;
    let wrapper = &source[start..end];
    let mut guarded = wrapper.replace(
        "runner: *const flight_sdk::GlEffectRunner, is_resolvable: *const std::ffi::c_void",
        "runner: *const FfiBuiltinGlEffectRunner, is_resolvable: *const FfiBuiltinGlEffectResolver",
    );
    assert_ne!(
        guarded, wrapper,
        "GL effect registrar runner signature drifted"
    );
    let kind = "    let Some(ffi_text_kind) = (unsafe { ffi_c_str(kind) }) else { return; };\n";
    assert_eq!(guarded.matches(kind).count(), 1);
    guarded = guarded.replacen(
        kind,
        &(kind.to_string()
            + "    let Some(ffi_runner) = ffi_resolve_builtin_gl_effect_runner(runner) else { return; };\n\
               let is_resolvable = if is_resolvable.is_null() {\n\
                   None\n\
               } else {\n\
                   let Some(resolver) = ffi_resolve_builtin_gl_effect_resolver(is_resolvable) else { return; };\n\
                   Some(resolver)\n\
               };\n"),
        1,
    );
    let raw_call = "unsafe { *runner }, if is_resolvable.is_null() { None } else { Some(unsafe { *(is_resolvable as *const flight_sdk::GlEffectResolver) }) }";
    assert_eq!(guarded.matches(raw_call).count(), 1);
    guarded = guarded.replacen(raw_call, "ffi_runner, is_resolvable", 1);
    let mut out = source.to_string();
    out.replace_range(start..end, &guarded);
    return out;
}
