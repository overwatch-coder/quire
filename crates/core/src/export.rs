use crate::citekey::extract_year;
use crate::models::{ExportFormat, ExportProfile, ExportResult, FieldFilterMode, Item};
use std::collections::{BTreeMap, HashSet};

/// Renders Items into BibTeX, BibLaTeX, RIS, CSL JSON, or Obsidian Markdown
/// while enforcing field filters, tag exclusions, and attachment/note toggles.
pub struct ExportEngine;

impl ExportEngine {
    pub fn export_items(items: &[Item], profile: &ExportProfile) -> ExportResult {
        let excluded_tags: HashSet<String> = profile
            .excluded_tags
            .iter()
            .map(|t| t.trim().to_ascii_lowercase())
            .collect();

        let mut included_items = Vec::new();
        let mut excluded_count = 0usize;

        for item in items {
            if item.deleted {
                continue;
            }
            if profile.skip_items_with_excluded_tags
                && item
                    .tags
                    .iter()
                    .any(|t| excluded_tags.contains(&t.trim().to_ascii_lowercase()))
            {
                excluded_count += 1;
                continue;
            }
            included_items.push(item);
        }

        let mut stripped_fields_summary: BTreeMap<String, usize> = BTreeMap::new();
        let mut csl_entries = Vec::new();
        let mut chunks = Vec::new();

        for item in &included_items {
            let filtered = filter_item_fields(item, profile, &excluded_tags, &mut stripped_fields_summary);
            match profile.format {
                ExportFormat::Bibtex => chunks.push(render_bibtex(item, &filtered, false)),
                ExportFormat::Biblatex => chunks.push(render_bibtex(item, &filtered, true)),
                ExportFormat::Ris => chunks.push(render_ris(item, &filtered)),
                ExportFormat::CslJson => csl_entries.push(render_csl_json(item, &filtered)),
                ExportFormat::ObsidianMarkdown => {
                    chunks.push(render_obsidian_markdown(item, &filtered))
                }
            }
        }

        let output = match profile.format {
            ExportFormat::CslJson => serde_json::to_string_pretty(&csl_entries).unwrap_or_else(|_| "[]".to_string()),
            ExportFormat::ObsidianMarkdown => chunks.join("\n\n---\n\n"),
            _ => chunks.join("\n\n"),
        };

        ExportResult {
            output,
            included_count: included_items.len(),
            excluded_count,
            stripped_fields_summary,
        }
    }
}

struct FilteredFields {
    fields: BTreeMap<String, String>,
    tags: Vec<String>,
    include_notes: bool,
    include_annotations: bool,
    include_file_paths: bool,
}

