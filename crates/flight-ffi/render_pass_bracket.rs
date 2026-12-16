//! Borrow-erased `begin`/`end` brackets. A bracket's `begin` returns a value borrowing its
//! state; C cannot hold that borrow, so the generator emits an opaque lifecycle token instead. The
//! token is a key into one process-wide registry that records the state's address and entity
//! identity, the pushed record's index (location only) and entity identity, and a phase. The token
//! is never a pointer to memory and is never reissued, so a stale, freed, foreign or forged handle
//! is only ever looked up. Every call claims its state in the registry for the call's duration,
//! re-validates the token in a fixed order, rebuilds one short-lived borrow for the SDK call, and
//! contains a panic from it. The table is exact: no other function is lowered this way, and a
//! signature that drifts from the table fails the build.

/// One function a bracket's open borrow is passed to, with its exact source signature and the
/// bool-returning FFI wrapper the generator emits for it.
pub struct BracketConsumer {
    pub crate_dir: &'static str,
    pub function: &'static str,
    pub signature: &'static str,
    pub ffi_name: &'static str,
}

/// A begin/end pair whose begin borrows `state` mutably for the life of the returned `borrowed`
/// value, the opaque handle that stands in for it across C, and the consumers that take the borrow.
pub struct BorrowErasedBracket {
    pub crate_dir: &'static str,
    pub begin: &'static str,
    pub begin_signature: &'static str,
    pub end: &'static str,
    pub end_signature: &'static str,
    pub state: &'static str,
    pub borrowed: &'static str,
    pub handle: &'static str,
    pub ffi_begin: &'static str,
    pub ffi_end: &'static str,
    pub ffi_free: &'static str,
    pub consumers: &'static [BracketConsumer],
    /// The state wrappers that tear the state down. Each runs its SDK call inside a panic boundary,
    /// so a state a contained draw panic left poisoned or half-written is still destroyed and freed
    /// through its own verbs instead of unwinding into C.
    pub teardowns: &'static [&'static str],
}

/// One non-handle parameter after ordinary lowering: its C parameters, the bindings that convert
/// them, the Rust call argument, and the C parameters that must be non-NULL.
pub struct LoweredParam {
    pub ffi_params: Vec<(String, String)>,
    pub bindings: Vec<String>,
    pub call_expr: String,
    pub required: Vec<String>,
    pub nullable: Vec<String>,
}

/// The exact signature of `function` among `signatures` (each one `pub fn` collected up to its
/// opening brace), checked against `expected`. A missing, duplicated or drifted signature is an
/// error naming the function and what was found.
pub fn check_bracket_signature(
    signatures: &[String],
    function: &str,
    expected: &str,
) -> Result<(), String> {
    let found: Vec<String> = signatures
        .iter()
        .map(|signature| normalize_signature(signature))
        .filter(|signature| {
            let rest = signature.strip_prefix("pub fn ").unwrap_or("");
            rest.strip_prefix(function)
                .is_some_and(|after| after.starts_with('(') || after.starts_with('<'))
        })
        .collect();
    if found.len() != 1 {
        return Err(format!(
            "borrow-erased bracket function `{function}` must be defined exactly once, found {}",
            found.len()
        ));
    }
    if found[0] != normalize_signature(expected) {
        return Err(format!(
            "borrow-erased bracket function `{function}` drifted: expected `{}`, found `{}`",
            normalize_signature(expected),
            found[0]
        ));
    }
    return Ok(());
}

/// Checks the emitted bracket links its owned begin to its free: the begin's ownership metadata
/// names the table's free and handle, and exactly one free takes the handle and returns nothing.
pub fn check_bracket_free_link(
    generated: &str,
    bracket: &BorrowErasedBracket,
) -> Result<(), String> {
    let ownership = format!(
        "#[doc = \"flight-ffi ownership|owned-return|{}|{}\"]",
        bracket.ffi_free, bracket.handle
    );
    let begin = format!("pub unsafe extern \"C\" fn {}(", bracket.ffi_begin);
    let Some(begin_at) = generated.find(&begin) else {
        return Err(format!("{} is not emitted", bracket.ffi_begin));
    };
    let attributes = &generated[..begin_at];
    let attributes = &attributes[attributes.rfind("\n}\n").map_or(0, |at| at + 3)..];
    if !attributes.contains(&ownership) {
        return Err(format!(
            "{} does not declare owned-return ownership released by {}",
            bracket.ffi_begin, bracket.ffi_free
        ));
    }
    let free = format!(
        "pub unsafe extern \"C\" fn {}(pass: *mut {}) {{",
        bracket.ffi_free, bracket.handle
    );
    if generated.matches(&free).count() != 1 {
        return Err(format!(
            "{} must be emitted once, taking only *mut {} and returning nothing",
            bracket.ffi_free, bracket.handle
        ));
    }
    return Ok(());
}

/// The bool wrapper for one consumer: required arguments are checked first, then the call claims
/// the handle and its state, then the relation is validated, and only an Open handle on the exact
/// top record reaches the SDK call, inside a panic boundary.
pub fn generate_bracket_consumer(
    bracket: &BorrowErasedBracket,
    consumer: &BracketConsumer,
    params: &[LoweredParam],
) -> String {
    let mut ffi_params = vec![format!("pass: *mut {}", bracket.handle)];
    let mut required = vec!["pass".to_string()];
    let mut nullable = Vec::new();
    let mut bindings = Vec::new();
    let mut call_args = vec!["ffi_pass".to_string()];
    for param in params {
        for (name, ty) in &param.ffi_params {
            ffi_params.push(format!("{name}: {ty}"));
        }
        required.extend(param.required.iter().cloned());
        nullable.extend(param.nullable.iter().cloned());
        bindings.extend(param.bindings.iter().cloned());
        call_args.push(param.call_expr.clone());
    }
    let bindings: String = bindings
        .iter()
        .map(|binding| format!("{binding}\n"))
        .collect();
    return CONSUMER_TEMPLATE
        .replace("{notes}", &get_nullable_notes(&nullable))
        .replace("{contract}", CONSUMER_CONTRACT)
        .replace("{ffi}", consumer.ffi_name)
        .replace("{params}", &ffi_params.join(", "))
        .replace("{null_check}", &get_null_check(&required))
        .replace("{bindings}", &bindings)
        .replace("{function}", consumer.function)
        .replace("{args}", &call_args.join(", "))
        .replace("{borrowed}", bracket.borrowed)
        .replace("{state}", bracket.state)
        .replace("{qualifier}", QUALIFIER);
}

/// The handle, registry, claims, validator, begin, end and free for one bracket. `target` and
/// `clear` are the begin's ordinarily lowered borrowed arguments.
pub fn generate_bracket_support(
    bracket: &BorrowErasedBracket,
    target: &LoweredParam,
    clear: &LoweredParam,
) -> String {
    let mut begin_params = vec![format!("state: *mut {QUALIFIER}::{}", bracket.state)];
    let mut required = vec!["state".to_string()];
    let mut nullable = Vec::new();
    let mut bindings = Vec::new();
    for param in [target, clear] {
        for (name, ty) in &param.ffi_params {
            begin_params.push(format!("{name}: {ty}"));
        }
        required.extend(param.required.iter().cloned());
        nullable.extend(param.nullable.iter().cloned());
        bindings.extend(param.bindings.iter().cloned());
    }
    let bindings: String = bindings
        .iter()
        .map(|binding| format!("{binding}\n"))
        .collect();
    let mut out = format!(
        "// Borrow-erased bracket {}/{}: the handle is a registry token, never a borrow.\n",
        bracket.begin, bracket.end
    );
    out.push_str(SUPPORT_TEMPLATE);
    out.push_str(
        &BEGIN_TEMPLATE
            .replace("{notes}", &get_nullable_notes(&nullable))
            .replace("{contract}", BEGIN_CONTRACT)
            .replace("{free}", bracket.ffi_free)
            .replace("{ffi_begin}", bracket.ffi_begin)
            .replace("{params}", &begin_params.join(", "))
            .replace("{null_check}", &get_null_check(&required))
            .replace("{bindings}", &bindings)
            .replace("{begin}", bracket.begin)
            .replace("{target}", &target.call_expr)
            .replace("{clear}", &clear.call_expr),
    );
    out.push_str(
        &END_TEMPLATE
            .replace("{contract}", END_CONTRACT)
            .replace("{ffi_end}", bracket.ffi_end),
    );
    out.push_str(
        &FREE_TEMPLATE
            .replace("{contract}", FREE_CONTRACT)
            .replace("{ffi_free}", bracket.ffi_free),
    );
    return out
        .replace("{handle}", bracket.handle)
        .replace("{borrowed}", bracket.borrowed)
        .replace("{state}", bracket.state)
        .replace("{ffi_free}", bracket.ffi_free)
        .replace("{qualifier}", QUALIFIER);
}

