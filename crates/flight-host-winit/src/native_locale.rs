//! Native process locale discovery for the application capability.

//! flight-compiler: target-native

use std::sync::Arc;

use flight_app::HostAppLocaleCapability;
use flight_host::ProviderRef;

struct NativeLocaleSnapshot {
    locale: String,
    preferred: Vec<String>,
    system_locale: String,
}

pub(crate) fn create_winit_app_locale_capability(
    provider: &ProviderRef,
) -> HostAppLocaleCapability {
    let snapshot = process_locale_snapshot();
    let preferred = Arc::new(snapshot.preferred);
    let preferred_for_get = preferred.clone();
    let locale = snapshot.locale;
    let locale_for_get = locale.clone();
    let system_locale = snapshot.system_locale;
    return HostAppLocaleCapability {
        provider: provider.clone(),
        get_locale: Arc::new(move || locale_for_get.clone()),
        get_preferred_system_languages: Arc::new(move || (*preferred_for_get).clone()),
        get_system_locale: Arc::new(move || system_locale.clone()),
    };
}

fn native_locale_snapshot(
    language: Option<&str>,
    lc_all: Option<&str>,
    lc_messages: Option<&str>,
    lang: Option<&str>,
) -> NativeLocaleSnapshot {
    let system_locale = [lc_all, lc_messages, lang]
        .into_iter()
        .flatten()
        .find_map(normalize_environment_locale)
        .unwrap_or_default();
    let mut preferred = Vec::new();
    for locale in language
        .into_iter()
        .flat_map(|value| value.split(':'))
        .filter_map(normalize_environment_locale)
    {
        if !preferred.contains(&locale) {
            preferred.push(locale);
        }
    }
    if !system_locale.is_empty() && !preferred.contains(&system_locale) {
        preferred.push(system_locale.clone());
    }
    let locale = preferred.first().cloned().unwrap_or_default();
    return NativeLocaleSnapshot {
        locale,
        preferred,
        system_locale,
    };
}

fn normalize_environment_locale(value: &str) -> Option<String> {
    let value = value.trim();
    let value = value
        .split_once('.')
        .map_or(value, |(locale, _encoding)| locale);
    let value = value
        .split_once('@')
        .map_or(value, |(locale, _modifier)| locale);
    if value.is_empty() || value.eq_ignore_ascii_case("C") || value.eq_ignore_ascii_case("POSIX") {
        return None;
    }
    let value = value.replace('_', "-");
    if !value
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || character == '-')
        || value.starts_with('-')
        || value.ends_with('-')
        || value.contains("--")
    {
        return None;
    }
    return Some(value);
}

fn process_locale_snapshot() -> NativeLocaleSnapshot {
    native_locale_snapshot(
        std::env::var("LANGUAGE").ok().as_deref(),
        std::env::var("LC_ALL").ok().as_deref(),
        std::env::var("LC_MESSAGES").ok().as_deref(),
        std::env::var("LANG").ok().as_deref(),
    )
}

/// Reads a preferred language by zero-based index, without requiring a window.
pub fn get_winit_preferred_locale(index: u32) -> Option<String> {
    process_locale_snapshot()
        .preferred
        .into_iter()
        .nth(index as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_posix_locale_names_as_bcp_47() {
        assert_eq!(
            normalize_environment_locale("en_US.UTF-8"),
            Some("en-US".to_string())
        );
        assert_eq!(
            normalize_environment_locale("sr_RS@latin"),
            Some("sr-RS".to_string())
        );
        assert_eq!(normalize_environment_locale("C.UTF-8"), None);
        assert_eq!(normalize_environment_locale("bad locale"), None);
    }

    #[test]
    fn keeps_language_preference_order_and_a_distinct_system_locale() {
        let snapshot = native_locale_snapshot(
            Some("fr_CA:fr:en_US.UTF-8"),
            None,
            Some("en_US.UTF-8"),
            Some("de_DE.UTF-8"),
        );
        assert_eq!(snapshot.locale, "fr-CA");
        assert_eq!(snapshot.preferred, ["fr-CA", "fr", "en-US"]);
        assert_eq!(snapshot.system_locale, "en-US");
    }

    #[test]
    fn falls_back_through_the_standard_system_locale_variables() {
        let snapshot = native_locale_snapshot(None, Some("C"), None, Some("de_DE.UTF-8"));
        assert_eq!(snapshot.locale, "de-DE");
        assert_eq!(snapshot.preferred, ["de-DE"]);
        assert_eq!(snapshot.system_locale, "de-DE");
    }
}
