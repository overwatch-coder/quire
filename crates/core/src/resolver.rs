use crate::models::{Creator, ItemType, NewItemInput};
use serde_json::Value;
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ResolveError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Failed to parse metadata response: {0}")]
    Parse(String),
}

/// Normalizes a CrossRef `/works/<doi>` JSON response into a Quire `NewItemInput`.
pub fn parse_crossref_work(json: &Value) -> Result<NewItemInput, ResolveError> {
    let msg = json.get("message").unwrap_or(json);
    let title = msg
        .get("title")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    if title.is_empty() {
        return Err(ResolveError::Parse("CrossRef payload missing title".to_string()));
    }

    let doi = msg
        .get("DOI")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let url = msg
        .get("URL")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let publication_title = msg
        .get("container-title")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let year = msg
        .pointer("/published/date-parts/0/0")
        .or_else(|| msg.pointer("/published-print/date-parts/0/0"))
        .or_else(|| msg.pointer("/published-online/date-parts/0/0"))
        .and_then(|v| v.as_i64())
        .map(|y| y as i32);

    let creators = msg
        .get("author")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(i, a)| Creator {
                    first_name: a
                        .get("given")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    last_name: a
                        .get("family")
                        .and_then(|v| v.as_str())
                        .or_else(|| a.get("name").and_then(|v| v.as_str()))
                        .unwrap_or("")
                        .to_string(),
                    creator_type: "author".to_string(),
                    order_index: i,
                })
                .collect()
        })
        .unwrap_or_default();

    let raw_type = msg.get("type").and_then(|v| v.as_str()).unwrap_or("");
    let item_type = match raw_type {
        "journal-article" => ItemType::JournalArticle,
        "proceedings-article" => ItemType::ConferencePaper,
        "book" | "monograph" => ItemType::Book,
        "book-chapter" => ItemType::BookSection,
        "posted-content" => ItemType::Preprint,
        "report" => ItemType::Report,
        "dissertation" => ItemType::Thesis,
        _ => ItemType::JournalArticle,
    };

    let mut fields = BTreeMap::new();
    for (src, dst) in [
        ("volume", "volume"),
        ("issue", "issue"),
        ("page", "pages"),
        ("publisher", "publisher"),
    ] {
        if let Some(val) = msg.get(src).and_then(|v| v.as_str()) {
            fields.insert(dst.to_string(), val.to_string());
        }
    }

    let abstract_note = msg
        .get("abstract")
        .and_then(|v| v.as_str())
        .map(strip_xml_tags)
        .unwrap_or_default();

    Ok(NewItemInput {
        key: None,
        item_type,
        title,
        abstract_note,
        publication_title,
        date: year.map(|y| y.to_string()).unwrap_or_default(),
        year,
        doi,
        isbn: String::new(),
        url,
        citekey: None,
        citekey_pinned: false,
        creators,
        tags: Vec::new(),
        collections: Vec::new(),
        fields,
    })
}

fn decode_xml_entities(input: &str) -> String {
    input
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
}

fn strip_xml_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut inside_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => inside_tag = true,
            '>' => {
                inside_tag = false;
                out.push(' ');
            }
            _ if !inside_tag => out.push(ch),
            _ => {}
        }
    }
    decode_xml_entities(&out)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn extract_tag_inner<'a>(block: &'a str, tag: &str) -> Option<&'a str> {
    let open_exact = format!("<{tag}>");
    let open_prefix = format!("<{tag} ");
    let start_pos = block
        .find(&open_exact)
        .map(|i| i + open_exact.len())
        .or_else(|| {
            block.find(&open_prefix).and_then(|i| {
                block[i..]
                    .find('>')
                    .map(|gt| i + gt + 1)
            })
        })?;
    let close = format!("</{tag}>");
    let end_rel = block[start_pos..].find(&close)?;
    Some(&block[start_pos..start_pos + end_rel])
}

/// Normalizes an arXiv URL, `arXiv:` URN, or bare ID (e.g. `2401.12345` or `hep-th/9905111`).
pub fn normalize_arxiv_id(raw: &str) -> Option<String> {
    let mut s = raw.trim();
    if s.is_empty() {
        return None;
    }

    let lower = s.to_ascii_lowercase();
    if lower.starts_with("https://arxiv.org/abs/")
        || lower.starts_with("http://arxiv.org/abs/")
    {
        s = &s[s.find("/abs/")? + 5..];
    } else if lower.starts_with("https://arxiv.org/pdf/")
        || lower.starts_with("http://arxiv.org/pdf/")
    {
        s = &s[s.find("/pdf/")? + 5..];
        if s.to_ascii_lowercase().ends_with(".pdf") {
            s = &s[..s.len() - 4];
        }
    } else if lower.starts_with("https://doi.org/10.48550/arxiv.")
        || lower.starts_with("http://doi.org/10.48550/arxiv.")
        || lower.starts_with("10.48550/arxiv.")
    {
        let idx = lower.find("arxiv.")?;
        s = &s[idx + 6..];
    } else if lower.starts_with("arxiv:") {
        s = s[6..].trim();
    } else {
        // Check bare modern arXiv ID: YYMM.NNNN(N)(vK) or legacy category/NNNNNNN
        let core = s.split('v').next().unwrap_or(s);
        let is_modern = core.split_once('.').is_some_and(|(left, right)| {
            left.len() == 4
                && left.chars().all(|c| c.is_ascii_digit())
                && (4..=5).contains(&right.len())
                && right.chars().all(|c| c.is_ascii_digit())
        });
        let is_legacy = core.split_once('/').is_some_and(|(cat, num)| {
            !cat.is_empty()
                && cat.chars().all(|c| c.is_ascii_alphabetic() || c == '-')
                && num.len() == 7
                && num.chars().all(|c| c.is_ascii_digit())
        });
        if !is_modern && !is_legacy {
            return None;
        }
    }

    let clean = s.split(['?', '#']).next().unwrap_or(s).trim_matches('/');
    if clean.is_empty() {
        None
    } else {
        Some(clean.to_string())
    }
}

