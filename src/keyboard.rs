/// Browser-level shortcuts. Key values are Windows virtual-key codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShortcutKey {
    Address,
    NewTab,
    CloseTab,
    ReopenTab,
    NextTab,
    PreviousTab,
    TabNumber(u8),
    Reload,
    Find,
    SearchTabs,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    Bookmark,
    History,
    Downloads,
    Back,
    Forward,
    Home,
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
        (0x09, true, false, false) | (0x22, true, false, false) => Some(NextTab),
        (0x09, true, true, false) | (0x21, true, false, false) => Some(PreviousTab),
        (0x31..=0x39, true, false, false) => Some(TabNumber((key - 0x30) as u8)),
        (0x52, true, false, false) | (0x74, false, false, false) => Some(Reload),
        (0x46, true, false, false) => Some(Find),
        (0x41, true, true, false) => Some(SearchTabs),
        (0xbb | 0x6b, true, _, false) => Some(ZoomIn),
        (0xbd | 0x6d, true, false, false) => Some(ZoomOut),
        (0x30 | 0x60, true, false, false) => Some(ZoomReset),
        (0x44, true, false, false) => Some(Bookmark),
        (0x48, true, false, false) => Some(History),
        (0x4a, true, false, false) => Some(Downloads),
        (0x25, false, false, true) => Some(Back),
        (0x27, false, false, true) => Some(Forward),
        (0x24, false, false, true) => Some(Home),
        _ => None,
    }
}

/// Ctrl+1 through Ctrl+8 select a position; Ctrl+9 selects the last tab.
pub fn numbered_tab_index(number: u8, count: usize) -> Option<usize> {
    match number {
        1..=8 if usize::from(number) <= count => Some(usize::from(number) - 1),
        9 => count.checked_sub(1),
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
            (0x41, true, SearchTabs),
            (0x44, false, Bookmark),
            (0x48, false, History),
            (0x4a, false, Downloads),
        ] {
            assert_eq!(shortcut_key(key, true, shift, false, false), Some(expected));
        }
        assert_eq!(shortcut_key(0x74, false, false, false, false), Some(Reload));
        assert_eq!(shortcut_key(0x25, false, false, true, false), Some(Back));
        assert_eq!(shortcut_key(0x27, false, false, true, false), Some(Forward));
        assert_eq!(shortcut_key(0x24, false, false, true, false), Some(Home));
        assert_eq!(
            shortcut_key(0x21, true, false, false, false),
            Some(PreviousTab)
        );
        assert_eq!(shortcut_key(0x22, true, false, false, false), Some(NextTab));
        for (key, shift, expected) in [
            (0xbb, false, ZoomIn),
            (0xbb, true, ZoomIn),
            (0x6b, false, ZoomIn),
            (0xbd, false, ZoomOut),
            (0x6d, false, ZoomOut),
            (0x30, false, ZoomReset),
            (0x60, false, ZoomReset),
        ] {
            assert_eq!(shortcut_key(key, true, shift, false, false), Some(expected));
        }
        for number in 1..=9 {
            assert_eq!(
                shortcut_key(0x30 + u32::from(number), true, false, false, false),
                Some(TabNumber(number))
            );
        }
        for (key, ctrl, shift, alt, win) in [
            (0x43, true, false, false, false),
            (0x54, true, false, true, false),
            (0x54, true, false, false, true),
            (0x52, true, true, false, false),
            (0x09, false, false, false, false),
            (0x46, false, false, false, false),
            (0x31, true, true, false, false),
            (0x31, true, false, true, false),
            (0x30, true, true, false, false),
            (0x24, false, true, true, false),
            (0x41, true, false, false, false),
            (0xbb, true, false, true, false),
            (0xbd, true, true, false, false),
            (0x60, true, false, false, true),
        ] {
            assert_eq!(shortcut_key(key, ctrl, shift, alt, win), None);
        }
    }

    #[test]
    fn numbered_shortcuts_select_existing_positions_and_last_tab() {
        assert_eq!(numbered_tab_index(1, 3), Some(0));
        assert_eq!(numbered_tab_index(3, 3), Some(2));
        assert_eq!(numbered_tab_index(4, 3), None);
        assert_eq!(numbered_tab_index(8, 12), Some(7));
        assert_eq!(numbered_tab_index(9, 12), Some(11));
        assert_eq!(numbered_tab_index(9, 1), Some(0));
        assert_eq!(numbered_tab_index(9, 0), None);
        assert_eq!(numbered_tab_index(0, 3), None);
        assert_eq!(numbered_tab_index(10, 12), None);
    }
}
