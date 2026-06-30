use serde::{Deserialize, Serialize};

use crate::domain::DomainError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssEntry {
    pub index: usize,
    pub line_index: usize,
    pub start: String,
    pub end: String,
    pub text_original: String,
    pub text_current: String,
    pub prefix: String,
    pub newline: String,
    pub dirty: bool,
    pub reviewed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssIssue {
    pub line_index: usize,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssDocument {
    pub path: String,
    pub encoding: String,
    pub lines: Vec<String>,
    pub dialogue_entries: Vec<AssEntry>,
    pub issues: Vec<AssIssue>,
}

impl AssDocument {
    pub fn new(path: impl Into<String>, encoding: impl Into<String>, content: &str) -> Self {
        let lines = split_keepends(content);
        let (dialogue_entries, issues) = parse_dialogue_entries(&lines);

        Self {
            path: path.into(),
            encoding: encoding.into(),
            lines,
            dialogue_entries,
            issues,
        }
    }

    /// Updates the editable text for a dialogue entry.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::SubtitleIndexOutOfBounds`] when `entry_index` does
    /// not point to an existing dialogue entry.
    pub fn update_entry(
        &mut self,
        entry_index: usize,
        new_text: impl Into<String>,
    ) -> Result<(), DomainError> {
        let entry = self
            .dialogue_entries
            .get_mut(entry_index)
            .ok_or(DomainError::SubtitleIndexOutOfBounds { index: entry_index })?;
        entry.text_current = new_text.into();
        entry.dirty = entry.text_current != entry.text_original;
        Ok(())
    }

    #[must_use]
    pub fn dirty_count(&self) -> usize {
        self.dialogue_entries
            .iter()
            .filter(|entry| entry.dirty)
            .count()
    }

    #[must_use]
    pub fn rendered_lines(&self) -> Vec<String> {
        let mut output_lines = self.lines.clone();
        for entry in &self.dialogue_entries {
            output_lines[entry.line_index] =
                format!("{}{}{}", entry.prefix, entry.text_current, entry.newline);
        }
        output_lines
    }

    pub fn mark_clean(&mut self) {
        self.lines = self.rendered_lines();
        for entry in &mut self.dialogue_entries {
            entry.text_original = entry.text_current.clone();
            entry.dirty = false;
        }
    }
}

fn split_keepends(content: &str) -> Vec<String> {
    if content.is_empty() {
        return Vec::new();
    }

    let mut lines = Vec::new();
    let mut start = 0;
    let bytes = content.as_bytes();
    let mut index = 0;

    while index < bytes.len() {
        if bytes[index] == b'\n' {
            lines.push(content[start..=index].to_string());
            start = index + 1;
        }
        index += 1;
    }

    if start < content.len() {
        lines.push(content[start..].to_string());
    }

    lines
}

fn parse_dialogue_entries(lines: &[String]) -> (Vec<AssEntry>, Vec<AssIssue>) {
    let mut entries = Vec::new();
    let mut issues = Vec::new();

    for (line_index, raw_line) in lines.iter().enumerate() {
        let (line_text, newline) = split_newline(raw_line);
        let trimmed_start = line_text.trim_start();
        let Some(colon_index_in_trimmed) = trimmed_start.find(':') else {
            continue;
        };

        if !trimmed_start[..colon_index_in_trimmed].eq_ignore_ascii_case("Dialogue") {
            continue;
        }

        let leading_len = line_text.len() - trimmed_start.len();
        let colon_index = leading_len + colon_index_in_trimmed;
        let body_start = colon_index + 1;
        let prefix_head = &line_text[..body_start];
        let body = line_text[body_start..].trim_start();
        let prefix_spacing =
            &line_text[body_start..body_start + (line_text[body_start..].len() - body.len())];

        let parts: Vec<&str> = body.splitn(10, ',').collect();
        if parts.len() < 10 {
            issues.push(AssIssue {
                line_index,
                message: format!(
                    "Malformed Dialogue line at line {}: missing fields.",
                    line_index + 1
                ),
            });
            continue;
        }

        let prefix = format!("{}{}{},", prefix_head, prefix_spacing, parts[..9].join(","));
        entries.push(AssEntry {
            index: entries.len() + 1,
            line_index,
            start: parts[1].trim().to_string(),
            end: parts[2].trim().to_string(),
            text_original: parts[9].to_string(),
            text_current: parts[9].to_string(),
            prefix,
            newline,
            dirty: false,
            reviewed: false,
        });
    }

    (entries, issues)
}

fn split_newline(raw_line: &str) -> (&str, String) {
    if let Some(line) = raw_line.strip_suffix("\r\n") {
        return (line, "\r\n".to_string());
    }
    if let Some(line) = raw_line.strip_suffix('\n') {
        return (line, "\n".to_string());
    }
    (raw_line, String::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_dialogue_is_recorded_and_parse_continues() {
        let content = "[Events]\nDialogue: 0,0:00:01.00,0:00:03.00,Default,,0,0,0,,OK\nDialogue: 0,0:00:04.00\nDialogue: 0,0:00:05.00,0:00:06.00,Default,,0,0,0,,Still OK\n";
        let document = AssDocument::new("bad.ass", "utf-8", content);

        assert_eq!(2, document.dialogue_entries.len());
        assert_eq!(1, document.issues.len());
        assert!(document.issues[0]
            .message
            .contains("Malformed Dialogue line"));
    }

    #[test]
    fn update_entry_sets_dirty_state() {
        let content = "Dialogue: 0,0:00:01.00,0:00:03.00,Default,,0,0,0,,Hello\n";
        let mut document = AssDocument::new("demo.ass", "utf-8", content);

        document.update_entry(0, "Hello Updated").unwrap();

        assert_eq!(1, document.dirty_count());
        assert!(document.rendered_lines().join("").contains("Hello Updated"));
    }
}
