use winit::window::CursorIcon;

pub(crate) fn translate_winit_cursor(cursor: Option<&str>) -> Option<CursorIcon> {
    return match cursor.unwrap_or("default") {
        "alias" => Some(CursorIcon::Alias),
        "all-scroll" => Some(CursorIcon::AllScroll),
        "cell" => Some(CursorIcon::Cell),
        "col-resize" => Some(CursorIcon::ColResize),
        "context-menu" => Some(CursorIcon::ContextMenu),
        "copy" => Some(CursorIcon::Copy),
        "crosshair" => Some(CursorIcon::Crosshair),
        "e-resize" => Some(CursorIcon::EResize),
        "ew-resize" => Some(CursorIcon::EwResize),
        "grab" => Some(CursorIcon::Grab),
        "grabbing" => Some(CursorIcon::Grabbing),
        "help" => Some(CursorIcon::Help),
        "move" => Some(CursorIcon::Move),
        "n-resize" => Some(CursorIcon::NResize),
        "ne-resize" => Some(CursorIcon::NeResize),
        "nesw-resize" => Some(CursorIcon::NeswResize),
        "no-drop" => Some(CursorIcon::NoDrop),
        "none" => None,
        "not-allowed" => Some(CursorIcon::NotAllowed),
        "ns-resize" => Some(CursorIcon::NsResize),
        "nw-resize" => Some(CursorIcon::NwResize),
        "nwse-resize" => Some(CursorIcon::NwseResize),
        "pointer" => Some(CursorIcon::Pointer),
        "progress" => Some(CursorIcon::Progress),
        "row-resize" => Some(CursorIcon::RowResize),
        "s-resize" => Some(CursorIcon::SResize),
        "se-resize" => Some(CursorIcon::SeResize),
        "sw-resize" => Some(CursorIcon::SwResize),
        "text" => Some(CursorIcon::Text),
        "vertical-text" => Some(CursorIcon::VerticalText),
        "w-resize" => Some(CursorIcon::WResize),
        "wait" => Some(CursorIcon::Wait),
        "zoom-in" => Some(CursorIcon::ZoomIn),
        "zoom-out" => Some(CursorIcon::ZoomOut),
        "auto" | "default" => Some(CursorIcon::Default),
        _ => Some(CursorIcon::Default),
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_every_standard_cursor_and_falls_back_to_default() {
        let expected = [
            ("alias", Some(CursorIcon::Alias)),
            ("all-scroll", Some(CursorIcon::AllScroll)),
            ("auto", Some(CursorIcon::Default)),
            ("cell", Some(CursorIcon::Cell)),
            ("col-resize", Some(CursorIcon::ColResize)),
            ("context-menu", Some(CursorIcon::ContextMenu)),
            ("copy", Some(CursorIcon::Copy)),
            ("crosshair", Some(CursorIcon::Crosshair)),
            ("default", Some(CursorIcon::Default)),
            ("e-resize", Some(CursorIcon::EResize)),
            ("ew-resize", Some(CursorIcon::EwResize)),
            ("grab", Some(CursorIcon::Grab)),
            ("grabbing", Some(CursorIcon::Grabbing)),
            ("help", Some(CursorIcon::Help)),
            ("move", Some(CursorIcon::Move)),
            ("n-resize", Some(CursorIcon::NResize)),
            ("ne-resize", Some(CursorIcon::NeResize)),
            ("nesw-resize", Some(CursorIcon::NeswResize)),
            ("no-drop", Some(CursorIcon::NoDrop)),
            ("none", None),
            ("not-allowed", Some(CursorIcon::NotAllowed)),
            ("ns-resize", Some(CursorIcon::NsResize)),
            ("nw-resize", Some(CursorIcon::NwResize)),
            ("nwse-resize", Some(CursorIcon::NwseResize)),
            ("pointer", Some(CursorIcon::Pointer)),
            ("progress", Some(CursorIcon::Progress)),
            ("row-resize", Some(CursorIcon::RowResize)),
            ("s-resize", Some(CursorIcon::SResize)),
            ("se-resize", Some(CursorIcon::SeResize)),
            ("sw-resize", Some(CursorIcon::SwResize)),
            ("text", Some(CursorIcon::Text)),
            ("vertical-text", Some(CursorIcon::VerticalText)),
            ("w-resize", Some(CursorIcon::WResize)),
            ("wait", Some(CursorIcon::Wait)),
            ("zoom-in", Some(CursorIcon::ZoomIn)),
            ("zoom-out", Some(CursorIcon::ZoomOut)),
        ];
        for (cursor, icon) in expected {
            assert_eq!(translate_winit_cursor(Some(cursor)), icon, "{cursor}");
        }
        assert_eq!(translate_winit_cursor(None), Some(CursorIcon::Default));
        assert_eq!(
            translate_winit_cursor(Some("custom-cursor")),
            Some(CursorIcon::Default)
        );
    }
}
