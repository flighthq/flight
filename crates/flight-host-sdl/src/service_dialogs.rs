//! flight-compiler: rust-only

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use flight_dialog::contract::*;
use flight_entity::contract::entries;
use flight_entity::{FlightError, FlightErrorKind, Ref};
use flight_host::ProviderRef;
use flight_stream::{AbortSignal, is_abort_signal_aborted, throw_if_aborted};
use futures::FutureExt;
use futures::channel::oneshot;
use futures::future::{Either, Shared, select};
use sdl3::dialog::{self, DialogFileFilter};
use sdl3::messagebox::{self, ButtonData, ClickedButton, MessageBoxButtonFlag, MessageBoxFlag};
use sdl3::video::Window;

type DialogJob = Box<dyn FnOnce() + Send>;

pub(crate) struct ServiceDialogs {
    commands: Mutex<Option<Vec<DialogJob>>>,
    disposed: Shared<oneshot::Receiver<()>>,
    dispose: Mutex<Option<oneshot::Sender<()>>>,
}

pub(crate) fn create_service_dialog_capabilities(
    dialogs: &Arc<ServiceDialogs>,
    provider: &ProviderRef,
) -> HostDialogCapabilities {
    let directory = dialogs.clone();
    let open = dialogs.clone();
    let save = dialogs.clone();
    let confirm = dialogs.clone();
    let message = dialogs.clone();
    HostDialogCapabilities {
        directory_open: Some(HostDirectoryOpenDialogCapability {
            provider: provider.clone(),
            open: Arc::new(move |options| {
                submit_dialog(
                    &directory,
                    options.and_then(|options| options.signal.clone()),
                    |resolve| {
                        dialog::show_open_folder_dialog(
                            None::<&Path>,
                            false,
                            None::<&Window>,
                            Box::new(move |paths, _| {
                                resolve(Ok(match paths {
                                    Ok(paths) => match paths.first() {
                                        Some(path) => match selected_path(
                                            path,
                                            FileDialogHandleKind::Directory,
                                        ) {
                                            Some(handle) => DirectoryOpenDialogResult::Selected(
                                                FileDialogHandleSelection { handle },
                                            ),
                                            None => DirectoryOpenDialogResult::DirectoryOpenFailed,
                                        },
                                        None => DirectoryOpenDialogResult::Cancelled,
                                    },
                                    Err(_) => DirectoryOpenDialogResult::DirectoryOpenFailed,
                                }));
                            }),
                        );
                    },
                )
            }),
        }),
        file_open: Some(HostFileOpenDialogCapability {
            provider: provider.clone(),
            open: Arc::new(move |options| {
                let options = options.clone();
                submit_dialog(&open, options.signal.clone(), move |resolve| {
                    open_files(options, resolve)
                })
            }),
        }),
        file_save: Some(HostFileSaveDialogCapability {
            provider: provider.clone(),
            save: Arc::new(move |options| {
                let options = options.clone();
                submit_dialog(&save, options.signal.clone(), move |resolve| {
                    save_file(options, resolve)
                })
            }),
        }),
        message: Some(HostMessageDialogCapability {
            provider: provider.clone(),
            confirm: Arc::new(move |options| {
                let options = options.clone();
                submit_dialog(&confirm, options.signal.clone(), move |resolve| {
                    resolve(
                        show_message(&options, true)
                            .map(|result| !result.cancelled && result.button_index == 0),
                    );
                })
            }),
            message: Arc::new(move |options| {
                let options = options.clone();
                submit_dialog(&message, options.signal.clone(), move |resolve| {
                    resolve(show_message(&options, false));
                })
            }),
        }),
        ..HostDialogCapabilities::default()
    }
}

pub(crate) fn create_service_dialogs() -> ServiceDialogs {
    let (dispose, disposed) = oneshot::channel();
    ServiceDialogs {
        commands: Mutex::new(Some(Vec::new())),
        disposed: disposed.shared(),
        dispose: Mutex::new(Some(dispose)),
    }
}

fn dialog_error(message: &str) -> FlightError {
    FlightError {
        kind: FlightErrorKind::NotSupportedError,
        message: message.to_string(),
    }
}

fn dialog_filters(
    filters: Option<&[FileDialogFilter]>,
) -> Result<Vec<(String, String)>, FlightError> {
    let mut patterns = Vec::new();
    for filter in filters.unwrap_or_default() {
        let mut accept = Vec::new();
        entries(&mut accept, &filter.accept);
        let extensions: Vec<_> = accept
            .iter()
            .flat_map(|(_, extensions)| {
                extensions
                    .iter()
                    .map(|extension| extension.trim_start_matches('.'))
            })
            .collect();
        if filter.name.contains('\0')
            || extensions
                .iter()
                .any(|value| value.is_empty() || value.contains(['\0', ';', '/', '\\']))
        {
            return Err(dialog_error("invalid SDL dialog filter"));
        }
        if extensions.is_empty() && !accept.is_empty() {
            return Err(dialog_error(
                "SDL dialog filters require explicit extensions",
            ));
        }
        let pattern = if extensions.is_empty() {
            "*".to_string()
        } else {
            extensions.join(";")
        };
        patterns.push((filter.name.clone(), pattern));
    }
    Ok(patterns)
}

