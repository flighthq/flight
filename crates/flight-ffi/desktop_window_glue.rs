use flight_host_platform_native::desktop::{
    DesktopFeature, DesktopTheme, DesktopWindow, DropListener, DropPart, PointerRectangle,
    ResizeEdge, StackPosition,
};

fn ffi_desktop<R>(
    window: *const FfiNativeWindowHandle,
    call: impl FnOnce(&mut dyn DesktopWindow) -> R,
) -> Option<R> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let pointer = ffi_window_or_identity(window)?;
        let owner = unsafe { pointer.as_ref() }?;
        #[cfg(feature = "host-sdl")]
        if let Some(mut host) = native_loop::borrow_sdl_native_window_mut(&owner.window) {
            return Some(call(&mut *host));
        }
        #[cfg(feature = "host-winit")]
        if let Some(mut host) = native_loop::borrow_winit_native_window_mut(&owner.window) {
            return Some(call(&mut *host));
        }
        let _ = (owner, call);
        None
    }))
    .ok()
    .flatten()
}

fn ffi_desktop_reason(window: *const FfiNativeWindowHandle, feature: u32) -> Option<&'static str> {
    use DesktopFeature::*;
    let feature = match feature {
        1 => DisplayScale,
        2 => Move,
        3 => Resize,
        4 => PixelCursor,
        5 => NotAllowedCursor,
        6 => Theme,
        7 => Stack,
        8 => KeyboardGrab,
        9 => PointerRectangle,
        10 => Handles,
        11 => Fullscreen,
        12 => DropFile,
        13 => DropText,
        14 => Presentation,
        _ => return Some("Unknown desktop feature"),
    };
    ffi_desktop(window, |host| host.explain_desktop_feature(feature))
        .unwrap_or(Some("Window unavailable, busy or on another thread"))
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|True for a supported window feature on the creator thread. Codes are 1 display scale, 2 move, 3 resize, 4 RGBA cursor, 5 not-allowed cursor, 6 theme, 7 stacking, 8 keyboard grab, 9 pointer rectangle, 10 native handles, 11 fullscreen, 12 file drops, 13 text drops, 14 Flight presentation. Accepts native windows and lent host window identities."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_supports_native_window_feature(
    window: *const FfiNativeWindowHandle,
    feature: u32,
) -> bool {
    ffi_desktop_reason(window, feature).is_none()
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|NULL when supported, otherwise an owned diagnostic for the feature code used by flight_supports_native_window_feature. Release with flight_free_string."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_native_window_feature(
    window: *const FfiNativeWindowHandle,
    feature: u32,
) -> *mut std::ffi::c_char {
    ffi_desktop_reason(window, feature).map_or(std::ptr::null_mut(), ffi_native_owned_string)
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Copies physical dimensions and display scale together. Requires all three output pointers. False leaves outputs unchanged."]
#[doc = "flight-ffi lowering|param|window|handle|window"]
#[doc = "flight-ffi lowering|param|width|out-values|width"]
#[doc = "flight-ffi lowering|param|height|out-values|height"]
#[doc = "flight-ffi lowering|param|display_scale|out-values|display_scale"]
#[doc = "flight-ffi lowering|return|value"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_native_window_metrics(
    window: *const FfiNativeWindowHandle,
    width: *mut u32,
    height: *mut u32,
    display_scale: *mut f64,
) -> bool {
    if width.is_null() || height.is_null() || display_scale.is_null() {
        return false;
    }
    let Some(metrics) = ffi_desktop(window, |host| host.desktop_metrics()).flatten() else {
        return false;
    };
    unsafe {
        width.write(metrics.width_pixels);
        height.write(metrics.height_pixels);
        display_scale.write(metrics.display_scale);
    }
    true
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Hands a primary-button drag to the window manager. Use 8 to move or 0 through 7 for resize edges clockwise from the northwest corner."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_begin_native_window_drag(
    window: *const FfiNativeWindowHandle,
    edge: u32,
) -> bool {
    use ResizeEdge::*;
    let edge = match edge {
        8 => None,
        0..=7 => Some(
            [
                NorthWest, North, NorthEast, East, SouthEast, South, SouthWest, West,
            ][edge as usize],
        ),
        _ => return false,
    };
    ffi_desktop(window, |host| host.begin_window_drag(edge)).unwrap_or(false)
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Copies tightly packed RGBA8 pixels with a top-left pixel hot spot. The byte count must equal width times height times four."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_native_window_pixel_cursor(
    window: *const FfiNativeWindowHandle,
    rgba: *const u8,
    byte_count: usize,
    width: u16,
    height: u16,
    hot_x: u16,
    hot_y: u16,
) -> bool {
    if rgba.is_null()
        || hot_x >= width
        || hot_y >= height
        || byte_count as u64 != 4 * u64::from(width) * u64::from(height)
        || byte_count > isize::MAX as usize
    {
        return false;
    }
    ffi_desktop(window, |host| {
        host.set_pixel_cursor(
            unsafe { std::slice::from_raw_parts(rgba, byte_count) },
            width,
            height,
            hot_x,
            hot_y,
        )
    })
    .unwrap_or(false)
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Selects the system not-allowed cursor."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_native_window_not_allowed_cursor(
    window: *const FfiNativeWindowHandle,
) -> bool {
    ffi_desktop(window, |host| host.set_not_allowed_cursor()).unwrap_or(false)
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Returns 1 for light, 2 for dark or 0 when unavailable."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_native_window_theme(
    window: *const FfiNativeWindowHandle,
) -> u32 {
    ffi_desktop(window, |host| host.desktop_theme())
        .flatten()
        .map_or(0, |theme| theme as u32)
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Replaces the creator-thread theme callback. NULL removes it. The caller keeps context live through replacement, removal or window destruction. Reports 1 for light and 2 for dark."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_native_window_theme_listener(
    window: *const FfiNativeWindowHandle,
    callback: Option<extern "C" fn(*mut std::ffi::c_void, u32)>,
    context: *mut std::ffi::c_void,
) -> bool {
    ffi_desktop(window, |host| {
        host.set_theme_listener(callback.map(|f| {
            Box::new(move |theme: DesktopTheme| f(context, theme as u32))
                as Box<dyn Fn(DesktopTheme)>
        }))
    })
    .unwrap_or(false)
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Replaces the creator-thread drop listener. NULL removes it. If supplied, release runs once on replacement, removal, window destruction or immediate refusal. A NULL callback releases its incoming context immediately. Callback arguments are context, nonzero drop ID, part (1 begin, 2 file, 3 text, 4 complete), borrowed UTF-8 bytes (no terminator required) and byte count. Begin and complete carry NULL and zero. SDL preserves platform order and broadcasts windowless drops. Winit sends one file part per ID and cannot receive text."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_native_window_drop_listener(
    window: *const FfiNativeWindowHandle,
    callback: Option<
        extern "C" fn(*mut std::ffi::c_void, u64, u32, *const std::ffi::c_char, usize),
    >,
    context: *mut std::ffi::c_void,
    release: Option<extern "C" fn(*mut std::ffi::c_void)>,
) -> bool {
    let guard = FfiSignalCallbackRelease {
        ctx: context as usize,
        release,
    };
    ffi_desktop(window, |host| {
        host.set_drop_listener(callback.map(|f| {
            Box::new(move |id, part: DropPart<'_>| {
                let (kind, payload) = match part {
                    DropPart::Begin => (1, None),
                    DropPart::File(path) => (2, Some(path)),
                    DropPart::Text(text) => (3, Some(text)),
                    DropPart::Complete => (4, None),
                };
                f(
                    guard.ctx(),
                    id,
                    kind,
                    payload.map_or(std::ptr::null(), str::as_ptr).cast(),
                    payload.map_or(0, str::len),
                );
            }) as DropListener
        }))
    })
    .unwrap_or(false)
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Requests stacking without activation. Use 0 for back with NULL sibling, 1 for above sibling, 2 for below sibling."]
#[doc = "flight-ffi nullable|sibling"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_stack_native_window(
    window: *const FfiNativeWindowHandle,
    sibling: *const FfiNativeWindowHandle,
    position: u32,
) -> bool {
    ffi_desktop(window, |host| match position {
        0 if sibling.is_null() => host.stack_window(StackPosition::Back),
        1 | 2 => ffi_desktop(sibling, |peer| {
            host.stack_window(if position == 1 {
                StackPosition::Above(peer)
            } else {
                StackPosition::Below(peer)
            })
        })
        .unwrap_or(false),
        _ => false,
    })
    .unwrap_or(false)
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Requests or releases keyboard grab for this window."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_native_window_keyboard_grab(
    window: *const FfiNativeWindowHandle,
    enabled: bool,
) -> bool {
    ffi_desktop(window, |host| host.set_keyboard_grab(enabled)).unwrap_or(false)
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Confines the pointer to a nonempty client rectangle. Disable to release."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_native_window_pointer_rectangle(
    window: *const FfiNativeWindowHandle,
    enabled: bool,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
) -> bool {
    ffi_desktop(window, |host| {
        host.set_pointer_rectangle(enabled.then_some(PointerRectangle {
            x,
            y,
            width,
            height,
        }))
    })
    .unwrap_or(false)
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Applies fullscreen on the creator thread and reports whether the new state is observable."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_native_window_fullscreen(
    window: *const FfiNativeWindowHandle,
    enabled: bool,
) -> bool {
    ffi_desktop(window, |host| host.set_desktop_fullscreen(enabled)).unwrap_or(false)
}

#[doc = "flight-ffi section|FLIGHT_NATIVE_LOOP"]
#[doc = "flight-ffi contract|Returns 1 for fullscreen, 0 for windowed or -1 when unavailable."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_native_window_fullscreen(
    window: *const FfiNativeWindowHandle,
) -> i32 {
    ffi_desktop(window, |host| host.desktop_fullscreen())
        .flatten()
        .map_or(-1, i32::from)
}
