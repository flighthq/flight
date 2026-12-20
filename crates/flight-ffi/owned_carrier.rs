// These owned returns preserve their SDK addresses across C. The corresponding
// frees, conversions and canvas transfers are the only places that reclaim their boxes.
fn tracked(ty: &str) -> bool {
    matches!(
        ty,
        "WgpuRenderState"
            | "WgpuDeviceState"
            | "WgpuRenderTexturePool"
            | "HostCanvasCapability"
            | "WgpuRenderStateOptions"
            | "WgpuScreenRenderTargetOptions"
            | "WgpuTextureRenderTarget"
            | "WgpuScreenRenderTarget"
            | "Ref<flight_sdk::WgpuTextureRenderTarget>"
            | "Ref<flight_sdk::WgpuScreenRenderTarget>"
    )
}

// The WGPU and host carriers of the device-read failure shape whose wrappers read the raw pointer.
fn is_raw_sdk_carrier(ty: &str) -> bool {
    return !ty.starts_with("dyn ")
        && (ty.starts_with("Wgpu")
            || ty.starts_with("Host")
            || ty.contains("flight_sdk::Wgpu")
            || ty.contains("flight_sdk::Host"));
}

// Whether the wrapper already hands this argument to a registry: its token check or a typed
// resolver, finder, claim, release or take. Those keep their own contract for foreign addresses.
fn consults_registry(body: &str, name: &str) -> bool {
    if body.contains(&format!("{name}.addr()")) {
        return true;
    }
    for verb in ["resolve", "find", "claim", "release", "take", "lookup"] {
        let mut rest = body;
        while let Some(at) = rest.find("ffi_") {
            let call = &rest[at..];
            let Some(open) = call.find('(') else {
                break;
            };
            let callee = &call[..open];
            let argument = call[open + 1..].trim_start();
            if callee.contains(verb)
                && callee
                    .chars()
                    .all(|c| c.is_alphanumeric() || "_:<>, ".contains(c))
                && argument.starts_with(name)
                && argument[name.len()..].starts_with([',', ')', '.'])
            {
                return true;
            }
            rest = &call[4..];
        }
    }
    return false;
}

// Check after section-specific lowering so the guard covers generated accessors,
// handwritten wrappers and host-free builds, including multiline signatures.
pub fn guard(generated: &str) -> String {
    let mut out = String::with_capacity(generated.len());
    let marker = "pub unsafe extern \"C\" fn ";
    for block in generated.split_inclusive("\n}\n") {
        let Some((docs, function)) = block.rsplit_once(marker) else {
            out.push_str(block);
            continue;
        };
        let Some((signature, body)) = function.split_once(" {\n") else {
            out.push_str(block);
            continue;
        };
        let Some((inputs, returns)) = signature.rsplit_once(')') else {
            out.push_str(block);
            continue;
        };
        let returns = returns.trim();
        let inputs = inputs.split_once('(').unwrap().1;
        let mut body = std::borrow::Cow::Borrowed(body);
        let mut checks = String::new();
        for parameter in inputs.split(',') {
            let Some((name, pointer)) = parameter.trim().split_once(": ") else {
                continue;
            };
            let Some(ty) = pointer
                .strip_prefix("*const flight_sdk::")
                .or_else(|| pointer.strip_prefix("*mut flight_sdk::"))
            else {
                continue;
            };
            if !tracked(ty)
                && !matches!(
                    ty,
                    "SurfaceRef" | "WgpuRenderTarget" | "InputIngressSource" | "NativeWindowHandle"
                )
            {
                // Other WGPU and host carriers are read through the raw pointer. Refuse the
                // addresses that cannot be one: a registry token and a live box of another type.
                if is_raw_sdk_carrier(ty) && !consults_registry(&body, name) {
                    let mut failure =
                        crate::host_seam::carrier_failure(signature, returns, &body, name);
                    // A nullable argument's NULL branch is an expression, not a refusal.
                    if !failure.starts_with("return") && !failure.contains("complete_fn") {
                        failure = "return Default::default();".to_string();
                    }
                    checks.push_str(&format!(
                        "    if !crate::owned_carrier::accepts_raw({name}) {{ {failure} }}\n"
                    ));
                }
                continue;
            }
            // Direct typed resolvers already reject foreign pointers. Leave their
            // valid tokens intact even when there is no raw fallback branch.
            if body.contains(&format!("ffi_find_headless_screen_render_target({name})"))
                || body.contains(&format!(
                    "let Some({name}) = ffi_resolve_sdl_window_carrier({name})"
                ))
            {
                continue;
            }
            let resolves = body.contains(&format!("ffi_is_registry_token_shaped({name}.addr())"))
                && !signature.starts_with("flight_free_");
            let failure = crate::host_seam::carrier_failure(signature, returns, &body, name);
            checks.push_str(&format!(
                "    if !crate::owned_carrier::accepts({name}, {resolves}) {{ {failure} }}\n"
            ));
            if tracked(ty) && pointer.starts_with("*mut ") {
                let take = format!("Box::from_raw({name})");
                if body.contains(&take) {
                    body = std::borrow::Cow::Owned(
                        body.replace(&take, &format!("crate::owned_carrier::take({name})")),
                    );
                }
            }
        }
        if let Some(ty) = returns
            .strip_prefix("-> *mut flight_sdk::")
            .filter(|ty| tracked(ty))
        {
            assert!(
                docs.contains("flight-ffi ownership|owned-return|")
                    && docs.contains(&format!("|flight_sdk::{ty}\"")),
                "missing ownership for {signature}"
            );
            assert_eq!(body.matches("Box::into_raw(").count(), 1, "{signature}");
            body = std::borrow::Cow::Owned(
                body.replace("Box::into_raw(", "crate::owned_carrier::issue("),
            );
        }
        out.push_str(docs);
        out.push_str(marker);
        out.push_str(signature);
        out.push_str(" {\n");
        // The bracket must claim the address before any other work. Its
        // optional scope check and claim only inspect the address. A refusal
        // below still drops the claim before any SDK pointer is read.
        let claim_end = body
            .find("    let Some(_bracket_state_claim) = ")
            .map_or(0, |start| start + body[start..].find('\n').unwrap() + 1);
        let (claim, remaining) = body.split_at(claim_end);
        out.push_str(claim);
        out.push_str(&checks);
        out.push_str(remaining);
    }
    return out;
}