/// Parses an arXiv Atom feed `<entry>` into a Quire `NewItemInput`.
pub fn parse_arxiv_atom(xml: &str) -> Result<NewItemInput, ResolveError> {
    let entry = extract_tag_inner(xml, "entry")
        .ok_or_else(|| ResolveError::Parse("arXiv Atom response missing <entry>".to_string()))?;

    let raw_title = extract_tag_inner(entry, "title").unwrap_or("").trim();
    let title = decode_xml_entities(raw_title)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if title.is_empty() {
        return Err(ResolveError::Parse("arXiv entry missing <title>".to_string()));
    }

    let abstract_note = extract_tag_inner(entry, "summary")
        .map(|s| {
            decode_xml_entities(s)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default();

    let url = extract_tag_inner(entry, "id")
        .unwrap_or("")
        .trim()
        .to_string();

    let published = extract_tag_inner(entry, "published").unwrap_or("").trim();
    let date = published.get(0..10).unwrap_or(published).to_string();
    let year = published.get(0..4).and_then(|y| y.parse::<i32>().ok());

    let mut creators = Vec::new();
    let mut cursor = entry;
    let mut order_index = 0usize;
    while let Some(author_start) = cursor.find("<author>") {
        let rest = &cursor[author_start + "<author>".len()..];
        let Some(author_end) = rest.find("</author>") else {
            break;
        };
        let author_block = &rest[..author_end];
        if let Some(full_name) = extract_tag_inner(author_block, "name") {
            let clean = decode_xml_entities(full_name)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if !clean.is_empty() {
                let (first_name, last_name) = match clean.rsplit_once(' ') {
                    Some((first, last)) => (first.trim().to_string(), last.trim().to_string()),
                    None => (String::new(), clean),
                };
                creators.push(Creator {
                    first_name,
                    last_name,
                    creator_type: "author".to_string(),
                    order_index,
                });
                order_index += 1;
            }
        }
        cursor = &rest[author_end + "</author>".len()..];
    }

    let arxiv_id = url
        .split("/abs/")
        .nth(1)
        .map(|s| s.trim().to_string())
        .unwrap_or_default();

    let doi = extract_tag_inner(entry, "arxiv:doi")
        .map(|d| d.trim().to_string())
        .filter(|d| !d.is_empty())
        .unwrap_or_else(|| {
            if arxiv_id.is_empty() {
                String::new()
            } else {
                let base_id = arxiv_id
                    .split_once('v')
                    .filter(|(_, ver)| ver.chars().all(|c| c.is_ascii_digit()))
                    .map(|(base, _)| base)
                    .unwrap_or(&arxiv_id);
                format!("10.48550/arXiv.{base_id}")
            }
        });

    let publication_title = extract_tag_inner(entry, "arxiv:journal_ref")
        .map(|s| decode_xml_entities(s).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            if arxiv_id.is_empty() {
                "arXiv".to_string()
            } else {
                format!("arXiv:{arxiv_id}")
            }
        });

    let mut fields = BTreeMap::new();
    if !arxiv_id.is_empty() {
        fields.insert("archiveID".to_string(), format!("arXiv:{arxiv_id}"));
    }

    Ok(NewItemInput {
        key: None,
        item_type: ItemType::Preprint,
        title,
        abstract_note,
        publication_title,
        date,
        year,
        doi,
        isbn: String::new(),
        url,
        citekey: None,
        citekey_pinned: false,
        creators,
        tags: Vec::new(),
        collections: Vec::new(),
        fields,
    })
}

pub async fn fetch_crossref_by_doi(doi: &str) -> Result<NewItemInput, ResolveError> {
    let clean_doi = doi
        .trim()
        .trim_start_matches("https://doi.org/")
        .trim_start_matches("http://doi.org/")
        .trim_start_matches("doi:");

    let url = format!("https://api.crossref.org/works/{clean_doi}");
    let client = reqwest::Client::builder()
        .user_agent("Quire/0.1 (mailto:support@quire.local)")
        .build()?;
    let json: Value = client.get(url).send().await?.error_for_status()?.json().await?;
    parse_crossref_work(&json)
}

pub async fn fetch_arxiv_by_id(arxiv_id: &str) -> Result<NewItemInput, ResolveError> {
    let clean_id = normalize_arxiv_id(arxiv_id).unwrap_or_else(|| arxiv_id.trim().to_string());
    let url = format!("https://export.arxiv.org/api/query?id_list={clean_id}");
    let client = reqwest::Client::builder()
        .user_agent("Quire/0.1 (mailto:support@quire.local)")
        .build()?;
    let xml = client.get(url).send().await?.error_for_status()?.text().await?;
    parse_arxiv_atom(&xml)
}

/// Resolves either an arXiv identifier/URL or a DOI via CrossRef / arXiv APIs.
pub async fn resolve_identifier(raw: &str) -> Result<NewItemInput, ResolveError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ResolveError::Parse(
            "Enter a DOI (e.g. 10.1038/...) or arXiv ID (e.g. 2401.12345)".to_string(),
        ));
    }
    if let Some(arxiv_id) = normalize_arxiv_id(trimmed) {
        fetch_arxiv_by_id(&arxiv_id).await
    } else {
        fetch_crossref_by_doi(trimmed).await
    }
}
