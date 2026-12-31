/// Move an existing tab without replacing it, preserving the active tab.
pub fn move_tab<T>(
    tabs: &mut Vec<T>,
    active: usize,
    from: usize,
    target: usize,
    after: bool,
) -> Option<usize> {
    if active >= tabs.len() || from >= tabs.len() || target >= tabs.len() || from == target {
        return None;
    }
    let mut destination = target + usize::from(after);
    if from < destination {
        destination -= 1;
    }
    if destination == from {
        return None;
    }
    let active = if active == from {
        destination
    } else if from < active && active <= destination {
        active - 1
    } else if destination <= active && active < from {
        active + 1
    } else {
        active
    };
    let tab = tabs.remove(from);
    tabs.insert(destination, tab);
    Some(active)
}

/// Keep pinned and ordinary tabs in separate ordered groups.
pub fn move_within_group<T>(
    tabs: &mut Vec<T>,
    active: usize,
    from: usize,
    target: usize,
    after: bool,
    is_pinned: impl Fn(&T) -> bool,
) -> Option<usize> {
    if from >= tabs.len()
        || target >= tabs.len()
        || is_pinned(&tabs[from]) != is_pinned(&tabs[target])
    {
        return None;
    }
    move_tab(tabs, active, from, target, after)
}

/// Change a tab's pin state and move it to the end of its new group.
pub fn set_pinned<T>(
    tabs: &mut Vec<T>,
    active: usize,
    index: usize,
    pinned: bool,
    is_pinned: impl Fn(&T) -> bool,
    set: impl Fn(&mut T, bool),
) -> Option<usize> {
    if active >= tabs.len() || index >= tabs.len() || is_pinned(&tabs[index]) == pinned {
        return None;
    }
    let count = tabs.iter().filter(|tab| is_pinned(tab)).count();
    let target = if pinned { count } else { count.checked_sub(1)? };
    let active = if target == index {
        active
    } else {
        move_tab(tabs, active, index, target, index < target)?
    };
    set(&mut tabs[target], pinned);
    Some(active)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_move_keeps_the_active_tab_and_requested_order() {
        for from in 0..4 {
            for target in 0..4 {
                for after in [false, true] {
                    for active in 0..4 {
                        let mut tabs = vec![0, 1, 2, 3];
                        let active_id = tabs[active];
                        let result = move_tab(&mut tabs, active, from, target, after);
                        let active = result.unwrap_or(active);
                        assert_eq!(tabs[active], active_id);
                        assert_eq!(tabs.iter().filter(|&&id| id == from).count(), 1);
                        if from != target && result.is_some() {
                            let from_position = tabs.iter().position(|&id| id == from).unwrap();
                            let target_position = tabs.iter().position(|&id| id == target).unwrap();
                            assert_eq!(
                                from_position + usize::from(!after),
                                target_position + usize::from(after)
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn pinning_and_unpinning_preserve_selection_and_group_boundaries() {
        let mut tabs = vec![(1, true), (2, false), (3, false), (4, false)];
        let active = set_pinned(&mut tabs, 2, 3, true, |t| t.1, |t, pinned| t.1 = pinned).unwrap();
        assert_eq!(tabs, [(1, true), (4, true), (2, false), (3, false)]);
        assert_eq!(tabs[active].0, 3);
        assert_eq!(
            move_within_group(&mut tabs, active, 0, 2, true, |t| t.1),
            None
        );
        let active = set_pinned(
            &mut tabs,
            active,
            0,
            false,
            |t| t.1,
            |t, pinned| t.1 = pinned,
        )
        .unwrap();
        assert_eq!(tabs, [(4, true), (1, false), (2, false), (3, false)]);
        assert_eq!(tabs[active].0, 3);
        let active = set_pinned(
            &mut tabs,
            active,
            3,
            true,
            |t| t.1,
            |t, pinned| t.1 = pinned,
        )
        .unwrap();
        assert_eq!(tabs[active], (3, true));
        assert_eq!(
            set_pinned(
                &mut tabs,
                active,
                active,
                true,
                |t| t.1,
                |t, pinned| t.1 = pinned
            ),
            None
        );
    }

    #[test]
    fn invalid_and_no_op_moves_leave_tabs_untouched() {
        let mut tabs = vec![0, 1, 2];
        for (active, from, target, after) in [
            (0, 0, 0, false),
            (0, 0, 1, false),
            (0, 1, 0, true),
            (0, 3, 1, true),
            (4, 0, 1, true),
        ] {
            assert_eq!(move_tab(&mut tabs, active, from, target, after), None);
            assert_eq!(tabs, [0, 1, 2]);
        }
    }
}
