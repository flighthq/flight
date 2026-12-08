//! flight-compiler: rust-only

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use url::{Host, Url};

use crate::cookie_header::{CookiePair, format_cookie_header, parse_set_cookie_header};

#[derive(Clone)]
pub struct CookieJar {
    rules: Arc<PublicSuffixRules>,
    entries: Arc<Mutex<Vec<StoredCookie>>>,
}

#[derive(Default)]
struct PublicSuffixRules {
    exact: HashSet<String>,
    exceptions: HashSet<String>,
    wildcards: HashSet<String>,
}

struct StoredCookie {
    domain: String,
    expires: Option<i64>,
    host_only: bool,
    pair: CookiePair,
    path: String,
    secure: bool,
}

/// Takes caller-supplied Public Suffix List text, including private rules if present.
/// Clones share the same store. Each call to this constructor starts an independent store.
pub fn create_cookie_jar(public_suffix_list: &str) -> CookieJar {
    let mut rules = PublicSuffixRules::default();
    for line in public_suffix_list.lines() {
        let Some(rule) = line
            .trim_start_matches('\u{feff}')
            .split_whitespace()
            .next()
        else {
            continue;
        };
        if rule.starts_with("//") {
            continue;
        }
        let (target, domain) = if let Some(domain) = rule.strip_prefix("*.") {
            (&mut rules.wildcards, domain)
        } else if let Some(domain) = rule.strip_prefix('!') {
            (&mut rules.exceptions, domain)
        } else {
            (&mut rules.exact, rule)
        };
        if let Some(domain) = canonical_cookie_domain(domain) {
            target.insert(domain);
        }
    }
    return CookieJar {
        rules: Arc::new(rules),
        entries: Arc::new(Mutex::new(Vec::new())),
    };
}

/// Selects cookies for an absolute HTTP or HTTPS URL at the supplied Unix second. An empty
/// string means the request has no Cookie field to send.
pub fn format_cookie_jar_header(jar: &CookieJar, url: &str, now_seconds: i64) -> String {
    let Some((url, host, ip)) = parse_cookie_url(url) else {
        return String::new();
    };
    let entries = jar.entries.lock().unwrap();
    let mut cookies: Vec<_> = entries
        .iter()
        .filter(|cookie| {
            cookie.expires.is_none_or(|expires| expires > now_seconds)
                && (!cookie.secure || url.scheme() == "https")
                && matches_cookie_domain(&host, &cookie.domain, cookie.host_only || ip)
                && matches_cookie_path(url.path(), &cookie.path)
        })
        .collect();
    // Stable sorting preserves creation order for equal-length paths.
    cookies.sort_by_key(|cookie| std::cmp::Reverse(cookie.path.len()));
    let pairs: Vec<_> = cookies
        .into_iter()
        .map(|cookie| cookie.pair.clone())
        .collect();
    return format_cookie_header(&pairs).unwrap();
}

