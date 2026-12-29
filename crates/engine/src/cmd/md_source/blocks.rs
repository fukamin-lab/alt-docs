//! Conservative source editing for CommonMark 0.31.2 §§4.2, 4.5 and 4.8.
//! Byte ranges exclude the BOM, separators and the last line ending.
//! The formatted importer supplies an independent line/text check.
use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Heading(u8),
    Paragraph,
    Source,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Region {
    pub bytes: Range<usize>,
    pub line: usize,
    pub kind: Kind,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    Stale,
    FullText,
    TooLarge,
}

#[derive(Debug)]
pub struct Index {
    generation: u64,
    regions: Vec<Region>,
    length: usize,
}

fn classify(s: &str) -> Kind {
    let hashes = s.bytes().take_while(|&b| b == b'#').count();
    if (1..=6).contains(&hashes) && s[hashes..].starts_with([' ', '\t']) {
        return Kind::Heading(hashes as u8);
    }
    if s.starts_with(char::is_whitespace)
        || s.starts_with(['#', '>', '<', '[', '~', '`', '-', '+', '*', '_', '=', ':', '!'])
        || s.contains('|')
        || s.trim_start_matches(|c: char| c.is_ascii_digit()).starts_with(['.', ')'])
    {
        return Kind::Source;
    }
    Kind::Paragraph
}

fn fence(s: &str) -> Option<(char, usize)> {
    let t = s.trim_start_matches(' ');
    let mark = t.chars().next()?;
    let n = t.chars().take_while(|&c| c == mark).count();
    (t.len() + 3 >= s.len() && matches!(mark, '`' | '~') && n >= 3).then_some((mark, n))
}

impl Index {
    pub fn regions(&self) -> &[Region] {
        &self.regions
    }

    /// Each row comes from a top-level formatted block. None denotes a non-paragraph.
    pub fn build(text: &str, generation: u64, rows: &[(usize, Option<&str>)]) -> Self {
        let body = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut start = text.len() - body.len();
        let mut regions: Vec<Region> = Vec::new();
        let mut separated = true;
        let mut open = None;
        let mut opaque_tail = false;
        for (line, raw) in body.split_inclusive('\n').enumerate() {
            let s = raw.strip_suffix("\r\n").or_else(|| raw.strip_suffix('\n')).unwrap_or(raw);
            let end = start + s.len();
            let at = start;
            start += raw.len();
            if let Some((mark, width)) = open {
                if let Some(last) = regions.last_mut() {
                    last.bytes.end = end;
                }
                if fence(s).is_some_and(|(m, n)| m == mark && n >= width) && s.trim_start_matches(' ').trim_start_matches(mark).trim().is_empty() {
                    open = None;
                    separated = true;
                }
                continue;
            }
            if s.trim().is_empty() {
                separated = true;
                continue;
            }
            // HTML can contain blank lines and apparent headings until its terminator.
            opaque_tail |= s.trim_start().starts_with('<');
            open = fence(s);
            let kind = if opaque_tail || open.is_some() { Kind::Source } else { classify(s) };
            if !separated && open.is_none() {
                if let Some(last) = regions.last_mut() {
                    if last.kind == Kind::Source || (!matches!(last.kind, Kind::Heading(_)) && !matches!(kind, Kind::Heading(_))) {
                        last.kind = Kind::Source;
                        last.bytes.end = end;
                        continue;
                    }
                }
            }
            separated = false;
            regions.push(Region { bytes: at..end, line, kind });
        }
        let ordered = rows.windows(2).all(|w| w[0].0 < w[1].0);
        for region in &mut regions {
            let raw = &text[region.bytes.clone()];
            let expected = match region.kind {
                Kind::Heading(n) => raw[n as usize..].trim(),
                Kind::Paragraph => raw.trim_end(),
                Kind::Source => continue,
            };
            let matched =
                ordered && !expected.is_empty() && rows.binary_search_by_key(&region.line, |r| r.0).is_ok_and(|i| rows[i].1 == Some(expected));
            if !matched {
                region.kind = Kind::Source;
            }
        }
        Self { generation, regions, length: text.len() }
    }

    /// Validate the exact source fragment before constructing a candidate. Reparse before publishing.
    pub fn candidate(&self, text: &str, generation: u64, id: usize, original: &str, replacement: &str, limit: usize) -> Result<String, Refusal> {
        let region = self.regions.get(id).ok_or(Refusal::Stale)?;
        if generation != self.generation || self.length != text.len() || text.get(region.bytes.clone()) != Some(original) {
            return Err(Refusal::Stale);
        }
        if region.kind == Kind::Source
            || replacement.contains(['\r', '\n', '\0'])
            || replacement.trim().is_empty()
            || classify(replacement) != region.kind
        {
            return Err(Refusal::FullText);
        }
        if (text.len() - original.len()).saturating_add(replacement.len()) > limit {
            return Err(Refusal::TooLarge);
        }
        let mut next = text.to_owned();
        next.replace_range(region.bytes.clone(), replacement);
        Ok(next)
    }

