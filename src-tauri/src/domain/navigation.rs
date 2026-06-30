use crate::domain::subtitle::AssEntry;

#[must_use]
pub fn next_unreviewed(entries: &[AssEntry], current_index: usize) -> Option<usize> {
    entries
        .iter()
        .enumerate()
        .skip(current_index.saturating_add(1))
        .find_map(|(index, entry)| (!entry.reviewed).then_some(index))
        .or_else(|| {
            entries
                .iter()
                .enumerate()
                .take(current_index)
                .find_map(|(index, entry)| (!entry.reviewed).then_some(index))
        })
}

#[must_use]
pub fn next_modified(entries: &[AssEntry], current_index: usize) -> Option<usize> {
    entries
        .iter()
        .enumerate()
        .skip(current_index.saturating_add(1))
        .find_map(|(index, entry)| entry.dirty.then_some(index))
        .or_else(|| {
            entries
                .iter()
                .enumerate()
                .take(current_index)
                .find_map(|(index, entry)| entry.dirty.then_some(index))
        })
}