/// Every wrapper in `generated` that takes the bracket's state outside the bracket, with a state
/// claim inserted at the top of its body and the state contract added to its documentation. A
/// guarded wrapper refuses a NULL state, a state inside another call and a state an open pass
/// borrows, returning its failure value. A teardown wrapper also runs the rest of its body inside a
/// panic boundary and carries the teardown contract. Returns the guarded text and the guarded
/// wrapper names.
pub fn guard_bracket_state_wrappers(
    generated: &str,
    bracket: &BorrowErasedBracket,
) -> (String, Vec<String>) {
    let state_types = [
        format!("*mut {QUALIFIER}::{}", bracket.state),
        format!("*const {QUALIFIER}::{}", bracket.state),
    ];
    let mut out = String::with_capacity(generated.len());
    let mut guarded = Vec::new();
    let mut in_teardown = false;
    for line in generated.split_inclusive('\n') {
        if in_teardown && line == "}\n" {
            out.push_str("    }));\n");
            in_teardown = false;
        }
        let Some(signature) = line.strip_prefix("pub unsafe extern \"C\" fn ") else {
            out.push_str(line);
            continue;
        };
        let Some(open) = signature.find('(') else {
            out.push_str(line);
            continue;
        };
        let Some(close) = signature.rfind(')') else {
            out.push_str(line);
            continue;
        };
        let name = &signature[..open];
        let state_param = signature[open + 1..close]
            .split(", ")
            .filter_map(|param| param.split_once(": "))
            .find(|(_, ty)| state_types.iter().any(|state_type| ty == state_type))
            .map(|(param, _)| param.to_string());
        let Some(state_param) = state_param else {
            out.push_str(line);
            continue;
        };
        let returns = signature[close + 1..].trim().trim_end_matches('{').trim();
        let failure = match returns.strip_prefix("-> ").map(str::trim) {
            None => "return;".to_string(),
            Some("bool") => "return false;".to_string(),
            Some(ty) if ty.starts_with("*mut ") => "return std::ptr::null_mut();".to_string(),
            Some(ty) if ty.starts_with("*const ") => "return std::ptr::null();".to_string(),
            Some(_) => "return Default::default();".to_string(),
        };
        let teardown = returns.is_empty() && bracket.teardowns.contains(&name);
        let scoped_forbidden = teardown || name == "flight_submit_wgpu_frame";
        let attribute = "#[unsafe(no_mangle)]\n";
        if out.ends_with(attribute) {
            out.truncate(out.len() - attribute.len());
            out.push_str(&format!(
                "#[doc = \"flight-ffi contract|{STATE_CONTRACT}\"]\n"
            ));
            if teardown {
                out.push_str(&format!(
                    "#[doc = \"flight-ffi contract|{TEARDOWN_CONTRACT}\"]\n"
                ));
            }
            out.push_str(attribute);
        }
        out.push_str(line);
        if scoped_forbidden {
            out.push_str(&format!(
                "    if ffi_is_wgpu_scoped_state({state_param}.addr()) {{ {failure} }}\n"
            ));
        }
        out.push_str(&format!(
            "    let Some(_bracket_state_claim) = ffi_claim_wgpu_render_state({state_param}, true) else {{ {failure} }};\n"
        ));
        if teardown {
            out.push_str(
                "    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {\n",
            );
            in_teardown = true;
        }
        guarded.push(name.to_string());
    }
    return (out, guarded);
}

/// `signature` on one line with single spaces and no padding inside brackets, cut at its body.
pub fn normalize_signature(signature: &str) -> String {
    let head = signature.split('{').next().unwrap_or("");
    let collapsed = head.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = collapsed
        .replace("( ", "(")
        .replace(" )", ")")
        .replace("< ", "<")
        .replace(" >", ">")
        .replace(" ,", ",")
        .replace(",)", ")");
    while out.ends_with(' ') {
        out.pop();
    }
    return out;
}

fn get_null_check(required: &[String]) -> String {
    return required
        .iter()
        .map(|name| format!("{name}.is_null()"))
        .collect::<Vec<_>>()
        .join(" || ");
}

fn get_nullable_notes(nullable: &[String]) -> String {
    return nullable
        .iter()
        .map(|name| format!("#[doc = \"flight-ffi nullable|{name}\"]\n"))
        .collect();
}

/// The one bracket the generator lowers: the WGPU render pass and its three draw consumers.
pub const BORROW_ERASED_BRACKETS: &[BorrowErasedBracket] = &[BorrowErasedBracket {
    crate_dir: "flight-render-wgpu",
    begin: "begin_wgpu_render_pass",
    begin_signature: "pub fn begin_wgpu_render_pass<'a>(state: &'a mut WgpuRenderState, target: &WgpuRenderTarget, clear: Option<&RenderTargetClear>) -> WgpuRenderPass<'a>",
    end: "end_wgpu_render_pass",
    end_signature: "pub fn end_wgpu_render_pass(pass: WgpuRenderPass<'_>)",
    state: "WgpuRenderState",
    borrowed: "WgpuRenderPass",
    handle: "FfiWgpuRenderPassHandle",
    ffi_begin: "flight_begin_wgpu_render_pass",
    ffi_end: "flight_end_wgpu_render_pass",
    ffi_free: "flight_free_wgpu_render_pass_handle",
    consumers: &[
        BracketConsumer {
            crate_dir: "flight-scene2d-wgpu",
            function: "render_wgpu_scene2d",
            signature: "pub fn render_wgpu_scene2d(pass: &mut WgpuRenderPass<'_>, proxies: &mut RenderProxies2D<WgpuRenderState>, source: &NodeRef, render_transform: Option<&Matrix>)",
            ffi_name: "flight_render_wgpu_scene2d",
        },
        BracketConsumer {
            crate_dir: "flight-scene3d-wgpu",
            function: "render_wgpu_scene3d",
            signature: "pub fn render_wgpu_scene3d(pass: &mut WgpuRenderPass<'_>, scene: &NodeRef, camera: &Camera3D, lights: &Scene3DLightsLike, forward_lights: Option<&WgpuScene3DForwardLightList>)",
            ffi_name: "flight_render_wgpu_scene3d",
        },
        BracketConsumer {
            crate_dir: "flight-scene3d-wgpu",
            function: "render_wgpu_environment_skybox",
            signature: "pub fn render_wgpu_environment_skybox(render_pass: &mut WgpuRenderPass<'_>, environment: &Environment, camera: &Camera3D, aspect: f64)",
            ffi_name: "flight_render_wgpu_environment_skybox",
        },
    ],
    teardowns: &[
        "flight_destroy_wgpu_render_state",
        "flight_destroy_wgpu_scene_2d_render",
    ],
}];

/// The header contract the begin wrapper carries.
pub const BEGIN_CONTRACT: &str = "Opens a render pass on state into target and returns an owned opaque pass handle; release it with flight_free_wgpu_render_pass_handle. NULL state or target, a pass already open on state, or a state another call holds returns NULL without changing state; NULL clear loads every aspect. target and clear are borrowed for this call only. The handle is a registry token, never a pointer to memory, and holds the open bracket, never the state. Until the pass is ended or freed, state must stay alive at the same address, and nothing may read, mutate, submit, replace, destroy, move or free it except through this handle. Calls may come from any thread: each call on a state claims the state for its duration, and a call that finds the state claimed returns its failure value at once instead of waiting. A Rust panic inside the SDK begin is contained and returns NULL; the state may then keep a partially opened pass, which refuses later begins. A non-local jump or foreign exception must not cross any call.";

/// The header contract each consumer wrapper carries.
pub const CONSUMER_CONTRACT: &str = "Draws through an open pass handle and returns true. Returns false without drawing or changing the pass when pass or a required argument is NULL, the handle is unknown, freed, ended or stale, another call holds the handle's state (including a call on the same handle from inside a draw), its original pass was replaced, or a pass opened natively on the same state is still open above it. A Rust panic inside the draw is contained: the call returns false and the pass stays open, so it can be drawn through again or ended. Every other argument keeps its ordinary borrow contract.";

/// The header contract the end wrapper carries.
pub const END_CONTRACT: &str = "Ends the open pass, restoring the state and submitting the frame the pass opened, and returns true. The handle becomes an ended tombstone that still needs exactly one flight_free_wgpu_render_pass_handle. Returns false and changes nothing for NULL, an unknown, freed, ended or stale handle, a state another call holds, or a pass opened natively above this one; an absent or replaced original pass marks the handle stale and is never ended. A Rust panic inside the SDK end is contained: the call returns false and the handle becomes stale.";

