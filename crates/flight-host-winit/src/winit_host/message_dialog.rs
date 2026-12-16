//! flight-compiler: target-native

use std::sync::Arc;
use std::sync::atomic::Ordering;

use flight_dialog::{
    HostMessageDialogCapability, MessageDialogKind, MessageDialogOptions, MessageDialogResult,
};
use flight_entity::{FlightError, FlightErrorKind};

use super::ProviderState;

pub(super) fn create_message_dialog(state: &Arc<ProviderState>) -> HostMessageDialogCapability {
    let message = Arc::downgrade(state);
    let confirm = message.clone();
    HostMessageDialogCapability {
        provider: state.provider.clone(),
        message: Arc::new(move |options| {
            let state = message.clone();
            let options = options.clone();
            Box::pin(async move { show(state.upgrade(), &options, false) })
        }),
        confirm: Arc::new(move |options| {
            let state = confirm.clone();
            let options = options.clone();
            Box::pin(async move {
                show(state.upgrade(), &options, true).map(|result| !result.cancelled)
            })
        }),
    }
}

fn error(message: &str) -> FlightError {
    FlightError {
        kind: FlightErrorKind::NotSupportedError,
        message: message.to_owned(),
    }
}

fn show(
    state: Option<Arc<ProviderState>>,
    options: &MessageDialogOptions,
    confirm: bool,
) -> Result<MessageDialogResult, FlightError> {
    if !state.is_some_and(|state| state.alive.load(Ordering::Acquire)) {
        return Err(error("the winit window is no longer live"));
    }
    if options.parent_window.is_some()
        || options.checkbox_label.is_some()
        || options.checkbox_checked.is_some()
    {
        return Err(error(
            "winit message dialogs do not support parent windows or checkboxes",
        ));
    }
    let buttons = options.buttons.as_deref().unwrap_or_default();
    if buttons.len() > 2
        || options.default_id.unwrap_or(0) != 0
        || options.cancel_id.is_some_and(|id| id != 1)
    {
        return Err(error(
            "winit supports an affirmative button followed by an optional cancel button",
        ));
    }
    let cancelled = || {
        options
            .signal
            .as_ref()
            .is_some_and(flight_stream::is_abort_signal_aborted)
    };
    if cancelled() {
        return Err(error("dialog request cancelled"));
    }
    let message = match &options.detail {
        Some(detail) => format!("{}\n\n{detail}", options.message),
        None => options.message.clone(),
    };
    let question = confirm || buttons.len() == 2;
    let accepted = show_native(
        options.title.as_deref().unwrap_or("Flight"),
        &message,
        options.kind,
        buttons,
        question,
    )?;
    if cancelled() {
        return Err(error("dialog request cancelled"));
    }
    Ok(MessageDialogResult {
        button_index: if accepted {
            0
        } else if question {
            1
        } else {
            -1
        },
        cancelled: !accepted,
        checkbox_checked: false,
    })
}

#[cfg(target_os = "linux")]
fn show_native(
    title: &str,
    message: &str,
    kind: Option<MessageDialogKind>,
    buttons: &[String],
    question: bool,
) -> Result<bool, FlightError> {
    let mut command = std::process::Command::new("zenity");
    command.arg(match (question, kind) {
        (true, _) => "--question",
        (_, Some(MessageDialogKind::Error)) => "--error",
        (_, Some(MessageDialogKind::Warning)) => "--warning",
        _ => "--info",
    });
    command
        .arg("--no-markup")
        .arg(format!("--title={title}"))
        .arg(format!("--text={message}"));
    if let Some(ok) = buttons.first() {
        command.arg(format!("--ok-label={ok}"));
    }
    if let Some(cancel) = buttons.get(1) {
        command.arg(format!("--cancel-label={cancel}"));
    }
    match command
        .status()
        .map_err(|err| error(&format!("cannot start zenity: {err}")))?
        .code()
    {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(error("zenity could not display the message")),
    }
}

#[cfg(target_os = "macos")]
fn show_native(
    title: &str,
    message: &str,
    _: Option<MessageDialogKind>,
    buttons: &[String],
    question: bool,
) -> Result<bool, FlightError> {
    // User text is always argv data, never part of the script.
    let script = r#"on run argv
    set choices to {item 3 of argv}
    if count of argv is 4 then set beginning of choices to item 4 of argv
    try
        set answer to display dialog (item 2 of argv) with title (item 1 of argv) buttons choices default button (item 3 of argv)
        return button returned of answer is (item 3 of argv)
    on error number -128
        return false
    end try
end run"#;
    let mut command = std::process::Command::new("/usr/bin/osascript");
    command.args([
        "-e",
        script,
        "--",
        title,
        message,
        buttons.first().map_or("OK", String::as_str),
    ]);
    if question {
        command.arg(buttons.get(1).map_or("Cancel", String::as_str));
    }
    let output = command.output().map_err(|err| error(&err.to_string()))?;
    if !output.status.success() {
        return Err(error("could not display macOS dialog"));
    }
    Ok(output.stdout.starts_with(b"true"))
}

#[cfg(windows)]
fn show_native(
    title: &str,
    message: &str,
    kind: Option<MessageDialogKind>,
    buttons: &[String],
    question: bool,
) -> Result<bool, FlightError> {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(
            parent: *mut std::ffi::c_void,
            message: *const u16,
            caption: *const u16,
            flags: u32,
        ) -> i32;
    }
    if !buttons.is_empty() || title.contains('\0') || message.contains('\0') {
        return Err(error(
            "MessageBoxW requires standard buttons and NUL-free strings",
        ));
    }
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
    let flags = match kind {
        Some(MessageDialogKind::Error) => 0x10,
        Some(MessageDialogKind::Warning) => 0x30,
        _ => 0x40,
    } | u32::from(question);
    // SAFETY: both UTF-16 buffers remain live and terminated for this synchronous call.
    match unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            wide(message).as_ptr(),
            wide(title).as_ptr(),
            flags,
        )
    } {
        1 => Ok(true),
        2 => Ok(false),
        _ => Err(error("MessageBoxW failed")),
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn show_native(
    _: &str,
    _: &str,
    _: Option<MessageDialogKind>,
    _: &[String],
    _: bool,
) -> Result<bool, FlightError> {
    Err(error("no desktop dialog backend"))
}
