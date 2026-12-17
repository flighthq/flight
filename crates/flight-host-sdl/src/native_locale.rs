//! Native SDL locale discovery for the application capability.

//! flight-compiler: target-native

use std::ffi::CStr;
use std::sync::Arc;

use flight_app::HostAppLocaleCapability;
use flight_host::ProviderRef;

pub(crate) fn create_sdl_app_locale_capability(provider: &ProviderRef) -> HostAppLocaleCapability {
    let preferred = Arc::new(get_sdl_preferred_locales());
    let locale = preferred.first().cloned().unwrap_or_default();
    let preferred_for_get = preferred.clone();
    let locale_for_get = locale.clone();
    return HostAppLocaleCapability {
        provider: provider.clone(),
        get_locale: Arc::new(move || locale_for_get.clone()),
        get_preferred_system_languages: Arc::new(move || (*preferred_for_get).clone()),
        get_system_locale: Arc::new(move || locale.clone()),
    };
}

fn get_sdl_preferred_locales() -> Vec<String> {
    let mut count = 0;
    let locales = unsafe { sdl3::sys::locale::SDL_GetPreferredLocales(&mut count) };
    if locales.is_null() {
        return Vec::new();
    }
    if count <= 0 {
        // SAFETY: SDL_GetPreferredLocales returned this allocation for release with SDL_free.
        unsafe { sdl3::sys::stdinc::SDL_free(locales.cast()) };
        return Vec::new();
    }
    let entries = unsafe { std::slice::from_raw_parts(locales, count as usize) };
    let mut preferred = Vec::with_capacity(entries.len());
    for locale in entries {
        let Some(locale) = (unsafe { locale.as_ref() }) else {
            continue;
        };
        if locale.language.is_null() {
            continue;
        }
        let Ok(language) = (unsafe { CStr::from_ptr(locale.language) }).to_str() else {
            continue;
        };
        let country = if locale.country.is_null() {
            None
        } else {
            unsafe { CStr::from_ptr(locale.country) }.to_str().ok()
        };
        if let Some(value) = locale_from_parts(language, country)
            && !preferred.contains(&value)
        {
            preferred.push(value);
        }
    }
    // SAFETY: SDL_GetPreferredLocales returns one allocation whose documented release is SDL_free.
    unsafe { sdl3::sys::stdinc::SDL_free(locales.cast()) };
    return preferred;
}

fn locale_from_parts(language: &str, country: Option<&str>) -> Option<String> {
    let language = language.trim().replace('_', "-");
    if language.is_empty() {
        return None;
    }
    let country = country.map(str::trim).filter(|value| !value.is_empty());
    return Some(match country {
        Some(country) => format!("{language}-{}", country.replace('_', "-")),
        None => language,
    });
}

/// Reads an SDL standard folder without initializing video or creating a window.
pub fn get_sdl_user_folder(kind: u32) -> Option<String> {
    use sdl3::sys::filesystem::{SDL_Folder, SDL_GetUserFolder};
    if kind >= SDL_Folder::COUNT.0 as u32 {
        return None;
    }
    // SDL owns this NUL-terminated path. Copy it immediately, and never free it.
    let path = unsafe { SDL_GetUserFolder(SDL_Folder(kind as i32)) };
    if path.is_null() {
        return None;
    }
    unsafe { CStr::from_ptr(path) }
        .to_str()
        .ok()
        .map(str::to_owned)
}

/// Reads a preferred language by zero-based index, without requiring a window.
pub fn get_sdl_preferred_locale(index: u32) -> Option<String> {
    get_sdl_preferred_locales().into_iter().nth(index as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composes_sdl_language_and_country_as_bcp_47() {
        assert_eq!(
            locale_from_parts("en", Some("GB")),
            Some("en-GB".to_string())
        );
        assert_eq!(
            locale_from_parts("zh_Hant", Some("TW")),
            Some("zh-Hant-TW".to_string())
        );
        assert_eq!(locale_from_parts("fr", None), Some("fr".to_string()));
        assert_eq!(locale_from_parts("", Some("US")), None);
    }
}