/// The header contract the free wrapper carries.
pub const FREE_CONTRACT: &str = "Releases a pass handle. NULL, an unknown or already released handle, or a pointer that is not a pass handle is a no-op: handles are registry tokens that are never reissued and never dereferenced. An open handle whose original pass is the innermost is ended first. Freeing is a no-op, and the handle stays open, while another call holds its state (including a call on the same handle from inside a draw) or while a pass opened natively is still open above it. An absent or replaced original pass is never ended; only the handle is released. A Rust panic inside the SDK end is contained and the handle is still released.";

/// The header contract a teardown wrapper carries besides the state contract.
pub const TEARDOWN_CONTRACT: &str = "Teardown completes even after a contained draw panic or device loss: a resource lock a panic poisoned is recovered, and a Rust panic inside the teardown is contained. Teardown runs once; a state it already tore down is left as it is, and the state is still freed by its own free function.";

/// The header contract every other wrapper that takes the bracket's state carries.
pub const STATE_CONTRACT: &str = "Returns without touching state, with its failure value where it returns one, when state is NULL, another call on any thread holds state, or an open render pass handle borrows state.";

const QUALIFIER: &str = "flight_sdk";

// The phase, relation, handle type, registry, claims and validator shared by every wrapper of the
// bracket. The validation trace, the fault points and the registry probes exist in test builds
// only, so tests can observe the validator's order and drive panics and poisoning.
const SUPPORT_TEMPLATE: &str = r#"#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FfiWgpuRenderPassPhase {
    Open,
    Busy,
    Ended,
    Stale,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FfiWgpuRenderPassRelation {
    ExactTop,
    ExactBelowTop,
    Stale,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FfiWgpuRenderPassKind {
    Render,
    Effect,
    Scoped,
}
// The C-visible pass handle type. No value of it is ever allocated or dereferenced: a handle
// pointer is a render pass registry token, never reissued in any family.
pub struct {handle} {
    _token_only: [u8; 0],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FfiWgpuRenderPassEntry {
    state: usize,
    state_id: u64,
    index: usize,
    record_id: u64,
    parent: usize,
    context: usize,
    kind: FfiWgpuRenderPassKind,
    phase: FfiWgpuRenderPassPhase,
}
// Every live handle by token, every state address inside a call, and each state's open bracket.
// The one lock makes each check-and-transition indivisible; SDK calls run outside it under a state
// claim. A critical section only inserts, removes or assigns plain values, so a lock poisoned by a
// panic elsewhere still guards a consistent registry and is recovered.
struct FfiWgpuRenderPassRegistry {
    entries: std::collections::BTreeMap<usize, FfiWgpuRenderPassEntry>,
    claimed: std::collections::BTreeSet<usize>,
    open: std::collections::BTreeMap<usize, usize>,
}
static FFI_WGPU_RENDER_PASSES: std::sync::Mutex<FfiWgpuRenderPassRegistry> = std::sync::Mutex::new(FfiWgpuRenderPassRegistry {
    entries: std::collections::BTreeMap::new(),
    claimed: std::collections::BTreeSet::new(),
    open: std::collections::BTreeMap::new(),
});
fn ffi_wgpu_render_passes() -> std::sync::MutexGuard<'static, FfiWgpuRenderPassRegistry> {
    return FFI_WGPU_RENDER_PASSES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
}
thread_local! {
    // Only the synchronous callback thread may re-enter a state held by a callback bracket.
    // The owner in flight_with_wgpu_frame_borrow stays claimed without a scoped exception.
    static FFI_WGPU_SCOPED_STATE: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}
fn ffi_is_wgpu_scoped_state(address: usize) -> bool {
    return FFI_WGPU_SCOPED_STATE.try_with(|state| state.get() == Some(address)).unwrap_or(false);
}
struct FfiWgpuScopedStateScope(usize);
impl FfiWgpuScopedStateScope {
    fn enter(address: usize) -> Option<Self> {
        if address == 0 || !ffi_wgpu_render_passes().claimed.contains(&address) {
            return None;
        }
        let entered = FFI_WGPU_SCOPED_STATE.try_with(|state| {
            if state.get().is_some() {
                return false;
            }
            state.set(Some(address));
            return true;
        }).unwrap_or(false);
        return entered.then(|| Self(address));
    }
}
impl Drop for FfiWgpuScopedStateScope {
    fn drop(&mut self) {
        let _ = FFI_WGPU_SCOPED_STATE.try_with(|state| {
            if state.get() == Some(self.0) {
                state.set(None);
            }
        });
    }
}
// A state held by one call. A nested callback-thread claim observes the outer scoped claim and
// therefore does not release it when the nested call returns.
struct FfiWgpuRenderStateClaim {
    address: usize,
    releases: bool,
}
impl Drop for FfiWgpuRenderStateClaim {
    fn drop(&mut self) {
        if self.releases {
            ffi_wgpu_render_passes().claimed.remove(&self.address);
        }
    }
}
// Claims a state no other call holds. With `require_closed`, a state an open pass borrows is
// refused too: outside the bracket nothing may touch a state while its pass is open.
fn ffi_claim_wgpu_render_state(state: *const {qualifier}::{state}, require_closed: bool) -> Option<FfiWgpuRenderStateClaim> {
    if state.is_null() || ffi_wgpu_custom_callback_active() {
        return None;
    }
    let address = state.addr();
    let mut registry = ffi_wgpu_render_passes();
    if require_closed && registry.open.contains_key(&address) {
        return None;
    }
    if ffi_is_wgpu_scoped_state(address) {
        return registry.claimed.contains(&address).then_some(FfiWgpuRenderStateClaim {
            address,
            releases: false,
        });
    }
    if !registry.claimed.insert(address) {
        return None;
    }
    return Some(FfiWgpuRenderStateClaim {
        address,
        releases: true,
    });
}
// WGPU texture-pool callbacks lend one pool back to the callback thread while the outer SDK call
// still owns its mutable borrow. Keep the same one-thread scoped exception as render state, but in
// a separate registry so pool free and mutation are also serialized without requiring a state.
static FFI_WGPU_RENDER_TEXTURE_POOLS: std::sync::Mutex<std::collections::BTreeSet<usize>> =
    std::sync::Mutex::new(std::collections::BTreeSet::new());
fn ffi_wgpu_render_texture_pools() -> std::sync::MutexGuard<'static, std::collections::BTreeSet<usize>> {
    return FFI_WGPU_RENDER_TEXTURE_POOLS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
}
thread_local! {
    static FFI_WGPU_SCOPED_RENDER_TEXTURE_POOL: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}
