//! Bind byte ranges to the same importer used by the formatted view.
use super::blocks::{Index, Refusal};
use super::{Document, MAX_SOURCE_BYTES, parse_with_lines};
use wordcraft_doc::Block;

pub fn inspect(current: &Document, text: &str, generation: u64) -> Result<Index, Refusal> {
    if text.len() > MAX_SOURCE_BYTES {
        return Err(Refusal::TooLarge);
    }
    let (doc, lines) = parse_with_lines(current, text).map_err(|_| Refusal::FullText)?;
    let rows: Vec<_> = lines
        .into_iter()
        .zip(&doc.body)
        .map(|(line, block)| {
            let plain: Option<&str> = match block.as_ref() {
                Block::Para(p) => Some(&p.text),
                Block::Table(_) => None,
            };
            (line, plain)
        })
        .collect();
    Ok(Index::build(text, generation, &rows))
}

pub fn replace(
    current: &Document,
    text: &str,
    index: &Index,
    generation: u64,
    id: usize,
    original: &str,
    replacement: &str,
) -> Result<String, Refusal> {
    let next = index.candidate(text, generation, id, original, replacement, MAX_SOURCE_BYTES)?;
    let after = inspect(current, &next, generation.checked_add(1).ok_or(Refusal::Stale)?)?;
    if !index.preserves_boundaries(&after, id) {
        return Err(Refusal::FullText);
    }
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::super::blocks::Kind;
    use super::*;

    #[test]
    fn formatted_and_source_agree_on_adjacent_japanese_blocks() {
        let doc = Document::new();
        let text = "# 見出し\r\n本文\n\n本文\r\n";
        let index = inspect(&doc, text, 4).unwrap();
        let spans = index.regions();
        assert_eq!(spans.len(), 3);
        assert_eq!(spans[0].kind, Kind::Heading(1));
        assert_eq!(spans[1].kind, Kind::Paragraph);
        assert_eq!(spans[2].kind, Kind::Paragraph);
        assert_eq!(replace(&doc, text, &index, 4, 1, "本文", "変更済み").unwrap(), "# 見出し\r\n変更済み\n\n本文\r\n");
    }

    #[test]
    fn nested_and_opaque_input_is_read_only_in_block_view() {
        for text in [
            "- outer\n  - inner",
            "> quote",
            "| A | B |\n|---|---|\n| a | b |",
            "```md\n# hidden\n```",
            "[^1]: note",
            "[key]: /url",
            "<div>\n\n# trap\n</div>",
        ] {
            let index = inspect(&Document::new(), text, 0).unwrap();
            assert!(!index.regions().is_empty());
            assert!(index.regions().iter().all(|r| r.kind == Kind::Source), "{text}");
        }
    }
}