fn filter_item_fields(
    item: &Item,
    profile: &ExportProfile,
    excluded_tags: &HashSet<String>,
    stripped_summary: &mut BTreeMap<String, usize>,
) -> FilteredFields {
    let mut raw: BTreeMap<String, String> = BTreeMap::new();
    if !item.title.is_empty() {
        raw.insert("title".to_string(), item.title.clone());
    }
    if !item.publication_title.is_empty() {
        raw.insert("publicationTitle".to_string(), item.publication_title.clone());
    }
    if !item.date.is_empty() {
        raw.insert("date".to_string(), item.date.clone());
    }
    let yr = extract_year(item.year, &item.date);
    if !yr.is_empty() {
        raw.insert("year".to_string(), yr);
    }
    if !item.doi.is_empty() {
        raw.insert("doi".to_string(), item.doi.clone());
    }
    if !item.isbn.is_empty() {
        raw.insert("isbn".to_string(), item.isbn.clone());
    }
    if !item.url.is_empty() {
        raw.insert("url".to_string(), item.url.clone());
    }
    if !item.abstract_note.is_empty() {
        raw.insert("abstract".to_string(), item.abstract_note.clone());
    }
    for (k, v) in &item.fields {
        if !v.is_empty() {
            raw.entry(k.clone()).or_insert_with(|| v.clone());
        }
    }

    let listed: HashSet<String> = profile
        .field_list
        .iter()
        .map(|f| f.trim().to_ascii_lowercase())
        .collect();

    let mut kept = BTreeMap::new();
    for (k, v) in raw {
        let kl = k.to_ascii_lowercase();
        let mut drop_reason = false;

        if kl == "abstract" && !profile.include_abstract {
            drop_reason = true;
        } else if (kl == "url" || kl == "urldate") && !profile.include_urls {
            drop_reason = true;
        } else if (kl == "file" || kl == "filepath") && !profile.include_file_paths {
            drop_reason = true;
        } else {
            match profile.field_filter_mode {
                FieldFilterMode::ExcludeListed => {
                    if listed.contains(&kl) {
                        drop_reason = true;
                    }
                }
                FieldFilterMode::IncludeOnlyListed => {
                    if !listed.contains(&kl) {
                        drop_reason = true;
                    }
                }
            }
        }

        if drop_reason {
            *stripped_summary.entry(k).or_insert(0) += 1;
        } else {
            kept.insert(k, v);
        }
    }

    if !profile.include_notes && !item.notes.is_empty() {
        *stripped_summary.entry("notes".to_string()).or_insert(0) += item.notes.len();
    }
    if !profile.include_annotations && !item.annotations.is_empty() {
        *stripped_summary.entry("annotations".to_string()).or_insert(0) += item.annotations.len();
    }
    if !profile.include_file_paths && !item.attachments.is_empty() {
        *stripped_summary.entry("file".to_string()).or_insert(0) += item.attachments.len();
    }

    let tags: Vec<String> = item
        .tags
        .iter()
        .filter(|t| {
            let tl = t.trim().to_ascii_lowercase();
            if excluded_tags.contains(&tl) {
                *stripped_summary.entry("tags".to_string()).or_insert(0) += 1;
                false
            } else {
                true
            }
        })
        .cloned()
        .collect();

    FilteredFields {
        fields: kept,
        tags,
        include_notes: profile.include_notes,
        include_annotations: profile.include_annotations,
        include_file_paths: profile.include_file_paths,
    }
}

fn bibtex_entry_type(item: &Item, biblatex: bool) -> &'static str {
    match item.item_type.as_str() {
        "journalArticle" => "article",
        "book" => "book",
        "bookSection" => "incollection",
        "conferencePaper" => "inproceedings",
        "preprint" => {
            if biblatex {
                "online"
            } else {
                "misc"
            }
        }
        "thesis" => "phdthesis",
        "report" => "techreport",
        "webpage" | "software" => {
            if biblatex {
                "online"
            } else {
                "misc"
            }
        }
        _ => "misc",
    }
}

fn format_creators_bibtex(item: &Item) -> String {
    item.creators
        .iter()
        .filter(|c| c.creator_type == "author" || c.creator_type == "inventor")
        .map(|c| {
            if c.first_name.trim().is_empty() {
                c.last_name.trim().to_string()
            } else {
                format!("{}, {}", c.last_name.trim(), c.first_name.trim())
            }
        })
        .collect::<Vec<_>>()
        .join(" and ")
}

