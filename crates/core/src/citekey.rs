use crate::models::{Creator, Item};
use std::collections::HashSet;

const STOPWORDS: &[&str] = &[
    "a", "an", "and", "as", "at", "by", "for", "from", "in", "into", "is", "of", "on", "or",
    "the", "to", "with", "via", "using", "toward", "towards",
];

/// Generates Better BibTeX-compatible citation keys while respecting pinned keys.
#[derive(Debug, Clone)]
pub struct CitekeyGenerator {
    pub template: String,
}

impl Default for CitekeyGenerator {
    fn default() -> Self {
        Self {
            template: "{auth}{year}{shorttitle}".to_string(),
        }
    }
}

impl CitekeyGenerator {
    pub fn new(template: impl Into<String>) -> Self {
        Self {
            template: template.into(),
        }
    }

    pub fn generate_for_item(&self, item: &Item, existing_keys: &HashSet<String>) -> String {
        if item.citekey_pinned && !item.citekey.is_empty() {
            return item.citekey.clone();
        }
        let base = self.build_base(&item.creators, item.year, &item.date, &item.title);
        disambiguate(&base, existing_keys)
    }

    pub fn build_base(
        &self,
        creators: &[Creator],
        year: Option<i32>,
        date: &str,
        title: &str,
    ) -> String {
        let auth = primary_author_slug(creators);
        let yr = extract_year(year, date);
        let short = short_title_word(title);

        let raw = self
            .template
            .replace("{auth}", &auth)
            .replace("{year}", &yr)
            .replace("{shorttitle}", &short);

        let cleaned = sanitize_ascii(&raw);
        if cleaned.is_empty() {
            "untitled".to_string()
        } else {
            cleaned
        }
    }
}

fn disambiguate(base: &str, existing_keys: &HashSet<String>) -> String {
    if !existing_keys.contains(base) {
        return base.to_string();
    }
    for idx in 0..702usize {
        let suffix = index_to_alpha(idx);
        let candidate = format!("{base}{suffix}");
        if !existing_keys.contains(&candidate) {
            return candidate;
        }
    }
    format!("{base}_{}", existing_keys.len() + 1)
}

fn index_to_alpha(idx: usize) -> String {
    if idx < 26 {
        ((b'a' + idx as u8) as char).to_string()
    } else {
        let first = (b'a' + ((idx / 26) - 1) as u8) as char;
        let second = (b'a' + (idx % 26) as u8) as char;
        format!("{first}{second}")
    }
}

fn primary_author_slug(creators: &[Creator]) -> String {
    let preferred = creators
        .iter()
        .find(|c| c.creator_type == "author")
        .or_else(|| creators.first());

    match preferred {
        Some(c) if !c.last_name.trim().is_empty() => sanitize_ascii(&c.last_name),
        Some(c) if !c.first_name.trim().is_empty() => sanitize_ascii(&c.first_name),
        _ => "anon".to_string(),
    }
}

pub fn extract_year(year: Option<i32>, date: &str) -> String {
    if let Some(y) = year {
        if (1000..=2999).contains(&y) {
            return y.to_string();
        }
    }
    for token in date.split(|c: char| !c.is_ascii_digit()) {
        if token.len() == 4 {
            if let Ok(y) = token.parse::<i32>() {
                if (1000..=2999).contains(&y) {
                    return y.to_string();
                }
            }
        }
    }
    String::new()
}

pub fn short_title_word(title: &str) -> String {
    let words: Vec<String> = title
        .split(|c: char| !c.is_alphanumeric())
        .map(sanitize_ascii)
        .filter(|w| !w.is_empty())
        .collect();

    words
        .iter()
        .find(|w| !STOPWORDS.contains(&w.as_str()))
        .or_else(|| words.first())
        .cloned()
        .unwrap_or_default()
}

pub fn sanitize_ascii(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        let mapped = match ch {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'Á' | 'À' | 'Â' | 'Ä' | 'Ã' | 'Å' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'Ó' | 'Ò' | 'Ô' | 'Ö' | 'Õ' | 'Ø' => 'o',
            'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
            'ñ' | 'Ñ' => 'n',
            'ç' | 'Ç' => 'c',
            'ß' => {
                out.push_str("ss");
                continue;
            }
            c if c.is_ascii_alphanumeric() => c.to_ascii_lowercase(),
            _ => continue,
        };
        out.push(mapped);
    }
    out
}