    pub fn preserves_boundaries(&self, other: &Self, id: usize) -> bool {
        let Some(changed) = self.regions.get(id) else { return false };
        if changed.kind == Kind::Source || self.regions.len() != other.regions.len() {
            return false;
        }
        let shift = other.length as isize - self.length as isize;
        self.regions.iter().zip(&other.regions).enumerate().all(|(i, (a, b))| {
            a.kind == b.kind
                && a.line == b.line
                && a.bytes.start.checked_add_signed(if i > id { shift } else { 0 }) == Some(b.bytes.start)
                && a.bytes.end.checked_add_signed(if i >= id { shift } else { 0 }) == Some(b.bytes.end)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_exact_and_stale() {
        let text = "\u{feff}# 題\r\n\n猫🐾\r\n\r\n猫🐾";
        let rows = [(0, Some("題")), (2, Some("猫🐾")), (4, Some("猫🐾"))];
        let index = Index::build(text, 9, &rows);
        assert_eq!(index.regions()[1].bytes, 11..18);
        for word in ["犬", "長い段落です"] {
            let next = index.candidate(text, 9, 1, "猫🐾", word, 100).unwrap();
            assert_eq!(next, format!("\u{feff}# 題\r\n\n{word}\r\n\r\n猫🐾"));
            let after = Index::build(&next, 10, &[(0, Some("題")), (2, Some(word)), (4, Some("猫🐾"))]);
            assert!(index.preserves_boundaries(&after, 1));
        }
        assert_eq!(index.candidate(text, 10, 1, "猫🐾", "犬", 100), Err(Refusal::Stale));
        assert_eq!(index.candidate(text, 9, 1, "猫", "犬", 100), Err(Refusal::Stale));
        assert_eq!(index.candidate(text, 9, 1, "猫🐾", "犬", 4), Err(Refusal::TooLarge));
        for bad in ["", "# 題", "a\nb", "~~~", "- item"] {
            assert_eq!(index.candidate(text, 9, 1, "猫🐾", bad, 100), Err(Refusal::FullText));
        }
    }

    #[test]
    fn opaque_syntax_cannot_be_edited_even_with_a_matching_line() {
        for text in [
            "- parent\n  - child",
            "> quote",
            "| a |\n|---|",
            "~~~rust\n\n# trap\n~~~",
            "[^1]: note",
            "[id]: /url",
            "<div>\n\n# trap\n</div>",
            "a\nb",
            "a\n---",
            "1. list",
        ] {
            let rows: Vec<_> = text.lines().enumerate().map(|(i, s)| (i, Some(s.trim_start_matches("# ")))).collect();
            let index = Index::build(text, 1, &rows);
            assert!(!index.regions.is_empty());
            assert!(index.regions.iter().all(|r| r.kind == Kind::Source), "{text}");
            for (id, region) in index.regions().iter().enumerate() {
                let fragment = &text[region.bytes.clone()];
                assert_eq!(index.candidate(text, 1, id, fragment, "x", 100), Err(Refusal::FullText));
            }
        }
    }

    #[test]
    fn missing_duplicate_and_reparsed_mismatch() {
        let index = Index::build("one\n\ntwo", 0, &[(0, Some("one")), (2, Some("two"))]);
        for rows in [vec![], vec![(0, Some("one")), (0, Some("two"))], vec![(0, Some("other"))]] {
            let bad = Index::build("one\n\ntwo", 1, &rows);
            assert!(!index.preserves_boundaries(&bad, 0));
            assert!(bad.regions.iter().all(|r| r.kind == Kind::Source));
        }
    }

    #[test]
    fn partition_roundtrip() {
        for text in ["", "\u{feff}", " \t\n", "# 題\n本文\r\n\n  \n末尾", "\n\n~~~\n\n# 見出し\n~~~\n\n続き\n"] {
            let index = Index::build(text, 0, &[]);
            let mut cursor = 0;
            let mut parts = String::new();
            for r in index.regions() {
                parts.push_str(&text[cursor..r.bytes.start]);
                parts.push_str(&text[r.bytes.clone()]);
                cursor = r.bytes.end;
            }
            parts.push_str(&text[cursor..]);
            assert_eq!(parts, text);
        }
    }
}