fn render_bibtex(item: &Item, filtered: &FilteredFields, biblatex: bool) -> String {
    let etype = bibtex_entry_type(item, biblatex);
    let citekey = if item.citekey.is_empty() {
        &item.key
    } else {
        &item.citekey
    };
    let mut lines = vec![format!("@{etype}{{{citekey},")];

    if let Some(title) = filtered.fields.get("title") {
        lines.push(format!("  title = {{{{{}}}}},", escape_bibtex(title)));
    }
    let authors = format_creators_bibtex(item);
    if !authors.is_empty() {
        lines.push(format!("  author = {{{}}},", escape_bibtex(&authors)));
    }
    if let Some(pub_title) = filtered.fields.get("publicationTitle") {
        let key = if biblatex {
            "journaltitle"
        } else if etype == "inproceedings" || etype == "incollection" {
            "booktitle"
        } else {
            "journal"
        };
        lines.push(format!("  {key} = {{{}}},", escape_bibtex(pub_title)));
    }
    if biblatex {
        if let Some(date) = filtered.fields.get("date") {
            lines.push(format!("  date = {{{}}},", escape_bibtex(date)));
        } else if let Some(year) = filtered.fields.get("year") {
            lines.push(format!("  year = {{{}}},", escape_bibtex(year)));
        }
    } else if let Some(year) = filtered.fields.get("year") {
        lines.push(format!("  year = {{{}}},", escape_bibtex(year)));
    }

    for (k, v) in &filtered.fields {
        if matches!(
            k.as_str(),
            "title" | "publicationTitle" | "date" | "year"
        ) {
            continue;
        }
        let field_name = match k.as_str() {
            "volume" | "issue" | "number" | "pages" | "publisher" | "doi" | "isbn" | "url"
            | "abstract" | "language" => {
                if k == "issue" {
                    "number"
                } else {
                    k.as_str()
                }
            }
            other => other,
        };
        lines.push(format!("  {field_name} = {{{}}},", escape_bibtex(v)));
    }

    if !filtered.tags.is_empty() {
        lines.push(format!(
            "  keywords = {{{}}},",
            escape_bibtex(&filtered.tags.join(", "))
        ));
    }

    if filtered.include_file_paths && !item.attachments.is_empty() {
        let paths: Vec<String> = item
            .attachments
            .iter()
            .filter(|a| !a.path.is_empty())
            .map(|a| format!("{}:{}:{}", a.title, a.path, a.content_type))
            .collect();
        if !paths.is_empty() {
            lines.push(format!("  file = {{{}}},", escape_bibtex(&paths.join(";"))));
        }
    }

    if filtered.include_notes && !item.notes.is_empty() {
        let combined = item
            .notes
            .iter()
            .map(|n| n.content.trim())
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("\n\n");
        if !combined.is_empty() {
            lines.push(format!("  annotation = {{{}}},", escape_bibtex(&combined)));
        }
    }

    lines.push("}".to_string());
    lines.join("\n")
}

fn escape_bibtex(s: &str) -> String {
    s.replace('\\', "\\\\")
}

fn render_ris(item: &Item, filtered: &FilteredFields) -> String {
    let ty = match item.item_type.as_str() {
        "journalArticle" => "JOUR",
        "book" => "BOOK",
        "bookSection" => "CHAP",
        "conferencePaper" => "CONF",
        "thesis" => "THES",
        "report" => "RPRT",
        "webpage" => "ELEC",
        _ => "GEN",
    };
    let mut lines = vec![format!("TY  - {ty}")];
    if let Some(title) = filtered.fields.get("title") {
        lines.push(format!("TI  - {title}"));
    }
    for c in &item.creators {
        lines.push(format!("AU  - {}, {}", c.last_name, c.first_name));
    }
    if let Some(year) = filtered.fields.get("year") {
        lines.push(format!("PY  - {year}"));
    }
    if let Some(pub_title) = filtered.fields.get("publicationTitle") {
        lines.push(format!("T2  - {pub_title}"));
    }
    if let Some(doi) = filtered.fields.get("doi") {
        lines.push(format!("DO  - {doi}"));
    }
    if let Some(url) = filtered.fields.get("url") {
        lines.push(format!("UR  - {url}"));
    }
    if let Some(abs) = filtered.fields.get("abstract") {
        lines.push(format!("AB  - {abs}"));
    }
    for tag in &filtered.tags {
        lines.push(format!("KW  - {tag}"));
    }
    if filtered.include_notes {
        for n in &item.notes {
            if !n.content.trim().is_empty() {
                lines.push(format!("N1  - {}", n.content.trim()));
            }
        }
    }
    if filtered.include_file_paths {
        for a in &item.attachments {
            if !a.path.is_empty() {
                lines.push(format!("L1  - {}", a.path));
            }
        }
    }
    lines.push("ER  - ".to_string());
    lines.join("\n")
}

