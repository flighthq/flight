//! flight-compiler: target-native

mod host_explain;
mod shortcut;
mod shortcut_explicit_dependency;
mod shortcut_key_name;
mod sugar;
mod types;

pub mod contract;

// Public lane: the twenty functions named by pinned TS `index.ts`, the explicit D5 state factory,
// the Rust assignment bridges for the nine exact key subsets, and the locally owned types their
// signatures require. `initialize_global_shortcut` and D9e string-table helpers remain in
// `contract`.
pub use contract::attach_global_shortcut;
pub use contract::create_global_shortcut;
pub use contract::create_shortcut_state;
pub use contract::destroy_shortcut_trigger;
pub use contract::detach_global_shortcut;
pub use contract::dispose_global_shortcut;
pub use contract::equals_accelerator;
pub use contract::find_accelerator_conflict;
pub use contract::format_accelerator_for_display;
pub use contract::get_accelerator_key;
pub use contract::get_accelerator_key_label;
pub use contract::get_accelerator_modifier_label;
pub use contract::get_accelerator_modifiers;
pub use contract::is_accelerator_valid;
pub use contract::make_parsed_accelerator;
pub use contract::normalize_accelerator;
pub use contract::parse_accelerator;
pub use contract::parse_accelerator_detailed;
pub use contract::query_global_shortcut_conflict;
pub use contract::query_global_shortcut_registration;
pub use contract::resolve_command_or_control_modifier;
pub use contract::shortcut_digit_key_name_to_key_name;
pub use contract::shortcut_editing_key_name_to_key_name;
pub use contract::shortcut_function_key_name_to_key_name;
pub use contract::shortcut_key_name_to_digit_key_name;
pub use contract::shortcut_key_name_to_editing_key_name;
pub use contract::shortcut_key_name_to_function_key_name;
pub use contract::shortcut_key_name_to_letter_key_name;
pub use contract::shortcut_key_name_to_lock_key_name;
pub use contract::shortcut_key_name_to_media_key_name;
pub use contract::shortcut_key_name_to_navigation_key_name;
pub use contract::shortcut_key_name_to_numpad_key_name;
pub use contract::shortcut_key_name_to_punctuation_key_name;
pub use contract::shortcut_letter_key_name_to_key_name;
pub use contract::shortcut_lock_key_name_to_key_name;
pub use contract::shortcut_media_key_name_to_key_name;
pub use contract::shortcut_navigation_key_name_to_key_name;
pub use contract::shortcut_numpad_key_name_to_key_name;
pub use contract::shortcut_punctuation_key_name_to_key_name;

pub use contract::Accelerator;
pub use contract::AcceleratorParseError;
pub use contract::AcceleratorParseErrorReason;
pub use contract::CreateGlobalShortcutOutcome;
pub use contract::CreateGlobalShortcutOutcomeCreated;
pub use contract::CreateGlobalShortcutOutcomeUnparseable;
pub use contract::CreateGlobalShortcutReason;
pub use contract::GlobalShortcut;
pub use contract::GlobalShortcutAttachOutcome;
pub use contract::GlobalShortcutAttachReason;
pub use contract::GlobalShortcutDetachOutcome;
pub use contract::GlobalShortcutDetachReason;
pub use contract::GlobalShortcutQueryOutcome;
pub use contract::GlobalShortcutQueryOutcomeNotRegistered;
pub use contract::GlobalShortcutQueryOutcomeQueryProviderFailed;
pub use contract::GlobalShortcutQueryOutcomeRegistered;
pub use contract::GlobalShortcutQueryOutcomeUnparseable;
pub use contract::GlobalShortcutQueryReason;
pub use contract::HostShortcutCapabilities;
pub use contract::HostShortcutQueryCapability;
pub use contract::HostShortcutTriggerCapability;
pub use contract::ParsedAccelerator;
pub use contract::ShortcutDigitKeyName;
pub use contract::ShortcutEditingKeyName;
pub use contract::ShortcutFunctionKeyName;
pub use contract::ShortcutKeyName;
pub use contract::ShortcutLetterKeyName;
pub use contract::ShortcutLockKeyName;
pub use contract::ShortcutMediaKeyName;
pub use contract::ShortcutModifier;
pub use contract::ShortcutNavigationKeyName;
pub use contract::ShortcutNumpadKeyName;
pub use contract::ShortcutPunctuationKeyName;
pub use contract::ShortcutState;
pub use contract::ShortcutTriggerDestroyFuture;
pub use contract::ShortcutTriggerDestroyResult;
pub use contract::ShortcutTriggerListener;
pub use contract::ShortcutTriggerQueryFuture;
pub use contract::ShortcutTriggerQueryResult;
pub use contract::ShortcutTriggerSubscribeFuture;
pub use contract::ShortcutTriggerSubscribeOutcome;
pub use contract::ShortcutTriggerSubscribeOutcomeRefused;
pub use contract::ShortcutTriggerSubscribeOutcomeSubscribed;
pub use contract::ShortcutTriggerSubscribeReason;
pub use contract::ShortcutTriggerSubscribeResult;
pub use contract::ShortcutTriggerSubscription;
pub use contract::ShortcutTriggerUnsubscribeFuture;
pub use contract::ShortcutTriggerUnsubscribeOutcome;
pub use contract::ShortcutTriggerUnsubscribeReason;
pub use contract::ShortcutTriggerUnsubscribeResult;
pub use contract::{ProviderRef, Record, Unknown};

#[cfg(all(test, feature = "object-api"))]
pub(crate) mod test_support {
    use std::future::Future;
    use std::pin::pin;
    use std::sync::Arc;
    use std::task::{Context, Poll, Wake, Waker};

    struct NoopWake;

    impl Wake for NoopWake {
        fn wake(self: Arc<Self>) {}
    }

    pub(crate) fn block_on<F: Future>(future: F) -> F::Output {
        let waker = Waker::from(Arc::new(NoopWake));
        let mut context = Context::from_waker(&waker);
        let mut future = pin!(future);
        loop {
            if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
                return output;
            }
            std::thread::yield_now();
        }
    }
}
