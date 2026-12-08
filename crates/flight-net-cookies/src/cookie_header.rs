//! flight-compiler: rust-only

use crate::http_date::{format_http_date, parse_http_date};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CookiePair {
    pub name: String,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetCookie {
    pub name: String,
    pub value: String,
    pub domain: Option<String>,
    /// Expiry as Unix seconds.
    pub expires: Option<i64>,
    pub http_only: bool,
    pub max_age: Option<i64>,
    pub path: Option<String>,
    pub same_site: Option<String>,
    pub secure: bool,
}

pub fn create_cookie_pair(name: &str, value: &str) -> Option<CookiePair> {
    let pair = CookiePair {
        name: name.to_string(),
        value: value.to_string(),
    };
    return is_cookie_pair(&pair).then_some(pair);
}

pub fn format_cookie_header(pairs: &[CookiePair]) -> Option<String> {
    if !pairs.iter().all(is_cookie_pair) {
        return None;
    }
    return Some(
        pairs
            .iter()
            .map(format_cookie_pair)
            .collect::<Vec<_>>()
            .join("; "),
    );
}

pub fn format_set_cookie_header(cookie: &SetCookie) -> Option<String> {
    let mut header = format_cookie_pair(&create_cookie_pair(&cookie.name, &cookie.value)?);
    if let Some(domain) = &cookie.domain {
        append_attribute(&mut header, "Domain", domain)?;
    }
    if let Some(expires) = cookie.expires {
        append_attribute(&mut header, "Expires", &format_http_date(expires)?)?;
    }
    if cookie.http_only {
        header.push_str("; HttpOnly");
    }
    if let Some(max_age) = cookie.max_age {
        if !(-9_007_199_254_740_991..=9_007_199_254_740_991).contains(&max_age) {
            return None;
        }
        append_attribute(&mut header, "Max-Age", &max_age.to_string())?;
    }
    if let Some(path) = &cookie.path {
        append_attribute(&mut header, "Path", path)?;
    }
    if let Some(same_site) = &cookie.same_site {
        append_attribute(&mut header, "SameSite", same_site)?;
    }
    if cookie.secure {
        header.push_str("; Secure");
    }
    return Some(header);
}

/// Keeps the original order, including duplicate names.
pub fn parse_cookie_header(header: &str) -> Option<Vec<CookiePair>> {
    if header.trim_matches([' ', '\t']).is_empty() {
        return Some(Vec::new());
    }
    return header.split(';').map(parse_cookie_pair).collect();
}

/// Parses one Set-Cookie field. Attributes with unrecognised names or invalid syntax are ignored.
pub fn parse_set_cookie_header(header: &str) -> Option<SetCookie> {
    if !header.split(';').all(is_attribute_value) {
        return None;
    }
    let mut fields = header.split(';');
    let CookiePair { name, value } = parse_cookie_pair(fields.next()?)?;
    let mut cookie = SetCookie {
        name,
        value,
        domain: None,
        expires: None,
        http_only: false,
        max_age: None,
        path: None,
        same_site: None,
        secure: false,
    };
    for field in fields {
        let (name, value) = field.split_once('=').unwrap_or((field, ""));
        let value = value.trim_matches([' ', '\t']);
        if !is_attribute_value(value) {
            continue;
        }
        match name.trim_matches([' ', '\t']).to_ascii_lowercase().as_str() {
            "domain" if !value.is_empty() => cookie.domain = Some(value.to_string()),
            "expires" => cookie.expires = parse_http_date(value).or(cookie.expires),
            "httponly" => cookie.http_only = true,
            "max-age" => cookie.max_age = parse_max_age(value).or(cookie.max_age),
            "path" => cookie.path = Some(value.to_string()),
            "samesite" if !value.is_empty() => cookie.same_site = Some(value.to_string()),
            "secure" => cookie.secure = true,
            _ => {}
        }
    }
    return Some(cookie);
}

fn append_attribute(header: &mut String, name: &str, value: &str) -> Option<()> {
    if !is_attribute_value(value) {
        return None;
    }
    header.push_str("; ");
    header.push_str(name);
    header.push('=');
    header.push_str(value);
    return Some(());
}

fn format_cookie_pair(pair: &CookiePair) -> String {
    return format!("{}={}", pair.name, pair.value);
}

fn is_attribute_value(value: &str) -> bool {
    return value
        .bytes()
        .all(|byte| (byte >= b' ' || byte == b'\t') && byte != b';' && byte != 127);
}

fn is_cookie_pair(pair: &CookiePair) -> bool {
    let name = pair.name.as_bytes();
    if name.is_empty()
        || !name
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^`_|~".contains(byte))
    {
        return false;
    }
    let value = pair
        .value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .unwrap_or(&pair.value);
    return value
        .bytes()
        .all(|byte| matches!(byte, 0x21 | 0x23..=0x2b | 0x2d..=0x3a | 0x3c..=0x5b | 0x5d..=0x7e));
}

fn parse_cookie_pair(field: &str) -> Option<CookiePair> {
    let (name, value) = field.split_once('=')?;
    return create_cookie_pair(
        name.trim_matches([' ', '\t']),
        value.trim_matches([' ', '\t']),
    );
}

fn parse_max_age(value: &str) -> Option<i64> {
    let (negative, digits) = value
        .strip_prefix('-')
        .map_or((false, value), |digits| (true, digits));
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    // Bounds every accepted value to the integer range also representable by TypeScript.
    let age = digits
        .parse::<u64>()
        .unwrap_or(u64::MAX)
        .min(9_007_199_254_740_991) as i64;
    return Some(if negative { -age } else { age });
}
