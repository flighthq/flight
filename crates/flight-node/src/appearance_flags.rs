//! flight-compiler: rust-only

/// Appearance flags use the signed 32-bit representation of the TypeScript bitwise operators.
pub type AppearanceFlags = i32;

/// Named appearance masks. `Any` uses the high bit independently of the field-specific bits.
pub const APPEARANCE_FLAGS: &[(&str, AppearanceFlags)] = &[
    ("None", 0),
    ("Visible", 1 << 0),
    ("Alpha", 1 << 1),
    ("BlendMode", 1 << 2),
    ("Clip", 1 << 3),
    ("Any", i32::MIN),
];

// flight-lint: allow(conform-extra) Rust free function for TypeScript AppearanceFlags.add
pub fn add_appearance_flags(flags: AppearanceFlags, mask: AppearanceFlags) -> AppearanceFlags {
    return flags | mask;
}

// flight-lint: allow(conform-extra) Rust free function for TypeScript AppearanceFlags.any
pub fn any_appearance_flags(flags: AppearanceFlags, mask: AppearanceFlags) -> bool {
    return (flags & mask) != 0;
}

// flight-lint: allow(conform-extra) Rust free function for TypeScript AppearanceFlags.clear
pub fn clear_appearance_flags() -> AppearanceFlags {
    return 0;
}

// flight-lint: allow(conform-extra) Rust free function for TypeScript AppearanceFlags.has
pub fn has_appearance_flags(flags: AppearanceFlags, mask: AppearanceFlags) -> bool {
    return (flags & mask) == mask;
}

// flight-lint: allow(conform-extra) Rust free function for TypeScript AppearanceFlags.remove
pub fn remove_appearance_flags(flags: AppearanceFlags, mask: AppearanceFlags) -> AppearanceFlags {
    return flags & !mask;
}