fn ffi_is_wgpu_scoped_render_texture_pool(address: usize) -> bool {
    return FFI_WGPU_SCOPED_RENDER_TEXTURE_POOL
        .try_with(|pool| pool.get() == Some(address))
        .unwrap_or(false);
}
struct FfiWgpuRenderTexturePoolScope(usize);
impl FfiWgpuRenderTexturePoolScope {
    fn enter(address: usize) -> Option<Self> {
        if address == 0 || !ffi_wgpu_render_texture_pools().contains(&address) {
            return None;
        }
        let entered = FFI_WGPU_SCOPED_RENDER_TEXTURE_POOL
            .try_with(|pool| {
                if pool.get().is_some() {
                    return false;
                }
                pool.set(Some(address));
                return true;
            })
            .unwrap_or(false);
        return entered.then(|| Self(address));
    }
}
impl Drop for FfiWgpuRenderTexturePoolScope {
    fn drop(&mut self) {
        let _ = FFI_WGPU_SCOPED_RENDER_TEXTURE_POOL.try_with(|pool| {
            if pool.get() == Some(self.0) {
                pool.set(None);
            }
        });
    }
}
struct FfiWgpuRenderTexturePoolClaim {
    address: usize,
    releases: bool,
}
impl Drop for FfiWgpuRenderTexturePoolClaim {
    fn drop(&mut self) {
        if self.releases {
            ffi_wgpu_render_texture_pools().remove(&self.address);
        }
    }
}
fn ffi_claim_wgpu_render_texture_pool(
    pool: *const {qualifier}::WgpuRenderTexturePool,
) -> Option<FfiWgpuRenderTexturePoolClaim> {
    if pool.is_null() {
        return None;
    }
    let address = pool.addr();
    let mut claimed = ffi_wgpu_render_texture_pools();
    if ffi_is_wgpu_scoped_render_texture_pool(address) {
        return claimed
            .contains(&address)
            .then_some(FfiWgpuRenderTexturePoolClaim {
                address,
                releases: false,
            });
    }
    if !claimed.insert(address) {
        return None;
    }
    return Some(FfiWgpuRenderTexturePoolClaim {
        address,
        releases: true,
    });
}
// One call through an Open handle: the handle is Busy and its state claimed until the call drops.
// Dropping it, on return or while unwinding, settles the handle to `settle`, for a terminal phase
// releases the state's open bracket, and releases the state claim, all in one critical section.
struct FfiWgpuRenderPassCall {
    token: usize,
    entry: FfiWgpuRenderPassEntry,
    settle: FfiWgpuRenderPassPhase,
    releases_claim: bool,
}
impl Drop for FfiWgpuRenderPassCall {
    fn drop(&mut self) {
        let mut registry = ffi_wgpu_render_passes();
        if let Some(entry) = registry.entries.get_mut(&self.token) {
            entry.phase = self.settle;
        }
        let terminal = matches!(self.settle, FfiWgpuRenderPassPhase::Ended | FfiWgpuRenderPassPhase::Stale);
        if terminal && registry.open.get(&self.entry.state) == Some(&self.token) {
            let restore_parent = self.settle == FfiWgpuRenderPassPhase::Ended
                && self.entry.parent != 0
                && registry.entries.get(&self.entry.parent).is_some_and(|parent| {
                    parent.state == self.entry.state
                        && matches!(parent.phase, FfiWgpuRenderPassPhase::Open | FfiWgpuRenderPassPhase::Busy)
                });
            if restore_parent {
                registry.open.insert(self.entry.state, self.entry.parent);
            } else {
                registry.open.remove(&self.entry.state);
            }
        }
        if self.releases_claim {
            registry.claimed.remove(&self.entry.state);
        }
    }
}
// Starts a call on `pass`: the token must name a live Open handle whose state no other call holds.
fn ffi_start_wgpu_render_pass_call(pass: *mut {handle}) -> Option<FfiWgpuRenderPassCall> {
    return ffi_start_locked_wgpu_render_pass_call(&mut ffi_wgpu_render_passes(), pass.addr());
}
// Free's one critical section: an ended or stale handle is released, and an Open one whose state
// no other call holds starts the call that ends it. Any other handle, a Busy one included, is left
// exactly as it is.
fn ffi_start_wgpu_render_pass_release(pass: *mut {handle}) -> Option<FfiWgpuRenderPassCall> {
    let token = pass.addr();
    if !ffi_is_registry_token(token, FFI_RENDER_PASS_TOKEN_TAG) {
        return None;
    }
    let mut registry = ffi_wgpu_render_passes();
    let entry = *registry.entries.get(&token)?;
    if entry.kind == FfiWgpuRenderPassKind::Scoped {
        return None;
    }
    let phase = entry.phase;
    if matches!(phase, FfiWgpuRenderPassPhase::Ended | FfiWgpuRenderPassPhase::Stale) {
        registry.entries.remove(&token);
        return None;
    }
    return ffi_start_locked_wgpu_render_pass_call(&mut registry, token);
}
// The phase check, the claim and the Busy transition of a call start, under the registry lock the
// caller holds, so no other call can change the handle between the check and the transition.
fn ffi_start_locked_wgpu_render_pass_call(registry: &mut FfiWgpuRenderPassRegistry, token: usize) -> Option<FfiWgpuRenderPassCall> {
    if ffi_wgpu_custom_callback_active() || !ffi_is_registry_token(token, FFI_RENDER_PASS_TOKEN_TAG) {
        return None;
    }
    let entry = *registry.entries.get(&token)?;
    // An open explicit custom draw holds its pass until the draw is ended or freed.
    if entry.phase != FfiWgpuRenderPassPhase::Open || ffi_wgpu_custom_draw_holds_pass(token) {
        return None;
    }
    let scoped = ffi_is_wgpu_scoped_state(entry.state);
    let releases_claim = if scoped {
        if !registry.claimed.contains(&entry.state) {
            return None;
        }
        false
    } else {
        if !registry.claimed.insert(entry.state) {
            return None;
        }
        true
    };
    if let Some(live) = registry.entries.get_mut(&token) {
        live.phase = FfiWgpuRenderPassPhase::Busy;
    }
    return Some(FfiWgpuRenderPassCall {
        token,
        entry,
        settle: FfiWgpuRenderPassPhase::Open,
        releases_claim,
    });
}
// Issues a render pass token for a newly opened pass and records it as its state's open bracket.
// When the token sequence is exhausted none is issued.
fn ffi_register_wgpu_render_pass(entry: FfiWgpuRenderPassEntry) -> Option<usize> {
    let mut registry = ffi_wgpu_render_passes();
    let token = ffi_mint_registry_token(FFI_RENDER_PASS_TOKEN_TAG)?;
    registry.entries.insert(token, entry);
    registry.open.insert(entry.state, token);
    return Some(token);
}
// Closes a callback-scoped token while the callback pass is still alive, reclaims its state for
// the SDK code that ends the pass, and makes every retained copy of the token stale. The callback
// contract requires every call through the token to have returned first.
fn ffi_close_scoped_wgpu_render_pass(token: usize) -> Option<FfiWgpuRenderStateClaim> {
    let mut registry = ffi_wgpu_render_passes();
    let entry = *registry.entries.get(&token)?;
    let callback_scoped = ffi_is_wgpu_scoped_state(entry.state);
    if entry.kind != FfiWgpuRenderPassKind::Scoped
        || entry.phase != FfiWgpuRenderPassPhase::Open
        || registry.open.get(&entry.state) != Some(&token)
        || if callback_scoped {
            !registry.claimed.contains(&entry.state)
        } else {
            !registry.claimed.insert(entry.state)
        }
    {
        return None;
    }
    registry.entries.remove(&token);
    registry.open.remove(&entry.state);
    return Some(FfiWgpuRenderStateClaim {
        address: entry.state,
        releases: !callback_scoped,
    });
}
fn ffi_wgpu_render_state_open_token(state: usize) -> Option<usize> {
    return ffi_wgpu_render_passes().open.get(&state).copied();
}
// Before a begin on a state the caller has claimed: the open bracket recorded at this address is
// released when its state or record no longer matches, and keeps the state refused when it does.
// Returns whether the state is free of an open bracket. The lookup, the classification and the
// release are one critical section; classifying only reads the claimed state.
unsafe fn ffi_settle_wgpu_render_state_bracket(state: usize) -> bool {
    let mut registry = ffi_wgpu_render_passes();
    let Some(token) = registry.open.get(&state).copied() else {
        return true;
    };
    if let Some(entry) = registry.entries.get(&token)
        && unsafe { ffi_classify_wgpu_render_pass(entry) } != FfiWgpuRenderPassRelation::Stale
    {
        return false;
    }
    if let Some(live) = registry.entries.get_mut(&token) {
        live.phase = FfiWgpuRenderPassPhase::Stale;
    }
    registry.open.remove(&state);
    return true;
}
#[cfg(test)]
std::thread_local! {
    static FFI_WGPU_RENDER_PASS_TRACE: std::cell::RefCell<Vec<&'static str>> = const { std::cell::RefCell::new(Vec::new()) };
    static FFI_WGPU_RENDER_PASS_FAULT: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
    static FFI_WGPU_RENDER_PASS_HOOK: std::cell::RefCell<Option<(&'static str, Box<dyn FnOnce()>)>> = const { std::cell::RefCell::new(None) };
}
#[cfg(test)]
fn trace_wgpu_render_pass_validation(step: &'static str) {
    FFI_WGPU_RENDER_PASS_TRACE.with(|trace| trace.borrow_mut().push(step));
}
#[cfg(not(test))]
fn trace_wgpu_render_pass_validation(_step: &'static str) {}
#[cfg(test)]
fn take_wgpu_render_pass_validation_trace() -> Vec<&'static str> {
    return FFI_WGPU_RENDER_PASS_TRACE.with(|trace| std::mem::take(&mut *trace.borrow_mut()));
}
#[cfg(test)]
fn inject_wgpu_render_pass_fault(point: &'static str) {
    if FFI_WGPU_RENDER_PASS_FAULT.with(|fault| fault.get()) == Some(point) {
        FFI_WGPU_RENDER_PASS_FAULT.with(|fault| fault.set(None));
        panic!("injected {point} fault");
    }
}
#[cfg(not(test))]
fn inject_wgpu_render_pass_fault(_point: &'static str) {}
// Runs, once, the test hook set for `point` on this thread, so a test can act at an exact point
// between a wrapper's registry decision and what it does with it.
#[cfg(test)]
fn run_wgpu_render_pass_hook(point: &'static str) {
    let hook = FFI_WGPU_RENDER_PASS_HOOK.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.as_ref().is_some_and(|(at, _)| *at == point) {
            return slot.take().map(|(_, hook)| hook);
        }
        return None;
    });
    if let Some(hook) = hook {
        hook();
    }
}
#[cfg(not(test))]
fn run_wgpu_render_pass_hook(_point: &'static str) {}
#[cfg(test)]
fn set_wgpu_render_pass_hook(point: &'static str, hook: Box<dyn FnOnce()>) {
    FFI_WGPU_RENDER_PASS_HOOK.with(|slot| *slot.borrow_mut() = Some((point, hook)));
}
#[cfg(test)]
fn set_wgpu_render_pass_fault(point: Option<&'static str>) {
    FFI_WGPU_RENDER_PASS_FAULT.with(|fault| fault.set(point));
}
#[cfg(test)]
fn inspect_wgpu_render_pass(pass: *mut {handle}) -> Option<FfiWgpuRenderPassEntry> {
    return ffi_wgpu_render_passes().entries.get(&pass.addr()).copied();
}
#[cfg(test)]
fn is_wgpu_render_state_claimed(state: *const {qualifier}::{state}) -> bool {
    return ffi_wgpu_render_passes().claimed.contains(&state.addr());
}
#[cfg(test)]
fn get_wgpu_render_state_open_pass(state: *const {qualifier}::{state}) -> Option<usize> {
    return ffi_wgpu_render_passes().open.get(&state.addr()).copied();
}
#[cfg(test)]
fn poison_wgpu_render_passes() {
    let poisoner = std::thread::spawn(|| {
        let _registry = FFI_WGPU_RENDER_PASSES.lock();
        panic!("poison the render pass registry");
    });
    let _ = poisoner.join();
}
#[cfg(test)]
fn is_wgpu_render_pass_registry_poisoned() -> bool {
    return FFI_WGPU_RENDER_PASSES.is_poisoned();
}
// Classifies a handle's entry in a fixed order: the state's identity first, then the original
// record at the captured index, then whether it is the innermost pass. Nothing past a failed step
// is read. The caller holds the state's claim, so no FFI call mutates the state meanwhile.
unsafe fn ffi_classify_wgpu_render_pass(entry: &FfiWgpuRenderPassEntry) -> FfiWgpuRenderPassRelation {
    let state: &{qualifier}::{state} = if entry.kind == FfiWgpuRenderPassKind::Scoped {
        let pass = unsafe { &*std::ptr::with_exposed_provenance::<{qualifier}::render_wgpu::contract::{borrowed}<'_>>(entry.context) };
        &*pass.state
    } else {
        unsafe { &*std::ptr::with_exposed_provenance::<{qualifier}::{state}>(entry.state) }
    };
    trace_wgpu_render_pass_validation("state_id");
    if {qualifier}::entity::contract::get_entity_id(state) != entry.state_id {
        return FfiWgpuRenderPassRelation::Stale;
    }
    trace_wgpu_render_pass_validation("pass_stack");
    let pass_stack = &{qualifier}::render_wgpu::contract::get_wgpu_render_state_runtime(state).pass_stack;
    trace_wgpu_render_pass_validation("record_id");
    let is_original = pass_stack.get(entry.index).is_some_and(|record| {qualifier}::entity::contract::get_entity_id(record) == entry.record_id);
    if !is_original {
        return FfiWgpuRenderPassRelation::Stale;
    }
    trace_wgpu_render_pass_validation("top");
    if entry.index + 1 == pass_stack.len() {
        return FfiWgpuRenderPassRelation::ExactTop;
    }
    return FfiWgpuRenderPassRelation::ExactBelowTop;
}
// Ends the exact top record of a call's pass through the ordinary end, inside a panic boundary.
// The call settles Ended after a completed end and Stale after a contained panic.
unsafe fn ffi_end_exact_wgpu_render_pass(call: &mut FfiWgpuRenderPassCall) -> bool {
    let state = std::ptr::with_exposed_provenance_mut::<{qualifier}::{state}>(call.entry.state);
    let index = call.entry.index;
    call.settle = FfiWgpuRenderPassPhase::Stale;
    let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        inject_wgpu_render_pass_fault("end");
        {qualifier}::render_wgpu::contract::end_wgpu_render_pass({qualifier}::render_wgpu::contract::{borrowed} { state: unsafe { &mut *state }, index });
    }));
    if ended.is_err() {
        return false;
    }
    call.settle = FfiWgpuRenderPassPhase::Ended;
    return true;
}
"#;

