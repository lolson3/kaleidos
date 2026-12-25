use super::{markdown, validate_component, Result, Vault};
use serde::Serialize;
use std::collections::HashSet;
use std::io::ErrorKind;

const MAX_NOTES: usize = 16;
#[cfg(test)]
mod tests;
const MAX_SOURCES: usize = 64;

#[derive(Serialize)]
pub struct Preview {
    sources: Vec<Source>,
    payload: String,
    bytes: usize,
    budget: usize,
}

#[derive(Serialize)]
struct Source {
    path: String,
    reason: &'static str,
    omitted: Option<&'static str>,
    excerpt: Option<Excerpt>,
}

#[derive(Serialize)]
struct Excerpt {
    path: String,
    text: String,
    truncated: bool,
}

fn components(path: &str) -> Result<(Vec<String>, &str)> {
    let mut parts = path.split('/');
    let name = parts.next_back().ok_or("Missing note name.")?;
    if path.len() > 2048 || !markdown(name) {
        return Err("Choose a Markdown note inside this vault.");
    }
    let mut folders = vec![];
    for component in path.split('/') {
        validate_component(component)?;
        if component.starts_with('.') || component.chars().any(char::is_control) {
            return Err("Hidden and metadata paths cannot be used for context.");
        }
    }
    for folder in parts {
        folders.push(folder.to_owned());
    }
    Ok((folders, name))
}

fn encoded<T: Serialize>(value: &T) -> Result<String> {
    serde_json::to_string(value).map_err(|_| "Cannot encode context.")
}

// Bound the actual JSON, including escaping, rather than estimating from character counts.
fn fit(path: &str, text: &str, allowance: usize) -> Result<Option<Excerpt>> {
    let mut excerpt = Excerpt {
        path: path.into(),
        text: String::new(),
        truncated: true,
    };
    let overhead = encoded(&excerpt)?.len();
    if overhead >= allowance {
        return Ok(None);
    }
    let mut remaining = allowance - overhead;
    for ch in text.chars() {
        let cost = match ch {
            '"' | '\\' | '\n' | '\r' | '\t' | '\u{08}' | '\u{0c}' => 2,
            '\0'..='\u{1f}' => 6,
            _ => ch.len_utf8(),
        };
        if cost > remaining {
            break;
        }
        excerpt.text.push(ch);
        remaining -= cost;
    }
    if excerpt.text.len() == text.len() {
        // JSON false takes one byte more than true.
        if remaining == 0 {
            excerpt.text.pop();
        } else {
            excerpt.truncated = false;
        }
    }
    if excerpt.truncated && excerpt.text.is_empty() {
        return Ok(None);
    }
    Ok(Some(excerpt))
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
pub enum Selection {
    Path(String),
    Node { node_id: uuid::Uuid },
}

impl Vault {
    pub fn preview_selection(
        &self,
        session: u32,
        selected: &[Selection],
        excluded: &[String],
        budget: usize,
    ) -> Result<Preview> {
        if selected.len() > MAX_NOTES {
            return Err("Choose up to 16 notes.");
        }
        let paths = selected
            .iter()
            .map(|item| match item {
                Selection::Path(path) => Ok(path.clone()),
                Selection::Node { node_id } => self.resolve_node(session, *node_id),
            })
            .collect::<Result<Vec<_>>>()?;
        let preview = self.preview_context(session, &paths, excluded, budget)?;
        for (item, path) in selected.iter().zip(paths) {
            if let Selection::Node { node_id } = item {
                if self.resolve_node(session, *node_id)? != path {
                    return Err("Node moved. Refresh preview.");
                }
            }
        }
        Ok(preview)
    }

    pub fn preview_context(
        &self,
        session: u32,
        selected: &[String],
        excluded: &[String],
        budget: usize,
    ) -> Result<Preview> {
        self.directory(session, &[])?;
        if !(1024..=65536).contains(&budget)
            || selected.len() > MAX_NOTES
            || excluded.len() > MAX_SOURCES
        {
            return Err("Choose up to 16 notes and a budget between 1 and 64 KiB.");
        }
        let mut candidates = vec![
            ("AGENTS.md".to_owned(), "Vault entry"),
            ("PROJECT.md".to_owned(), "Project brief"),
            ("CONTEXT.md".to_owned(), "Vault context"),
        ];
        let mut seen: HashSet<String> = candidates.iter().map(|(p, _)| p.to_lowercase()).collect();
        for path in selected {
            let (folders, _) = components(path)?;
            let mut prefix = String::new();
            for folder in folders {
                prefix.push_str(&folder);
                prefix.push('/');
                let contract = format!("{prefix}CONTEXT.md");
                if seen.insert(contract.to_lowercase()) {
                    candidates.push((contract, "Folder context"));
                }
                if seen.len() > MAX_SOURCES {
                    return Err("Too many folders. Select fewer notes.");
                }
            }
        }
        for path in selected {
            if seen.insert(path.to_lowercase()) {
                candidates.push((path.clone(), "Selected note"));
            }
        }
        if candidates.len() > MAX_SOURCES {
            return Err("Too many sources. Select fewer notes.");
        }

        let mut sources = Vec::new();
        for (path, reason) in candidates {
            let (folders, name) = components(&path)?;
            // Look for contracts only on the selected branches, never by scanning the vault.
            let dir = self.directory(session, &folders)?;
            let missing =
                matches!(dir.symlink_metadata(name), Err(e) if e.kind() == ErrorKind::NotFound);
            if missing && !selected.contains(&path) {
                continue;
            }
            let omitted = if excluded
                .iter()
                .any(|entry| entry.to_lowercase() == path.to_lowercase())
            {
                Some("Excluded")
            } else if missing {
                Some("File missing")
            } else {
                None
            };
            sources.push(Source {
                path,
                reason,
                omitted,
                excerpt: None,
            });
        }

        let mut left = sources.iter().filter(|s| s.omitted.is_none()).count();
        let mut payload = String::from("[");
        for source in &mut sources {
            if source.omitted.is_some() {
                continue;
            }
            let allowance = (budget - payload.len() - 1) / left;
            left -= 1;
            let (folders, name) = components(&source.path)?;
            let text = match self.read(session, &folders, name) {
                Ok(text) => text,
                Err(message) => {
                    source.omitted = Some(message);
                    continue;
                }
            };
            let Some(excerpt) = fit(&source.path, &text, allowance.saturating_sub(1))? else {
                source.omitted = Some("Budget exhausted");
                continue;
            };
            if payload.len() > 1 {
                payload.push(',');
            }
            payload.push_str(&encoded(&excerpt)?);
            source.excerpt = Some(excerpt);
        }
        payload.push(']');
        if payload.len() > budget {
            return Err("Context exceeds budget.");
        }
        Ok(Preview {
            sources,
            bytes: payload.len(),
            payload,
            budget,
        })
    }
}
