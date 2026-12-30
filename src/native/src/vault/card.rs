use super::{history::split, identity::Document, Result, Vault};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use serde::Serialize;
use uuid::Uuid;

#[derive(Serialize)]
pub struct Card {
    path: String,
    node_id: Option<Uuid>,
    title: String,
    excerpt: String,
    frontmatter: String,
}

impl Vault {
    pub fn node_card(&self, session: u32, path: &str, node_id: Option<Uuid>) -> Result<Card> {
        let path = match node_id {
            Some(id) => self.resolve_node(session, id)?,
            None => path.to_owned(),
        };
        let (folders, name) = split(&path)?;
        let (text, node_id) = match self.document(session, &folders, name, node_id)? {
            Document::Tracked { text, node_id } => (text, Some(node_id)),
            Document::Plain(text) => {
                if self
                    .identities(session)?
                    .as_ref()
                    .is_some_and(|m| m.at(&path).is_some() || m.retired(&path))
                {
                    return Err("Unverified node. Check Node ID and rebuild the graph.");
                }
                (text, None)
            }
        };
        let (title, excerpt, frontmatter) = summary(&text);
        let title = if title.is_empty() {
            name[..name.len() - 3].to_owned()
        } else {
            title
        };
        Ok(Card {
            path,
            node_id,
            title,
            excerpt,
            frontmatter,
        })
    }
}

fn bounded(text: &str, limit: usize) -> String {
    let mut chars = text.trim().chars();
    let mut result: String = chars.by_ref().take(limit).collect();
    if chars.next().is_some() {
        result.push('…');
    }
    result
}

// Extract visible text only. No link traversal, HTML rendering or YAML interpretation.
fn summary(text: &str) -> (String, String, String) {
    let options = Options::ENABLE_WIKILINKS
        | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS
        | Options::ENABLE_PLUSES_DELIMITED_METADATA_BLOCKS;
    let mut title = String::new();
    let mut excerpt = String::new();
    let mut metadata = String::new();
    let mut block = String::new();
    let mut capture = false;
    for event in Parser::new_ext(text.trim_start_matches('\u{feff}'), options) {
        match event {
            Event::Start(Tag::Heading { .. } | Tag::Paragraph | Tag::MetadataBlock(_)) => {
                capture = true;
                block.clear();
            }
            Event::Text(part) | Event::Code(part) if capture && block.len() < 4096 => {
                block.extend(part.chars().take(4096));
            }
            Event::SoftBreak | Event::HardBreak if capture && block.len() < 4096 => block.push(' '),
            Event::End(
                end @ (TagEnd::Heading(_) | TagEnd::Paragraph | TagEnd::MetadataBlock(_)),
            ) => {
                match end {
                    TagEnd::Heading(_) if title.is_empty() => title = bounded(&block, 100),
                    TagEnd::Paragraph if excerpt.is_empty() => excerpt = bounded(&block, 320),
                    TagEnd::MetadataBlock(_) => metadata = bounded(&block, 512),
                    _ => {}
                }
                capture = false;
                if !title.is_empty() && !excerpt.is_empty() {
                    break;
                }
            }
            _ => {}
        }
    }
    (title, excerpt, metadata)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn separates_metadata_from_visible_markdown() {
        let (title, body, meta) =
            summary("---\nstatus: rough cut\n---\n# Scene\n\nOpening line.\n\nLater paragraph.");
        assert_eq!(title, "Scene");
        assert!(body.starts_with("Opening line"));
        assert!(!body.contains("Later paragraph"));
        assert!(meta.contains("status: rough cut"));
        let (title,body,_)=summary("\u{feff}# **Title**\n\n~~~\nsecret\n~~~\n\n[Go](https://example.com) to [[Place|town]]\nwith \x60code\x60.");
        assert_eq!(title, "Title");
        assert_eq!(body, "Go to town with code.");
        let (_, body, _) = summary(&"界".repeat(350));
        assert_eq!(body, format!("{}…", "界".repeat(320)));
    }

    #[test]
    fn plain_cards_are_read_only_scoped_and_refreshable() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("Empty.MD");
        fs::write(&path, "").unwrap();
        let mut v = Vault::default();
        let s = v.open(root.path()).unwrap().session;
        let card = v.node_card(s, "Empty.MD", None).unwrap();
        assert_eq!(card.title, "Empty");
        assert!(card.node_id.is_none() && card.excerpt.is_empty());
        fs::write(&path, "New text").unwrap();
        assert_eq!(
            v.node_card(s, "Empty.MD", None).unwrap().excerpt,
            "New text"
        );
        assert!(v.node_card(s, "../Empty.MD", None).is_err());
        assert!(v.node_card(s, ".kaleidos/Empty.MD", None).is_err());
        assert!(v.node_card(s, "Empty.MD", Some(Uuid::new_v4())).is_err());
        assert!(v.node_card(s + 1, "Empty.MD", None).is_err());
        assert!(!root.path().join(".kaleidos").exists());
    }
}