const BEGIN_TEMPLATE: &str = r#"{notes}#[doc = "flight-ffi contract|{contract}"]
#[doc = "flight-ffi ownership|owned-return|{free}|{handle}"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn {ffi_begin}({params}) -> *mut {handle} {
    if {null_check} {
        return std::ptr::null_mut();
    }
    let Some(claim) = ffi_claim_wgpu_render_state(state, false) else {
        return std::ptr::null_mut();
    };
    if !unsafe { ffi_settle_wgpu_render_state_bracket(state.addr()) } {
        return std::ptr::null_mut();
    }
    if {qualifier}::render_wgpu::contract::get_wgpu_active_render_pass(unsafe { &*state }).is_some() {
        return std::ptr::null_mut();
    }
{bindings}    let opened = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let {qualifier}::render_wgpu::contract::{borrowed} { state: begun, index } = {qualifier}::render_wgpu::contract::{begin}(unsafe { &mut *state }, {target}, {clear});
        inject_wgpu_render_pass_fault("begin");
        let state_id = {qualifier}::entity::contract::get_entity_id(&*begun);
        let record_id = {qualifier}::entity::contract::get_entity_id(&{qualifier}::render_wgpu::contract::get_wgpu_render_state_runtime(begun).pass_stack[index]);
        (state_id, index, record_id)
    }));
    let Ok((state_id, index, record_id)) = opened else {
        return std::ptr::null_mut();
    };
    let entry = FfiWgpuRenderPassEntry {
        state: state.expose_provenance(),
        state_id,
        index,
        record_id,
        parent: 0,
        context: 0,
        kind: FfiWgpuRenderPassKind::Render,
        phase: FfiWgpuRenderPassPhase::Open,
    };
    let Some(token) = ffi_register_wgpu_render_pass(entry) else {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            {qualifier}::render_wgpu::contract::end_wgpu_render_pass({qualifier}::render_wgpu::contract::{borrowed} { state: unsafe { &mut *state }, index });
        }));
        return std::ptr::null_mut();
    };
    drop(claim);
    return std::ptr::without_provenance_mut(token);
}
"#;

const END_TEMPLATE: &str = r#"#[doc = "flight-ffi contract|{contract}"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn {ffi_end}(pass: *mut {handle}) -> bool {
    if pass.is_null() {
        return false;
    }
    let Some(mut call) = ffi_start_wgpu_render_pass_call(pass) else {
        return false;
    };
    if call.entry.kind != FfiWgpuRenderPassKind::Render {
        return false;
    }
    match unsafe { ffi_classify_wgpu_render_pass(&call.entry) } {
        FfiWgpuRenderPassRelation::ExactTop => {}
        FfiWgpuRenderPassRelation::ExactBelowTop => return false,
        FfiWgpuRenderPassRelation::Stale => {
            call.settle = FfiWgpuRenderPassPhase::Stale;
            return false;
        }
    }
    return unsafe { ffi_end_exact_wgpu_render_pass(&mut call) };
}
"#;

const FREE_TEMPLATE: &str = r#"#[doc = "flight-ffi contract|{contract}"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn {ffi_free}(pass: *mut {handle}) {
    if pass.is_null() {
        return;
    }
    let started = ffi_start_wgpu_render_pass_release(pass);
    run_wgpu_render_pass_hook("free");
    let Some(mut call) = started else {
        return;
    };
    match unsafe { ffi_classify_wgpu_render_pass(&call.entry) } {
        FfiWgpuRenderPassRelation::ExactBelowTop => return,
        FfiWgpuRenderPassRelation::Stale => call.settle = FfiWgpuRenderPassPhase::Stale,
        FfiWgpuRenderPassRelation::ExactTop => {
            unsafe { ffi_end_exact_wgpu_render_pass(&mut call) };
        }
    }
    let token = call.token;
    drop(call);
    ffi_wgpu_render_passes().entries.remove(&token);
}
"#;