fn open_files(
    options: OpenFileDialogOptions,
    resolve: Box<dyn FnOnce(Result<FileOpenDialogResult, FlightError>) + Send>,
) {
    let filters = match dialog_filters(options.filters.as_deref()) {
        Ok(filters) => filters,
        Err(error) => {
            resolve(Err(error));
            return;
        }
    };
    let sdl_filters: Vec<_> = filters
        .iter()
        .map(|(name, pattern)| DialogFileFilter { name, pattern })
        .collect();
    let _ = dialog::show_open_file_dialog(
        &sdl_filters,
        None::<&Path>,
        options.multiple.unwrap_or(false),
        None::<&Window>,
        Box::new(move |paths, _| {
            resolve(Ok(match paths {
                Ok(paths) if paths.is_empty() => FileOpenDialogResult::Cancelled,
                Ok(paths) => match paths
                    .iter()
                    .map(|path| selected_open_file(path))
                    .collect()
                {
                    Some(handles) => {
                        FileOpenDialogResult::Selected(FileDialogSelection { handles })
                    }
                    None => FileOpenDialogResult::FileOpenFailed,
                },
                Err(_) => FileOpenDialogResult::FileOpenFailed,
            }));
        }),
    );
}

fn open_selected_file(path: &Path) -> io::Result<File> {
    #[cfg(unix)]
    let file = {
        use rustix::fs::{Mode, OFlags, open};
        // A picker can return a special file. Opening it must not wait for a peer.
        File::from(open(
            path,
            OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NONBLOCK,
            Mode::empty(),
        )?)
    };
    #[cfg(not(unix))]
    let file = if path.metadata()?.is_file() {
        File::open(path)?
    } else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected a regular file",
        ));
    };
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected a regular file",
        ));
    }
    Ok(file)
}

pub(crate) fn pump_service_dialogs(dialogs: &ServiceDialogs) {
    let jobs = dialogs
        .commands
        .lock()
        .unwrap()
        .as_mut()
        .map(std::mem::take);
    if let Some(jobs) = jobs {
        for job in jobs {
            job();
        }
    }
}

fn read_selected_file<T: Send + 'static>(
    file: &Arc<Mutex<File>>,
    signal: Option<&AbortSignal>,
    read: impl FnOnce(&mut File) -> io::Result<T> + Send + 'static,
) -> DialogProviderFuture<Option<T>> {
    let file = file.clone();
    let signal = signal.cloned();
    Box::pin(async move {
        if let Some(signal) = &signal {
            throw_if_aborted(signal);
        }
        let mut file = file.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        file.seek(SeekFrom::Start(0))
            .and_then(|_| read(&mut file))
            .map(Some)
            .map_err(|error| FlightError {
                kind: FlightErrorKind::NotReadableError,
                message: error.to_string(),
            })
    })
}

fn save_file(
    options: SaveFileDialogOptions,
    resolve: Box<dyn FnOnce(Result<FileSaveDialogResult, FlightError>) + Send>,
) {
    let filters = match dialog_filters(options.filters.as_deref()) {
        Ok(filters) => filters,
        Err(error) => {
            resolve(Err(error));
            return;
        }
    };
    if options
        .default_name
        .as_ref()
        .is_some_and(|name| name.contains(['\0', '/', '\\']) || name == "." || name == "..")
    {
        resolve(Err(dialog_error(
            "SDL save dialog requires a plain default file name",
        )));
        return;
    }
    let sdl_filters: Vec<_> = filters
        .iter()
        .map(|(name, pattern)| DialogFileFilter { name, pattern })
        .collect();
    let _ = dialog::show_save_file_dialog(
        &sdl_filters,
        options.default_name.map(PathBuf::from),
        None::<&Window>,
        Box::new(move |paths, _| {
            resolve(Ok(match paths {
                Ok(paths) => match paths.first() {
                    Some(path) => match selected_path(path, FileDialogHandleKind::File) {
                        Some(handle) => {
                            FileSaveDialogResult::Selected(FileDialogHandleSelection { handle })
                        }
                        None => FileSaveDialogResult::FileSaveFailed,
                    },
                    None => FileSaveDialogResult::Cancelled,
                },
                Err(_) => FileSaveDialogResult::FileSaveFailed,
            }));
        }),
    );
}

fn selected_open_file(path: &Path) -> Option<Ref<FileDialogHandle>> {
    let (name, display_path) = selected_path_metadata(path)?;
    // Both readers retain the selected file across renames or replacement of the path.
    let file = Arc::new(Mutex::new(open_selected_file(path).ok()?));
    let binary_file = file.clone();
    Some(create_file_dialog_handle_with_retained_reads(
        name,
        display_path,
        Arc::new(move |signal| {
            read_selected_file(&binary_file, signal, |file| {
                let mut bytes = Vec::new();
                file.read_to_end(&mut bytes)?;
                Ok(bytes.into_boxed_slice())
            })
        }),
        Arc::new(move |signal| {
            read_selected_file(&file, signal, |file| {
                let mut text = String::new();
                file.read_to_string(&mut text)?;
                Ok(text)
            })
        }),
    ))
}

