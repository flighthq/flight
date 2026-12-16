//! Exercise a real winit host with an isolated stand-in for the user's dialog choices.
#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
fn main() {
    use flight_dialog::{
        MessageDialogKind, MessageDialogOptions, show_confirm_dialog, show_message_dialog,
    };
    use flight_host_winit::*;
    use futures::executor::block_on;
    use std::os::unix::fs::PermissionsExt;

    if std::env::var_os("DISPLAY").is_none() && std::env::var_os("WAYLAND_DISPLAY").is_none() {
        eprintln!("SKIP winit message dialog without a display");
        return;
    }
    if std::env::var_os("FLIGHT_TEST_WINIT_DIALOG").is_none() {
        let root = std::env::temp_dir().join(format!("flight-winit-dialog-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let program = root.join("zenity");
        std::fs::write(
            &program,
            r#"#!/bin/sh
[ "$2" = --no-markup ] && [ "$3" = '--title=Test title' ] || exit 2
[ "$4" = '--text=<literal>

Extra detail' ] || exit 2
case "$1" in
  --warning) exit 0 ;;
  --question) [ "$5" = '--ok-label=Proceed' ] && [ "$6" = '--cancel-label=Stop' ] || exit 2
              exit 1 ;;
  *) exit 2 ;;
esac
"#,
        )
        .unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .env("FLIGHT_TEST_WINIT_DIALOG", "1")
            .env(
                "PATH",
                format!("{}:{}", root.display(), std::env::var("PATH").unwrap()),
            )
            .status()
            .unwrap();
        std::fs::remove_dir_all(root).unwrap();
        assert!(status.success());
        return;
    }
    let host = create_winit_host(&create_winit_host_options("Dialog", 320.0, 200.0, true)).unwrap();
    let dialog = get_winit_host_message_dialog(&host).clone();
    let mut options = MessageDialogOptions {
        title: Some("Test title".into()),
        message: "<literal>".into(),
        detail: Some("Extra detail".into()),
        kind: Some(MessageDialogKind::Warning),
        ..Default::default()
    };
    let result = block_on(show_message_dialog(&dialog, &options)).unwrap();
    assert_eq!(result.button_index, 0);
    assert!(!result.cancelled);
    options.buttons = Some(vec!["Proceed".into(), "Stop".into()]);
    assert!(!block_on(show_confirm_dialog(&dialog, &options)).unwrap());
    let result = block_on(show_message_dialog(&dialog, &options)).unwrap();
    assert_eq!(result.button_index, 1);
    assert!(result.cancelled);
    options.checkbox_label = Some("remember".into());
    assert!(block_on(show_message_dialog(&dialog, &options)).is_err());
    options.checkbox_label = None;
    destroy_winit_host(host).unwrap();
    assert!(block_on(show_message_dialog(&dialog, &options)).is_err());
}