pub const CUSTOM_DRAW_SYMBOLS: &[&str] = &[
    "flight_begin_wgpu_custom_draw",
    "flight_draw_wgpu_custom_triangles",
    "flight_end_wgpu_custom_draw",
    "flight_free_wgpu_custom_draw",
    "flight_register_wgpu_custom_node_renderer",
    "flight_append_wgpu_bind_group_buffer",
    "flight_append_wgpu_bind_group_layout_buffer",
    "flight_append_wgpu_bind_group_layout_sampler",
    "flight_append_wgpu_bind_group_layout_texture",
    "flight_append_wgpu_bind_group_sampler",
    "flight_append_wgpu_bind_group_texture_view",
    "flight_append_wgpu_render_pipeline_bind_group_layout",
    "flight_append_wgpu_render_pipeline_vertex_attribute",
    "flight_append_wgpu_render_pipeline_vertex_buffer",
    "flight_create_wgpu_bind_group",
    "flight_create_wgpu_bind_group_descriptor",
    "flight_create_wgpu_bind_group_layout",
    "flight_create_wgpu_bind_group_layout_descriptor",
    "flight_create_wgpu_buffer",
    "flight_create_wgpu_custom_draw_render_pipeline",
    "flight_create_wgpu_render_pipeline_descriptor",
    "flight_create_wgpu_sampler",
    "flight_create_wgpu_shader_module",
    "flight_create_wgpu_texture_view",
    "flight_draw_wgpu_custom",
    "flight_draw_wgpu_custom_indexed",
    "flight_free_wgpu_bind_group",
    "flight_free_wgpu_bind_group_descriptor",
    "flight_free_wgpu_bind_group_layout",
    "flight_free_wgpu_bind_group_layout_descriptor",
    "flight_free_wgpu_buffer",
    "flight_free_wgpu_render_pipeline",
    "flight_free_wgpu_render_pipeline_descriptor",
    "flight_free_wgpu_sampler",
    "flight_free_wgpu_shader_module",
    "flight_free_wgpu_texture_view",
    "flight_set_wgpu_custom_draw_bind_group",
    "flight_set_wgpu_custom_draw_index_buffer",
    "flight_set_wgpu_custom_draw_pipeline",
    "flight_set_wgpu_custom_draw_scissor_rect",
    "flight_set_wgpu_custom_draw_vertex_buffer",
    "flight_set_wgpu_custom_draw_viewport",
    "flight_set_wgpu_render_pipeline_blend",
    "flight_set_wgpu_render_pipeline_depth",
    "flight_set_wgpu_render_pipeline_primitive",
    "flight_write_wgpu_buffer",
];

pub fn get_custom_draw_support(has_wgpu_host: bool) -> &'static str {
    if has_wgpu_host {
        return CUSTOM_DRAW_SUPPORT;
    }
    return "\nfn ffi_wgpu_custom_callback_active() -> bool { false }\nfn ffi_wgpu_custom_draw_holds_pass(_pass: usize) -> bool { false }\n";
}

const CUSTOM_DRAW_SUPPORT: &str = concat!(
    r#"
/// A token for one WGPU custom draw: lent to a custom node callback, or opened explicitly on a
/// render pass. It is a registry token, never a pointer to memory, and is never reissued.
pub struct WgpuCustomDrawToken {
    _token_only: [u8; 0],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FfiWgpuCustomDrawPhase {
    Open,
    Busy,
    Ended,
    Stale,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FfiWgpuCustomDrawScope {
    // Lent to a custom node callback: valid on that thread only, until the callback returns.
    Callback(std::thread::ThreadId),
    // Opened by flight_begin_wgpu_custom_draw on this render pass token, which it holds until it is
    // ended or freed.
    Explicit(usize),
}

enum FfiWgpuCustomDrawCommand {
    Triangles(wgpu::RenderPipeline, u32),
    SetPipeline(wgpu::RenderPipeline),
    SetBindGroup(u32, wgpu::BindGroup, Vec<u32>),
    SetVertexBuffer(u32, wgpu::Buffer, u64),
    SetIndexBuffer(wgpu::Buffer, wgpu::IndexFormat, u64),
    SetViewport([f32; 6]),
    SetScissorRect([u32; 4]),
    Draw(std::ops::Range<u32>, std::ops::Range<u32>),
    DrawIndexed(std::ops::Range<u32>, i32, std::ops::Range<u32>),
}

struct FfiWgpuCustomDrawEntry {
    scope: FfiWgpuCustomDrawScope,
    phase: FfiWgpuCustomDrawPhase,
    device: wgpu::Device,
    target: flight_sdk::WgpuCustomDrawTarget,
    commands: Vec<FfiWgpuCustomDrawCommand>,
    recorder: FfiWgpuCustomDrawRecorder,
}

// Every live draw token. A critical section only inserts, removes or assigns plain values; pipelines
// compile and passes encode outside it. The render pass registry is never locked while this one is
// held, so taking this one under the pass lock cannot deadlock.
type FfiWgpuCustomDrawRegistry = std::collections::BTreeMap<usize, FfiWgpuCustomDrawEntry>;

static FFI_WGPU_CUSTOM_DRAWS: std::sync::Mutex<FfiWgpuCustomDrawRegistry> =
    std::sync::Mutex::new(std::collections::BTreeMap::new());

fn ffi_wgpu_custom_draws() -> std::sync::MutexGuard<'static, FfiWgpuCustomDrawRegistry> {
    return FFI_WGPU_CUSTOM_DRAWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
}

thread_local! {
    static FFI_WGPU_CUSTOM_CALLBACK_ACTIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    // The render pass whose own explicit draw is ending on this thread: that draw's hold does not
    // refuse its own end.
    static FFI_WGPU_CUSTOM_DRAW_ENDING: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn ffi_wgpu_custom_callback_active() -> bool {
    return FFI_WGPU_CUSTOM_CALLBACK_ACTIVE.try_with(std::cell::Cell::get).unwrap_or(true);
}

// Whether an open explicit draw holds `pass`: its consumers, end and free are then refused until the
// draw is ended or freed.
fn ffi_wgpu_custom_draw_holds_pass(pass: usize) -> bool {
    if FFI_WGPU_CUSTOM_DRAW_ENDING.try_with(std::cell::Cell::get).unwrap_or(0) == pass {
        return false;
    }
    return ffi_wgpu_custom_draws().values().any(|entry| {
        entry.scope == FfiWgpuCustomDrawScope::Explicit(pass)
            && matches!(entry.phase, FfiWgpuCustomDrawPhase::Open | FfiWgpuCustomDrawPhase::Busy)
    });
}

// Whether the calling thread may record into `entry` now.
fn ffi_can_record_wgpu_custom_draw(entry: &FfiWgpuCustomDrawEntry) -> bool {
    if entry.phase != FfiWgpuCustomDrawPhase::Open {
        return false;
    }
    return match entry.scope {
        FfiWgpuCustomDrawScope::Callback(thread) => thread == std::thread::current().id(),
        FfiWgpuCustomDrawScope::Explicit(_) => true,
    };
}

// The device, its identity and the target a command for `token` is built against, when the calling
// thread may record.
fn ffi_get_wgpu_custom_draw_recorder(token: usize) -> Option<(wgpu::Device, std::sync::Arc<dyn std::any::Any + Send + Sync>, flight_sdk::WgpuCustomDrawTarget)> {
    if !ffi_is_registry_token(token, FFI_WGPU_CUSTOM_DRAW_TOKEN_TAG) {
        return None;
    }
    let draws = ffi_wgpu_custom_draws();
    let entry = draws.get(&token).filter(|entry| ffi_can_record_wgpu_custom_draw(entry))?;
    return Some((entry.device.clone(), entry.recorder.device.clone(), entry.target));
}

// Appends `command` when `token` still accepts it; the token may have ended while it was built.
fn ffi_push_wgpu_custom_draw_command(token: usize, command: FfiWgpuCustomDrawCommand) -> bool {
    let mut draws = ffi_wgpu_custom_draws();
    let Some(entry) = draws.get_mut(&token).filter(|entry| ffi_can_record_wgpu_custom_draw(entry)) else {
        return false;
    };
    // A built-in triangle draw replaces the bound pipeline.
    entry.recorder.pipeline = None;
    entry.commands.push(command);
    return true;
}

// Replays recorded commands into the draw's pass, in order, under the clip's stencil reference.
fn ffi_encode_wgpu_custom_draw(
    draw: &mut flight_sdk::WgpuCustomDraw<'_>,
    target: &flight_sdk::WgpuCustomDrawTarget,
    commands: &[FfiWgpuCustomDrawCommand],
) {
    // SAFETY: all operations record into this pass and leave its encoder in the owning slot.
    let pass = unsafe { flight_sdk::get_wgpu_custom_draw_pass(draw) };
    pass.set_stencil_reference(target.stencil_reference);
    for command in commands {
        match command {
            FfiWgpuCustomDrawCommand::Triangles(pipeline, vertex_count) => {
                pass.set_pipeline(pipeline);
                pass.draw(0..*vertex_count, 0..1);
            }
            FfiWgpuCustomDrawCommand::SetPipeline(pipeline) => pass.set_pipeline(pipeline),
            FfiWgpuCustomDrawCommand::SetBindGroup(index, group, offsets) => pass.set_bind_group(*index, group, offsets),
            FfiWgpuCustomDrawCommand::SetVertexBuffer(slot, buffer, offset) => pass.set_vertex_buffer(*slot, buffer.slice(*offset..)),
            FfiWgpuCustomDrawCommand::SetIndexBuffer(buffer, format, offset) => pass.set_index_buffer(buffer.slice(*offset..), *format),
            FfiWgpuCustomDrawCommand::SetViewport([x, y, width, height, min_depth, max_depth]) => {
                pass.set_viewport(*x, *y, *width, *height, *min_depth, *max_depth);
            }
            FfiWgpuCustomDrawCommand::SetScissorRect([x, y, width, height]) => pass.set_scissor_rect(*x, *y, *width, *height),
            FfiWgpuCustomDrawCommand::Draw(vertices, instances) => pass.draw(vertices.clone(), instances.clone()),
            FfiWgpuCustomDrawCommand::DrawIndexed(indices, base_vertex, instances) => {
                pass.draw_indexed(indices.clone(), *base_vertex, instances.clone());
            }
        }
    }
}

struct FfiWgpuCustomCallbackScope {
    token: usize,
}

impl FfiWgpuCustomCallbackScope {
    fn enter() -> Option<Self> {
        let entered = FFI_WGPU_CUSTOM_CALLBACK_ACTIVE.try_with(|active| !active.replace(true)).ok()?;
        return entered.then_some(Self { token: 0 });
    }
}

impl Drop for FfiWgpuCustomCallbackScope {
    fn drop(&mut self) {
        if self.token != 0 {
            ffi_wgpu_custom_draws().remove(&self.token);
        }
        let _ = FFI_WGPU_CUSTOM_CALLBACK_ACTIVE.try_with(|active| active.set(false));
    }
}

struct FfiWgpuCustomRenderer {
    callback: extern "C" fn(*mut std::ffi::c_void, *mut WgpuCustomDrawToken),
    ctx: usize,
    release: Option<extern "C" fn(*mut std::ffi::c_void)>,
    // The registering state's device identity; resources a callback binds must share it.
    device_handle: std::sync::Arc<dyn std::any::Any + Send + Sync>,
}

impl FfiWgpuCustomRenderer {
    fn draw(&self, draw: &mut flight_sdk::WgpuCustomDraw<'_>) {
        let Some(mut scope) = FfiWgpuCustomCallbackScope::enter() else {
            return;
        };
        let Some(token) = ffi_mint_registry_token(FFI_WGPU_CUSTOM_DRAW_TOKEN_TAG) else {
            return;
        };
        let (device, _, _) = flight_sdk::get_wgpu_custom_draw_pipeline_target(draw);
        let target = flight_sdk::get_wgpu_custom_draw_target(draw);
        let recorder = FfiWgpuCustomDrawRecorder::new(self.device_handle.clone(), &device, target);
        ffi_wgpu_custom_draws().insert(token, FfiWgpuCustomDrawEntry {
            scope: FfiWgpuCustomDrawScope::Callback(std::thread::current().id()),
            phase: FfiWgpuCustomDrawPhase::Open,
            device,
            target,
            commands: Vec::new(),
            recorder,
        });
        scope.token = token;
        (self.callback)(self.ctx as *mut std::ffi::c_void, std::ptr::without_provenance_mut(token));
        let Some(entry) = ffi_wgpu_custom_draws().remove(&token) else {
            return;
        };
        scope.token = 0;
        if entry.commands.is_empty() {
            return;
        }
        ffi_encode_wgpu_custom_draw(draw, &entry.target, &entry.commands);
    }
}

impl Drop for FfiWgpuCustomRenderer {
    fn drop(&mut self) {
        if let Some(release) = self.release {
            let _scope = FfiWgpuCustomCallbackScope::enter();
            release(self.ctx as *mut std::ffi::c_void);
        }
    }
}

#[doc = "flight-ffi contract|Registers a callback under a copied node kind for the active WGPU scene draw order. At the node's draw position Flight flushes its pending geometry and passes callback_fn(callback_ctx, draw) a recorder token valid only on the callback thread until it returns. The recorded draws are encoded in order in the same pass. Draw and release callbacks must return normally and must leave the enclosing call's borrowed arguments alive and untouched. WGPU state and render pass entry is refused during either callback. Each accepted registration owns one separately releasable hold on callback_ctx until its last registration snapshot or in-flight draw drops it, then calls release_fn once if provided. Sharing a context among registrations requires one hold per registration. Release runs on the thread that drops the last holder. Invalid inputs leave ownership with the caller. If Rust panics after accepting the context, release_fn can still run even though the call reports failure."]
#[doc = "flight-ffi nullable|callback_ctx"]
#[doc = "flight-ffi callback-lend|*mut WgpuCustomDrawToken"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_register_wgpu_custom_node_renderer(state: *mut flight_sdk::WgpuRenderState, kind: *const std::ffi::c_char, callback_fn: Option<extern "C" fn(*mut std::ffi::c_void, *mut WgpuCustomDrawToken)>, callback_ctx: *mut std::ffi::c_void, release_fn: Option<extern "C" fn(*mut std::ffi::c_void)>) -> bool {
    if ffi_is_wgpu_scoped_state(state.addr()) {
        return false;
    }
    // Bracket support is appended after the generic state-wrapper guard rewrite.
    let Some(_claim) = ffi_claim_wgpu_render_state(state, true) else {
        return false;
    };
    let (Some(kind), Some(callback)) = (unsafe { ffi_c_str(kind) }, callback_fn) else {
        return false;
    };
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let device_handle = unsafe { &*state }.device.handle.clone();
        let renderer = FfiWgpuCustomRenderer { callback, ctx: callback_ctx as usize, release: release_fn, device_handle };
        flight_sdk::register_wgpu_custom_node_renderer(
            unsafe { &mut *state }, kind.to_owned(),
            std::sync::Arc::new(move |draw, _| renderer.draw(draw)),
        );
    })).is_ok()
}