fn selected_path(path: &Path, kind: FileDialogHandleKind) -> Option<Ref<FileDialogHandle>> {
    let (name, display_path) = selected_path_metadata(path)?;
    Some(create_file_dialog_handle(
        kind,
        name,
        Some(display_path),
        None,
    ))
}

fn selected_path_metadata(path: &Path) -> Option<(&str, &str)> {
    // SDL can report Android content URIs, which do not carry native path authority.
    if !path.is_absolute() {
        return None;
    }
    let display_path = path.to_str()?;
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or(display_path);
    Some((name, display_path))
}

fn show_message(
    options: &MessageDialogOptions,
    confirm: bool,
) -> Result<MessageDialogResult, FlightError> {
    if options.checkbox_label.is_some() || options.checkbox_checked.is_some() {
        return Err(dialog_error("SDL message boxes cannot display a checkbox"));
    }
    if options.parent_window.is_some() {
        return Err(dialog_error(
            "the independent SDL service owner has no parent window",
        ));
    }
    let default_labels = if confirm {
        vec!["OK".to_string(), "Cancel".to_string()]
    } else {
        vec!["OK".to_string()]
    };
    let labels = options
        .buttons
        .as_ref()
        .filter(|labels| !labels.is_empty())
        .unwrap_or(&default_labels);
    let default_id = options.default_id.unwrap_or(0);
    let cancel_id = options.cancel_id.unwrap_or(if confirm { 1 } else { -1 });
    let buttons: Vec<_> = labels
        .iter()
        .enumerate()
        .map(|(index, text)| {
            let button_id = index as i32;
            let mut flags = MessageBoxButtonFlag::NOTHING;
            flags.set(
                MessageBoxButtonFlag::RETURNKEY_DEFAULT,
                button_id == default_id,
            );
            flags.set(
                MessageBoxButtonFlag::ESCAPEKEY_DEFAULT,
                button_id == cancel_id,
            );
            ButtonData {
                flags,
                button_id,
                text,
            }
        })
        .collect();
    let flags = match options.kind {
        Some(MessageDialogKind::Warning) => MessageBoxFlag::WARNING,
        Some(MessageDialogKind::Error) => MessageBoxFlag::ERROR,
        _ => MessageBoxFlag::INFORMATION,
    };
    let message = options.detail.as_ref().map_or_else(
        || options.message.clone(),
        |detail| format!("{}\n\n{detail}", options.message),
    );
    let result = messagebox::show_message_box(
        flags,
        &buttons,
        options.title.as_deref().unwrap_or("Flight"),
        &message,
        None::<&Window>,
        None::<messagebox::MessageBoxColorScheme>,
    )
    .map_err(|error| dialog_error(&error.to_string()))?;
    let (button_index, cancelled) = match result {
        ClickedButton::CloseButton => (-1, true),
        ClickedButton::CustomButton(button) => (button.button_id, button.button_id == cancel_id),
    };
    Ok(MessageDialogResult {
        button_index,
        cancelled,
        checkbox_checked: false,
    })
}

pub(crate) fn shutdown_service_dialogs(dialogs: &ServiceDialogs) {
    let jobs = dialogs.commands.lock().unwrap().take();
    if let Some(dispose) = dialogs.dispose.lock().unwrap().take() {
        let _ = dispose.send(());
    }
    drop(jobs);
}

fn submit_dialog<T: Send + 'static>(
    dialogs: &ServiceDialogs,
    signal: Option<AbortSignal>,
    show: impl FnOnce(Box<dyn FnOnce(Result<T, FlightError>) + Send>) + Send + 'static,
) -> DialogProviderFuture<T> {
    let mut commands = dialogs.commands.lock().unwrap();
    let Some(commands) = commands.as_mut() else {
        return Box::pin(async { Err(dialog_error("the SDL dialog owner is disposed")) });
    };
    let (sender, receiver) = oneshot::channel();
    commands.push(Box::new(move || {
        if signal.as_ref().is_some_and(is_abort_signal_aborted) {
            let _ = sender.send(Err(dialog_error("the SDL dialog request was cancelled")));
            return;
        }
        show(Box::new(move |result| {
            let result = if signal.as_ref().is_some_and(is_abort_signal_aborted) {
                Err(dialog_error("the SDL dialog request was cancelled"))
            } else {
                result
            };
            let _ = sender.send(result);
        }));
    }));
    let disposed = dialogs.disposed.clone();
    Box::pin(async move {
        match select(disposed, receiver).await {
            Either::Right((Ok(result), _)) => result,
            Either::Right((Err(_), _)) => Err(dialog_error("SDL could not start the dialog")),
            Either::Left(_) => Err(dialog_error("the SDL dialog owner is disposed")),
        }
    })
}
