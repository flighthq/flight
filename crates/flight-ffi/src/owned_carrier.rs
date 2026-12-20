//! Provenance for SDK boxes whose addresses must remain usable by raw-pointer
//! consumers. Unknown addresses still follow the SDK's pointer contract. This
//! records live types only, it does not extend lifetimes or serialize SDK use.
use std::any::TypeId;
use std::collections::BTreeMap;
use std::sync::Mutex;

static LIVE: Mutex<BTreeMap<usize, TypeId>> = Mutex::new(BTreeMap::new());

pub(crate) fn issue<T: 'static>(value: Box<T>) -> *mut T {
    const { assert!(size_of::<T>() > 0 && align_of::<T>() > 1) }
    let ptr = Box::into_raw(value);
    LIVE.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .insert(ptr.addr(), TypeId::of::<T>());
    return ptr;
}

// A token may only continue to a wrapper's existing typed resolver.
pub(crate) fn accepts<T: 'static>(ptr: *const T, resolves_tokens: bool) -> bool {
    if super::ffi_is_registry_token_shaped(ptr.addr()) {
        return resolves_tokens;
    }
    return LIVE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&ptr.addr())
        .is_none_or(|kind| *kind == TypeId::of::<T>());
}

// A raw carrier argument: an address that is provably not a `T` is refused, NULL and unknown
// addresses (SDK pointers this registry never issued) keep the argument's own contract. An odd
// address cannot hold an aligned `T`, and an address issued as another type holds that type.
pub(crate) fn accepts_raw<T: 'static>(ptr: *const T) -> bool {
    if ptr.is_null() {
        return true;
    }
    if align_of::<T>() > 1 && super::ffi_is_registry_token_shaped(ptr.addr()) {
        return false;
    }
    return LIVE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&ptr.addr())
        .is_none_or(|kind| *kind == TypeId::of::<T>());
}

// Retire at the actual ownership transfer, after all other guards succeeded.
// Never hold the registry lock while dropping a value or calling the SDK.
pub(crate) unsafe fn take<T: 'static>(ptr: *mut T) -> Box<T> {
    LIVE.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .remove(&ptr.addr());
    return unsafe { Box::from_raw(ptr) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_only_the_lifetime_of_the_issued_box() {
        let sdk_value = 1_u64;
        assert!(accepts(&sdk_value, false));
        let issued = issue(Box::new(42_u64));
        assert!(accepts(issued, false));
        assert!(!accepts(issued.cast::<i64>(), false));
        assert!(!accepts(issued.cast::<i64>(), true));
        // Hold the allocation through the check so address reuse cannot race it.
        let value = unsafe { take(issued) };
        assert_eq!(*value, 42);
        assert!(!LIVE.lock().unwrap().contains_key(&issued.addr()));
    }

    #[test]
    fn refuses_raw_tokens_and_live_boxes_of_another_type() {
        let sdk_value = 7_u64;
        assert!(accepts_raw(&sdk_value));
        assert!(accepts_raw(std::ptr::null::<u64>()));
        assert!(!accepts_raw(std::ptr::without_provenance::<u64>(0x1001)));
        // A byte has no alignment to rule a token out.
        assert!(accepts_raw(std::ptr::without_provenance::<u8>(0x1001)));
        let issued = issue(Box::new(42_u64));
        assert!(accepts_raw(issued));
        assert!(!accepts_raw(issued.cast::<i64>()));
        let value = unsafe { take(issued) };
        assert_eq!(*value, 42);
    }
}