#[doc = "flight-ffi contract|Opens an explicit custom draw on an open render pass and returns an owned draw token; release it with flight_free_wgpu_custom_draw. Flight flushes the pass's pending geometry first. The token records commands from any thread; they are encoded into the pass, in order and under the pass's active stencil clip, by flight_end_wgpu_custom_draw, which then restores Flight's viewport, scissor, stencil reference and blend constant. While the token is open it holds the pass: the pass's draws, end and free are refused until the token is ended or freed, and a second draw on the same pass is refused. NULL, an unknown, freed, ended or stale pass, a pass whose state another call holds, a pass opened natively above it, a call from inside a custom draw callback, and a contained Rust panic return NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_wgpu_custom_draw|WgpuCustomDrawToken"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_begin_wgpu_custom_draw(pass: *mut FfiWgpuRenderPassHandle) -> *mut WgpuCustomDrawToken {
    if pass.is_null() {
        return std::ptr::null_mut();
    }
    let Some(mut call) = ffi_start_wgpu_render_pass_call(pass) else {
        return std::ptr::null_mut();
    };
    match unsafe { ffi_classify_wgpu_render_pass(&call.entry) } {
        FfiWgpuRenderPassRelation::ExactTop => {}
        FfiWgpuRenderPassRelation::ExactBelowTop => return std::ptr::null_mut(),
        FfiWgpuRenderPassRelation::Stale => {
            call.settle = FfiWgpuRenderPassPhase::Stale;
            return std::ptr::null_mut();
        }
    }
    let state = std::ptr::with_exposed_provenance_mut::<flight_sdk::WgpuRenderState>(call.entry.state);
    let index = call.entry.index;
    let entry = call.entry;
    let opened = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut ffi_pass_value;
        let ffi_pass = if entry.kind == FfiWgpuRenderPassKind::Scoped {
            unsafe { &mut *std::ptr::with_exposed_provenance_mut::<flight_sdk::render_wgpu::contract::WgpuRenderPass<'_>>(entry.context) }
        } else {
            ffi_pass_value = flight_sdk::render_wgpu::contract::WgpuRenderPass { state: unsafe { &mut *state }, index };
            &mut ffi_pass_value
        };
        let handle = ffi_pass.state.device.handle.clone();
        let draw = flight_sdk::begin_wgpu_custom_draw(&mut *ffi_pass.state)?;
        let (device, _, _) = flight_sdk::get_wgpu_custom_draw_pipeline_target(&draw);
        let target = flight_sdk::get_wgpu_custom_draw_target(&draw);
        flight_sdk::end_wgpu_custom_draw(draw);
        return Some((device, handle, target));
    }));
    let Ok(Some((device, handle, target))) = opened else {
        return std::ptr::null_mut();
    };
    let Some(token) = ffi_mint_registry_token(FFI_WGPU_CUSTOM_DRAW_TOKEN_TAG) else {
        return std::ptr::null_mut();
    };
    ffi_wgpu_custom_draws().insert(token, FfiWgpuCustomDrawEntry {
        scope: FfiWgpuCustomDrawScope::Explicit(call.token),
        phase: FfiWgpuCustomDrawPhase::Open,
        recorder: FfiWgpuCustomDrawRecorder::new(handle, &device, target),
        device,
        target,
        commands: Vec::new(),
    });
    drop(call);
    return std::ptr::without_provenance_mut(token);
}

