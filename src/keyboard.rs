/// Browser-level shortcuts. Key values are Windows virtual-key codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutKey {
    Address,
    NewTab,
    CloseTab,
    ReopenTab,
    NextTab,
    PreviousTab,
    Reload,
    Find,
    Bookmark,
    History,
    Downloads,
    Back,
    Forward,
}

pub fn shortcut_key(
    key: u32,
    ctrl: bool,
    shift: bool,
    alt: bool,
    win: bool,
) -> Option<ShortcutKey> {
    use ShortcutKey::*;
    if win {
        return None;
    }
    match (key, ctrl, shift, alt) {
        (0x4c, true, false, false) => Some(Address),
        (0x54, true, false, false) => Some(NewTab),
        (0x57, true, false, false) => Some(CloseTab),
        (0x54, true, true, false) => Some(ReopenTab),
        (0x09, true, false, false) => Some(NextTab),
        (0x09, true, true, false) => Some(PreviousTab),
        (0x52, true, false, false) | (0x74, false, false, false) => Some(Reload),
        (0x46, true, false, false) => Some(Find),
        (0x44, true, false, false) => Some(Bookmark),
        (0x48, true, false, false) => Some(History),
        (0x4a, true, false, false) => Some(Downloads),
        (0x25, false, false, true) => Some(Back),
        (0x27, false, false, true) => Some(Forward),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps_supported_bindings_and_keeps_other_keys_available() {
        use ShortcutKey::*;
        for (key, shift, expected) in [
            (0x4c, false, Address),
            (0x54, false, NewTab),
            (0x57, false, CloseTab),
            (0x54, true, ReopenTab),
            (0x09, false, NextTab),
            (0x09, true, PreviousTab),
            (0x52, false, Reload),
            (0x46, false, Find),
            (0x44, false, Bookmark),
            (0x48, false, History),
            (0x4a, false, Downloads),
        ] {
            assert_eq!(shortcut_key(key, true, shift, false, false), Some(expected));
        }
        assert_eq!(shortcut_key(0x74, false, false, false, false), Some(Reload));
        assert_eq!(shortcut_key(0x25, false, false, true, false), Some(Back));
        assert_eq!(shortcut_key(0x27, false, false, true, false), Some(Forward));
        for (key, ctrl, shift, alt, win) in [
            (0x43, true, false, false, false),
            (0x54, true, false, true, false),
            (0x54, true, false, false, true),
            (0x52, true, true, false, false),
            (0x09, false, false, false, false),
            (0x46, false, false, false, false),
        ] {
            assert_eq!(shortcut_key(key, ctrl, shift, alt, win), None);
        }
    }
}
