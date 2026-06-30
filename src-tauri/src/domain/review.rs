pub const ENTER_KEYS: &[u32] = &[16_777_220, 16_777_221];

#[must_use]
pub const fn should_mark_reviewed_on_next(
    auto_review_enabled: bool,
    current_row: isize,
    total_rows: usize,
) -> bool {
    if !auto_review_enabled || current_row < 0 {
        return false;
    }

    #[allow(clippy::cast_sign_loss)]
    let current_row = current_row as usize;
    current_row + 1 < total_rows
}

#[must_use]
pub fn should_enter_go_next(key: u32) -> bool {
    ENTER_KEYS.contains(&key)
}

#[must_use]
pub fn next_index(current: usize, total: usize) -> Option<usize> {
    let next = current.checked_add(1)?;
    (next < total).then_some(next)
}

#[must_use]
pub const fn previous_index(current: usize) -> Option<usize> {
    current.checked_sub(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_review_marks_when_enabled_and_next_exists() {
        assert!(should_mark_reviewed_on_next(true, 0, 3));
    }

    #[test]
    fn auto_review_does_not_mark_on_last_row() {
        assert!(!should_mark_reviewed_on_next(true, 2, 3));
    }
}