#[doc = "flight-ffi contract|Encodes an explicit custom draw's recorded commands into its pass, restores Flight's viewport, scissor, stencil reference and blend constant, releases the pass, and returns true. The token becomes an ended tombstone that still needs exactly one flight_free_wgpu_custom_draw. Returns false and keeps the token open, its commands kept, when another call holds the pass's state or a pass opened natively is above it, so the end can be retried. Returns false and makes the token stale, its commands discarded, when the pass is gone, ended or replaced, or a Rust panic is contained while encoding. NULL, a callback token, and an unknown, freed, ended or stale token return false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_end_wgpu_custom_draw(draw: *mut WgpuCustomDrawToken) -> bool {
    let token = draw.addr();
    if !ffi_is_registry_token(token, FFI_WGPU_CUSTOM_DRAW_TOKEN_TAG) {
        return false;
    }
    let (pass, commands, target) = {
        let mut draws = ffi_wgpu_custom_draws();
        let Some(entry) = draws.get_mut(&token) else {
            return false;
        };
        let FfiWgpuCustomDrawScope::Explicit(pass) = entry.scope else {
            return false;
        };
        if entry.phase != FfiWgpuCustomDrawPhase::Open {
            return false;
        }
        entry.phase = FfiWgpuCustomDrawPhase::Busy;
        (pass, std::mem::take(&mut entry.commands), entry.target)
    };
    let settle = |phase: FfiWgpuCustomDrawPhase, commands: Option<Vec<FfiWgpuCustomDrawCommand>>| {
        if let Some(entry) = ffi_wgpu_custom_draws().get_mut(&token) {
            entry.phase = phase;
            if let Some(commands) = commands {
                entry.commands = commands;
            }
        }
    };
    let _ = FFI_WGPU_CUSTOM_DRAW_ENDING.try_with(|ending| ending.set(pass));
    let started = ffi_start_wgpu_render_pass_call(std::ptr::without_provenance_mut::<FfiWgpuRenderPassHandle>(pass));
    let _ = FFI_WGPU_CUSTOM_DRAW_ENDING.try_with(|ending| ending.set(0));
    let Some(mut call) = started else {
        let live = ffi_wgpu_render_passes().entries.get(&pass).is_some_and(|entry| {
            matches!(entry.phase, FfiWgpuRenderPassPhase::Open | FfiWgpuRenderPassPhase::Busy)
        });
        if live {
            settle(FfiWgpuCustomDrawPhase::Open, Some(commands));
        } else {
            settle(FfiWgpuCustomDrawPhase::Stale, None);
        }
        return false;
    };
    match unsafe { ffi_classify_wgpu_render_pass(&call.entry) } {
        FfiWgpuRenderPassRelation::ExactTop => {}
        FfiWgpuRenderPassRelation::ExactBelowTop => {
            settle(FfiWgpuCustomDrawPhase::Open, Some(commands));
            return false;
        }
        FfiWgpuRenderPassRelation::Stale => {
            call.settle = FfiWgpuRenderPassPhase::Stale;
            settle(FfiWgpuCustomDrawPhase::Stale, None);
            return false;
        }
    }
    let state = std::ptr::with_exposed_provenance_mut::<flight_sdk::WgpuRenderState>(call.entry.state);
    let index = call.entry.index;
    let entry = call.entry;
    let encoded = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut ffi_pass_value;
        let ffi_pass = if entry.kind == FfiWgpuRenderPassKind::Scoped {
            unsafe { &mut *std::ptr::with_exposed_provenance_mut::<flight_sdk::render_wgpu::contract::WgpuRenderPass<'_>>(entry.context) }
        } else {
            ffi_pass_value = flight_sdk::render_wgpu::contract::WgpuRenderPass { state: unsafe { &mut *state }, index };
            &mut ffi_pass_value
        };
        let mut draw = flight_sdk::begin_wgpu_custom_draw(&mut *ffi_pass.state)?;
        ffi_encode_wgpu_custom_draw(&mut draw, &target, &commands);
        flight_sdk::end_wgpu_custom_draw(draw);
        return Some(());
    }));
    let ended = matches!(encoded, Ok(Some(())));
    settle(
        if ended { FfiWgpuCustomDrawPhase::Ended } else { FfiWgpuCustomDrawPhase::Stale },
        None,
    );
    drop(call);
    return ended;
}

#[doc = "flight-ffi contract|Releases an explicit custom draw token. An open token's recorded commands are discarded without being encoded, and its hold on the pass is released, so a pass a forgotten draw holds can still be ended. NULL, a callback token, an unknown or already released token, and a token whose end is in progress on another thread are no-ops."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_wgpu_custom_draw(draw: *mut WgpuCustomDrawToken) {
    let token = draw.addr();
    if !ffi_is_registry_token(token, FFI_WGPU_CUSTOM_DRAW_TOKEN_TAG) {
        return;
    }
    let mut draws = ffi_wgpu_custom_draws();
    let releasable = draws.get(&token).is_some_and(|entry| {
        matches!(entry.scope, FfiWgpuCustomDrawScope::Explicit(_))
            && entry.phase != FfiWgpuCustomDrawPhase::Busy
    });
    if releasable {
        draws.remove(&token);
    }
}

#[doc = "flight-ffi contract|Appends a triangle-list draw to a custom draw token: one a custom node callback lends, on its callback thread only, or an open explicit one. Copies and validates the UTF-8 WGSL and builds a pipeline compatible with the pass's attachments and its active stencil clip. WGSL supplies vs_main and fs_main, computes vertices from vertex_index, and uses no external bindings or vertex buffers. vertex_count is a positive multiple of three. Returns false for invalid WGSL, a mismatched pipeline, or a forged, expired, ended, wrong-thread or NULL token. The compiled draw is encoded when the callback returns or the explicit draw ends."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_draw_wgpu_custom_triangles(draw: *mut WgpuCustomDrawToken, wgsl: *const std::ffi::c_char, vertex_count: u32) -> bool {
    if vertex_count == 0 || vertex_count % 3 != 0 {
        return false;
    }
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some((device, _, target)) = ffi_get_wgpu_custom_draw_recorder(draw.addr()) else {
            return false;
        };
        let Some(wgsl) = (unsafe { ffi_c_str(wgsl) }) else {
            return false;
        };
        let Some(pipeline) = ffi_create_wgpu_custom_pipeline(&device, &target, wgsl) else {
            return false;
        };
        return ffi_push_wgpu_custom_draw_command(draw.addr(), FfiWgpuCustomDrawCommand::Triangles(pipeline, vertex_count));
    })).unwrap_or(false);
}

fn ffi_create_wgpu_custom_pipeline(device: &wgpu::Device, target: &flight_sdk::WgpuCustomDrawTarget, wgsl: &str) -> Option<wgpu::RenderPipeline> {
    let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(wgsl.into()),
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[],
        immediate_size: 0,
    });
    let stencil = wgpu::StencilFaceState {
        compare: if target.stencil_reference == 0 { wgpu::CompareFunction::Always } else { wgpu::CompareFunction::Equal },
        ..wgpu::StencilFaceState::IGNORE
    };
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_main"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            buffers: &[],
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_main"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: target.color_format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: target.depth_stencil_format,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::Always),
            stencil: wgpu::StencilState {
                front: stencil,
                back: stencil,
                read_mask: 0xff,
                write_mask: 0,
            },
            bias: wgpu::DepthBiasState::default(),
        }),
        primitive: wgpu::PrimitiveState::default(),
        multisample: wgpu::MultisampleState {
            count: target.sample_count,
            ..wgpu::MultisampleState::default()
        },
        multiview_mask: None,
        cache: None,
    });
    return futures::executor::block_on(validation.pop()).is_none().then_some(pipeline);
}
"#,
    include_str!("wgpu_custom_draw_resources_glue.rs")
);

const CONSUMER_TEMPLATE: &str = r#"{notes}#[doc = "flight-ffi contract|{contract}"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn {ffi}({params}) -> bool {
    if {null_check} {
        return false;
    }
    let Some(mut call) = ffi_start_wgpu_render_pass_call(pass) else {
        return false;
    };
    match unsafe { ffi_classify_wgpu_render_pass(&call.entry) } {
        FfiWgpuRenderPassRelation::ExactTop => {}
        FfiWgpuRenderPassRelation::ExactBelowTop => return false,
        FfiWgpuRenderPassRelation::Stale => {
            call.settle = FfiWgpuRenderPassPhase::Stale;
            return false;
        }
    }
    let state = std::ptr::with_exposed_provenance_mut::<{qualifier}::{state}>(call.entry.state);
    let index = call.entry.index;
{bindings}    let drawn = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut ffi_pass_value;
        let ffi_pass = if call.entry.kind == FfiWgpuRenderPassKind::Scoped {
            unsafe { &mut *std::ptr::with_exposed_provenance_mut::<{qualifier}::render_wgpu::contract::{borrowed}<'_>>(call.entry.context) }
        } else {
            ffi_pass_value = {qualifier}::render_wgpu::contract::{borrowed} { state: unsafe { &mut *state }, index };
            &mut ffi_pass_value
        };
        {qualifier}::{function}({args});
    }));
    return drawn.is_ok();
}
"#;
