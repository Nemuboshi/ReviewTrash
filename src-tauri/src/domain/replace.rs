use crate::contracts::ReplaceResponse;
use crate::domain::subtitle::AssDocument;

pub fn replace_current(
    document: &mut AssDocument,
    index: usize,
    find_text: &str,
    replace_text: &str,
) -> ReplaceResponse {
    let Some(entry) = document.dialogue_entries.get(index) else {
        return ReplaceResponse {
            changed_rows: 0,
            replace_hits: 0,
        };
    };

    let replace_hits = entry.text_current.matches(find_text).count();
    if replace_hits == 0 {
        return ReplaceResponse {
            changed_rows: 0,
            replace_hits: 0,
        };
    }

    let new_text = entry.text_current.replace(find_text, replace_text);
    let _ = document.update_entry(index, new_text);
    ReplaceResponse {
        changed_rows: 1,
        replace_hits,
    }
}

pub fn replace_all(
    document: &mut AssDocument,
    find_text: &str,
    replace_text: &str,
) -> ReplaceResponse {
    let mut changed_rows = 0;
    let mut replace_hits = 0;

    for index in 0..document.dialogue_entries.len() {
        let entry_hits = document.dialogue_entries[index]
            .text_current
            .matches(find_text)
            .count();
        if entry_hits == 0 {
            continue;
        }

        replace_hits += entry_hits;
        changed_rows += 1;
        let new_text = document.dialogue_entries[index]
            .text_current
            .replace(find_text, replace_text);
        let _ = document.update_entry(index, new_text);
    }

    ReplaceResponse {
        changed_rows,
        replace_hits,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replace_all_counts_rows_and_hits() {
        let mut document = AssDocument::new(
            "demo.ass",
            "utf-8",
            "Dialogue: 0,0:00:01.00,0:00:03.00,Default,,0,0,0,,aa\nDialogue: 0,0:00:04.00,0:00:05.00,Default,,0,0,0,,a\n",
        );

        let response = replace_all(&mut document, "a", "b");

        assert_eq!(2, response.changed_rows);
        assert_eq!(3, response.replace_hits);
    }
}
