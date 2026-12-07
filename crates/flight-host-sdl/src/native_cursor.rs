use sdl3::mouse::SystemCursor;

pub(crate) fn translate_sdl_cursor(cursor: Option<&str>) -> Option<SystemCursor> {
    return match cursor.unwrap_or("default") {
        "crosshair" | "cell" => Some(SystemCursor::Crosshair),
        "move" | "all-scroll" | "grab" | "grabbing" => Some(SystemCursor::SizeAll),
        "n-resize" | "s-resize" | "ns-resize" | "row-resize" => {
            Some(SystemCursor::SizeNS)
        }
        "ne-resize" | "sw-resize" | "nesw-resize" => Some(SystemCursor::SizeNESW),
        "no-drop" | "not-allowed" => Some(SystemCursor::No),
        "none" => None,
        "nw-resize" | "se-resize" | "nwse-resize" => Some(SystemCursor::SizeNWSE),
        "pointer" => Some(SystemCursor::Hand),
        "progress" => Some(SystemCursor::WaitArrow),
        "text" | "vertical-text" => Some(SystemCursor::IBeam),
        "e-resize" | "w-resize" | "ew-resize" | "col-resize" => Some(SystemCursor::SizeWE),
        "wait" => Some(SystemCursor::Wait),
        _ => Some(SystemCursor::Arrow),
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_every_standard_cursor_to_the_nearest_sdl_shape() {
        let expected = [
            ("alias", Some(SystemCursor::Arrow)),
            ("all-scroll", Some(SystemCursor::SizeAll)),
            ("auto", Some(SystemCursor::Arrow)),
            ("cell", Some(SystemCursor::Crosshair)),
            ("col-resize", Some(SystemCursor::SizeWE)),
            ("context-menu", Some(SystemCursor::Arrow)),
            ("copy", Some(SystemCursor::Arrow)),
            ("crosshair", Some(SystemCursor::Crosshair)),
            ("default", Some(SystemCursor::Arrow)),
            ("e-resize", Some(SystemCursor::SizeWE)),
            ("ew-resize", Some(SystemCursor::SizeWE)),
            ("grab", Some(SystemCursor::SizeAll)),
            ("grabbing", Some(SystemCursor::SizeAll)),
            ("help", Some(SystemCursor::Arrow)),
            ("move", Some(SystemCursor::SizeAll)),
            ("n-resize", Some(SystemCursor::SizeNS)),
            ("ne-resize", Some(SystemCursor::SizeNESW)),
            ("nesw-resize", Some(SystemCursor::SizeNESW)),
            ("no-drop", Some(SystemCursor::No)),
            ("none", None),
            ("not-allowed", Some(SystemCursor::No)),
            ("ns-resize", Some(SystemCursor::SizeNS)),
            ("nw-resize", Some(SystemCursor::SizeNWSE)),
            ("nwse-resize", Some(SystemCursor::SizeNWSE)),
            ("pointer", Some(SystemCursor::Hand)),
            ("progress", Some(SystemCursor::WaitArrow)),
            ("row-resize", Some(SystemCursor::SizeNS)),
            ("s-resize", Some(SystemCursor::SizeNS)),
            ("se-resize", Some(SystemCursor::SizeNWSE)),
            ("sw-resize", Some(SystemCursor::SizeNESW)),
            ("text", Some(SystemCursor::IBeam)),
            ("vertical-text", Some(SystemCursor::IBeam)),
            ("w-resize", Some(SystemCursor::SizeWE)),
            ("wait", Some(SystemCursor::Wait)),
            ("zoom-in", Some(SystemCursor::Arrow)),
            ("zoom-out", Some(SystemCursor::Arrow)),
        ];
        for (cursor, icon) in expected {
            assert_eq!(translate_sdl_cursor(Some(cursor)), icon, "{cursor}");
        }
        assert_eq!(translate_sdl_cursor(None), Some(SystemCursor::Arrow));
        assert_eq!(
            translate_sdl_cursor(Some("custom-cursor")),
            Some(SystemCursor::Arrow)
        );
    }
}