/// Applies one Set-Cookie field to the absolute response URL at the supplied Unix second.
pub fn store_cookie_jar_set_cookie(
    jar: &CookieJar,
    url: &str,
    set_cookie: &str,
    now_seconds: i64,
) -> bool {
    let Some((url, host, ip)) = parse_cookie_url(url) else {
        return false;
    };
    let Some(cookie) = parse_set_cookie_header(set_cookie) else {
        return false;
    };
    let has_domain = cookie.domain.is_some();
    let mut host_only = !has_domain;
    let domain = match cookie.domain {
        Some(domain) => {
            let domain = domain.strip_prefix('.').unwrap_or(&domain);
            let Some(domain) = canonical_cookie_domain(domain) else {
                return false;
            };
            if !matches_cookie_domain(&host, &domain, ip) {
                return false;
            }
            if !ip && cookie_label_count(&domain) <= public_suffix_label_count(&jar.rules, &host) {
                if domain != host {
                    return false;
                }
                host_only = true;
            }
            domain
        }
        None => host,
    };
    let https = url.scheme() == "https";
    let prefix_name = cookie.name.to_ascii_lowercase();
    if (cookie.secure && !https)
        || (prefix_name.starts_with("__secure-") && !cookie.secure)
        || (prefix_name.starts_with("__host-")
            && (!cookie.secure || has_domain || cookie.path.as_deref() != Some("/")))
    {
        return false;
    }
    let path = cookie
        .path
        .filter(|path| path.starts_with('/'))
        .unwrap_or_else(|| default_cookie_path(url.path()).to_string());
    let expires = match cookie.max_age {
        Some(age) => Some(
            now_seconds
                .saturating_add(age.max(0))
                .min(9_007_199_254_740_991),
        ),
        None => cookie.expires,
    };
    let mut entries = jar.entries.lock().unwrap();
    entries.retain(|entry| entry.expires.is_none_or(|expires| expires > now_seconds));
    if !https
        && entries.iter().any(|entry| {
            entry.secure
                && entry.pair.name == cookie.name
                && (matches_cookie_domain(&domain, &entry.domain, ip)
                    || matches_cookie_domain(&entry.domain, &domain, ip))
                && matches_cookie_path(&path, &entry.path)
        })
    {
        return false;
    }
    let index = entries.iter().position(|entry| {
        entry.pair.name == cookie.name && entry.domain == domain && entry.path == path
    });
    if expires.is_some_and(|expires| expires <= now_seconds) {
        if let Some(index) = index {
            entries.remove(index);
        }
        return true;
    }
    let entry = StoredCookie {
        domain,
        expires,
        host_only,
        pair: CookiePair {
            name: cookie.name,
            value: cookie.value,
        },
        path,
        secure: cookie.secure,
    };
    if let Some(index) = index {
        entries[index] = entry;
    } else {
        entries.push(entry);
    }
    return true;
}

fn canonical_cookie_domain(domain: &str) -> Option<String> {
    if domain.ends_with('.') || domain.contains(['*', '/', '@', '?', '#', '\\', '%']) {
        return None;
    }
    let host = Host::parse(domain).ok()?;
    if let Host::Domain(domain) = &host {
        if domain.split('.').any(|label| {
            label.is_empty()
                || label.len() > 63
                || !label
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        }) {
            return None;
        }
    }
    return Some(host.to_string());
}

fn default_cookie_path(path: &str) -> &str {
    return match path.rfind('/') {
        Some(index) if index > 0 => &path[..index],
        _ => "/",
    };
}

fn cookie_label_count(domain: &str) -> usize {
    return domain.split('.').count();
}

fn public_suffix_label_count(rules: &PublicSuffixRules, host: &str) -> usize {
    let host_labels = cookie_label_count(host);
    if rules.exact.is_empty() && rules.wildcards.is_empty() && rules.exceptions.is_empty() {
        return host_labels;
    }
    let mut matched = 1;
    let mut tail = host;
    for labels in (1..=host_labels).rev() {
        if rules.exceptions.contains(tail) && labels > 1 {
            return labels - 1;
        }
        if rules.exact.contains(tail) {
            matched = matched.max(labels);
        }
        if labels < host_labels && rules.wildcards.contains(tail) {
            matched = matched.max(labels + 1);
        }
        tail = tail.split_once('.').map_or("", |(_, tail)| tail);
    }
    return matched;
}

fn matches_cookie_domain(host: &str, domain: &str, exact: bool) -> bool {
    return host == domain
        || (!exact
            && host
                .strip_suffix(domain)
                .is_some_and(|host| host.ends_with('.')));
}

fn matches_cookie_path(request_path: &str, cookie_path: &str) -> bool {
    return request_path == cookie_path
        || request_path
            .strip_prefix(cookie_path)
            .is_some_and(|rest| cookie_path.ends_with('/') || rest.starts_with('/'));
}

fn parse_cookie_url(url: &str) -> Option<(Url, String, bool)> {
    let url = Url::parse(url).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    let ip = !matches!(url.host()?, Host::Domain(_));
    let host = url.host_str()?.to_string();
    return Some((url, host, ip));
}