fn render_csl_json(item: &Item, filtered: &FilteredFields) -> serde_json::Value {
    let csl_type = match item.item_type.as_str() {
        "journalArticle" => "article-journal",
        "book" => "book",
        "bookSection" => "chapter",
        "conferencePaper" => "paper-conference",
        "thesis" => "thesis",
        "report" => "report",
        "webpage" => "webpage",
        _ => "article",
    };
    let mut obj = serde_json::Map::new();
    obj.insert(
        "id".to_string(),
        serde_json::Value::String(if item.citekey.is_empty() {
            item.key.clone()
        } else {
            item.citekey.clone()
        }),
    );
    obj.insert(
        "type".to_string(),
        serde_json::Value::String(csl_type.to_string()),
    );
    if let Some(t) = filtered.fields.get("title") {
        obj.insert("title".to_string(), serde_json::Value::String(t.clone()));
    }
    if !item.creators.is_empty() {
        let authors: Vec<serde_json::Value> = item
            .creators
            .iter()
            .map(|c| {
                serde_json::json!({
                    "family": c.last_name,
                    "given": c.first_name
                })
            })
            .collect();
        obj.insert("author".to_string(), serde_json::Value::Array(authors));
    }
    if let Some(pub_title) = filtered.fields.get("publicationTitle") {
        obj.insert(
            "container-title".to_string(),
            serde_json::Value::String(pub_title.clone()),
        );
    }
    if let Some(year) = filtered.fields.get("year") {
        if let Ok(yn) = year.parse::<i32>() {
            obj.insert(
                "issued".to_string(),
                serde_json::json!({ "date-parts": [[yn]] }),
            );
        }
    }
    for (k, json_k) in [
        ("doi", "DOI"),
        ("isbn", "ISBN"),
        ("url", "URL"),
        ("abstract", "abstract"),
        ("volume", "volume"),
        ("issue", "issue"),
        ("pages", "page"),
        ("publisher", "publisher"),
    ] {
        if let Some(v) = filtered.fields.get(k) {
            obj.insert(json_k.to_string(), serde_json::Value::String(v.clone()));
        }
    }
    serde_json::Value::Object(obj)
}

fn render_obsidian_markdown(item: &Item, filtered: &FilteredFields) -> String {
    let mut out = Vec::new();
    out.push("---".to_string());
    out.push(format!(
        "citekey: {}",
        if item.citekey.is_empty() {
            &item.key
        } else {
            &item.citekey
        }
    ));
    if let Some(title) = filtered.fields.get("title") {
        out.push(format!("title: {:?}", title));
    }
    if !item.creators.is_empty() {
        out.push("authors:".to_string());
        for c in &item.creators {
            let full = format!("{} {}", c.first_name, c.last_name).trim().to_string();
            out.push(format!("  - {:?}", full));
        }
    }
    if let Some(year) = filtered.fields.get("year") {
        out.push(format!("year: {year}"));
    }
    if let Some(pub_title) = filtered.fields.get("publicationTitle") {
        out.push(format!("venue: {:?}", pub_title));
    }
    if let Some(doi) = filtered.fields.get("doi") {
        out.push(format!("doi: {:?}", doi));
    }
    if let Some(url) = filtered.fields.get("url") {
        out.push(format!("url: {:?}", url));
    }
    if !filtered.tags.is_empty() {
        out.push("tags:".to_string());
        for t in &filtered.tags {
            out.push(format!("  - {:?}", t));
        }
    }
    out.push("---".to_string());
    out.push(String::new());
    out.push(format!("# {}", item.title));

    if let Some(abs) = filtered.fields.get("abstract") {
        out.push(String::new());
        out.push("## Abstract".to_string());
        out.push(abs.clone());
    }

    if filtered.include_annotations && !item.annotations.is_empty() {
        out.push(String::new());
        out.push("## Highlights & Annotations".to_string());
        for ann in &item.annotations {
            let page = if ann.page_label.is_empty() {
                String::new()
            } else {
                format!(" (p. {})", ann.page_label)
            };
            if !ann.text.trim().is_empty() {
                out.push(format!("> {}{page}", ann.text.trim()));
            }
            if !ann.comment.trim().is_empty() {
                out.push(format!("- Note: {}", ann.comment.trim()));
            }
        }
    }

    if filtered.include_notes && !item.notes.is_empty() {
        out.push(String::new());
        out.push("## Notes".to_string());
        for note in &item.notes {
            if !note.title.is_empty() {
                out.push(format!("### {}", note.title));
            }
            out.push(note.content.clone());
        }
    }

    if filtered.include_file_paths && !item.attachments.is_empty() {
        out.push(String::new());
        out.push("## Files".to_string());
        for att in &item.attachments {
            out.push(format!("- [[{}]] (`{}`)", att.title, att.path));
        }
    }

    out.join("\n")
}
