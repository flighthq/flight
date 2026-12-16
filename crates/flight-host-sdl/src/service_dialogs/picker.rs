//! flight-compiler: rust-only

use std::ffi::{CStr, CString, c_char, c_void};
use std::path::PathBuf;

use sdl3::sys::dialog::*;
use sdl3::sys::properties::*;

type Complete = Box<dyn FnOnce(Result<Vec<PathBuf>, ()>) + Send>;

// SDL borrows both the filter array and its strings until the asynchronous callback.
struct Picker {
    complete: Complete,
    filters: Vec<SDL_DialogFileFilter>,
    _strings: Vec<(CString, CString)>,
}

unsafe extern "C" fn complete_picker(data: *mut c_void, files: *const *const c_char, _: i32) {
    // SAFETY: SDL calls back exactly once with our allocation and a null-terminated list
    // of borrowed UTF-8 paths, or a null list for failure. Copy before returning to SDL.
    unsafe {
        let picker = Box::from_raw(data.cast::<Picker>());
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut paths = Vec::new();
            if files.is_null() {
                return (picker.complete)(Err(()));
            }
            let mut cursor = files;
            while !(*cursor).is_null() {
                let Ok(path) = CStr::from_ptr(*cursor).to_str() else {
                    return (picker.complete)(Err(()));
                };
                paths.push(PathBuf::from(path));
                cursor = cursor.add(1);
            }
            (picker.complete)(Ok(paths));
        }));
    }
}

pub(super) fn show_picker(
    kind: SDL_FileDialogType,
    title: Option<String>,
    location: Option<String>,
    multiple: bool,
    filters: Vec<(String, String)>,
    complete: Complete,
) {
    let strings = filters
        .into_iter()
        .map(|(name, pattern)| Ok((CString::new(name)?, CString::new(pattern)?)))
        .collect::<Result<Vec<_>, std::ffi::NulError>>();
    let (Ok(strings), Ok(title), Ok(location)) = (
        strings,
        title.map(CString::new).transpose(),
        location.map(CString::new).transpose(),
    ) else {
        return complete(Err(()));
    };
    let mut picker = Box::new(Picker {
        complete,
        filters: strings
            .iter()
            .map(|(name, pattern)| SDL_DialogFileFilter {
                name: name.as_ptr(),
                pattern: pattern.as_ptr(),
            })
            .collect(),
        _strings: strings,
    });
    // SAFETY: SDL copies string properties at setup. The callback owns all borrowed filter
    // storage once submitted, even if the platform calls it synchronously on launch failure.
    unsafe {
        let props = SDL_CreateProperties();
        if props.0 == 0 {
            return (picker.complete)(Err(()));
        }
        let ready = SDL_SetBooleanProperty(props, SDL_PROP_FILE_DIALOG_MANY_BOOLEAN, multiple)
            && title.is_none_or(|s| {
                SDL_SetStringProperty(props, SDL_PROP_FILE_DIALOG_TITLE_STRING, s.as_ptr())
            })
            && location.is_none_or(|s| {
                SDL_SetStringProperty(props, SDL_PROP_FILE_DIALOG_LOCATION_STRING, s.as_ptr())
            })
            && (picker.filters.is_empty()
                || (SDL_SetNumberProperty(
                    props,
                    SDL_PROP_FILE_DIALOG_NFILTERS_NUMBER,
                    picker.filters.len() as i64,
                ) && SDL_SetPointerProperty(
                    props,
                    SDL_PROP_FILE_DIALOG_FILTERS_POINTER,
                    picker.filters.as_mut_ptr().cast(),
                )));
        if ready {
            SDL_ShowFileDialogWithProperties(
                kind,
                Some(complete_picker),
                Box::into_raw(picker).cast(),
                props,
            );
        } else {
            (picker.complete)(Err(()));
        }
        SDL_DestroyProperties(props);
    }
}
