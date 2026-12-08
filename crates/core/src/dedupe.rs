use crate::models::{Creator, Item, ItemType, NewItemInput};
use crate::resolver::normalize_arxiv_id;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DuplicateConfidence {
    High,
    Medium,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SmartMergePlan {
    pub master_key: String,
    pub duplicate_keys: Vec<String>,
    pub merged_input: NewItemInput,
    pub field_sources: BTreeMap<String, String>,
    pub gains: Vec<String>,
    pub total_attachments: usize,
    pub total_notes: usize,
    pub total_annotations: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateGroup {
    pub id: String,
    pub confidence: DuplicateConfidence,
    pub reasons: Vec<String>,
    pub items: Vec<Item>,
    pub recommended: SmartMergePlan,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicatesSummary {
    pub groups: Vec<DuplicateGroup>,
    pub total_groups: usize,
    pub high_confidence_groups: usize,
    pub total_redundant_items: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchMergeSummary {
    pub groups_merged: usize,
    pub items_removed: usize,
    pub merged_keys: Vec<String>,
}

pub fn normalize_doi(raw: &str) -> Option<String> {
    let mut s = raw.trim().to_ascii_lowercase();
    for prefix in ["https://doi.org/", "http://doi.org/", "doi:"] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = rest.trim().to_string();
        }
    }
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

pub fn extract_arxiv_base_id(item: &Item) -> Option<String> {
    let candidates = [
        item.fields.get("archiveID").map(String::as_str).unwrap_or(""),
        item.doi.as_str(),
        item.url.as_str(),
    ];
    for c in candidates {
        if let Some(id) = normalize_arxiv_id(c) {
            let base = id
                .split_once('v')
                .filter(|(_, ver)| !ver.is_empty() && ver.chars().all(|ch| ch.is_ascii_digit()))
                .map(|(left, _)| left)
                .unwrap_or(&id);
            return Some(base.to_ascii_lowercase());
        }
    }
    None
}

fn unwrap_latex_command_once(s: &str, cmd: &str) -> Option<String> {
    let idx = s.find(cmd)?;
    let rest_start = idx + cmd.len();
    let bytes = s.as_bytes();
    let mut depth = 1usize;
    let mut pos = rest_start;
    while pos < bytes.len() {
        let ch = s[pos..].chars().next()?;
        let ch_len = ch.len_utf8();
        if ch == '{' {
            depth += 1;
        } else if ch == '}' {
            depth -= 1;
            if depth == 0 {
                let inner = &s[rest_start..pos];
                let mut out = String::with_capacity(s.len());
                out.push_str(&s[..idx]);
                out.push_str(inner);
                out.push_str(&s[pos + ch_len..]);
                return Some(out);
            }
        }
        pos += ch_len;
    }
    None
}

fn strip_simple_html_tags(input: &str) -> String {
    const ALLOWED_TAGS: &[&str] = &[
        "i", "/i", "b", "/b", "em", "/em", "strong", "/strong", "sup", "/sup", "sub", "/sub",
        "span", "/span", "sc", "/sc", "u", "/u", "inf", "/inf",
    ];
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(lt) = rest.find('<') {
        out.push_str(&rest[..lt]);
        let after_lt = &rest[lt + 1..];
        if let Some(gt) = after_lt.find('>') {
            let tag_inner = after_lt[..gt].trim();
            let tag_name = tag_inner
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            if ALLOWED_TAGS.contains(&tag_name.as_str()) {
                rest = &after_lt[gt + 1..];
                continue;
            }
        }
        out.push('<');
        rest = after_lt;
    }
    out.push_str(rest);
    out
}

/// Cleans LaTeX math/text wrappers, simple HTML formatting tags, entities, and stray braces from titles/venues.
pub fn sanitize_display_text(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    if s.is_empty() {
        return s;
    }

    // Decode common HTML entities
    for (ent, rep) in [
        ("&amp;", "&"),
        ("&ndash;", "–"),
        ("&mdash;", "—"),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&#39;", "'"),
        ("&apos;", "'"),
        ("&nbsp;", " "),
    ] {
        if s.contains(ent) {
            s = s.replace(ent, rep);
        }
    }

    // Strip simple HTML formatting tags
    if s.contains('<') && s.contains('>') {
        s = strip_simple_html_tags(&s);
    }

    // Unwrap LaTeX text/formatting commands and superscript/subscript wrappers iteratively
    const LATEX_WRAPPERS: &[&str] = &[
        "\\text{",
        "\\mathrm{",
        "\\textbf{",
        "\\textit{",
        "\\emph{",
        "\\mathcal{",
        "\\mathbf{",
        "\\mathit{",
        "\\mathsf{",
        "\\texttt{",
        "\\rm{",
        "\\it{",
        "^{",
        "_{",
    ];
    for _ in 0..16 {
        let mut changed = false;
        for cmd in LATEX_WRAPPERS {
            if let Some(next) = unwrap_latex_command_once(&s, cmd) {
                s = next;
                changed = true;
                break;
            }
        }
        if !changed {
            break;
        }
    }

    // Remove math delimiters and leftover BibTeX/LaTeX braces
    if s.contains('$') {
        s = s.replace('$', "");
    }
    if s.contains('{') || s.contains('}') {
        s = s.replace(['{', '}'], "");
    }

    // Collapse multiple spaces cleanly
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn has_markup_artifacts(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    s.contains('$')
        || s.contains('{')
        || s.contains('}')
        || lower.contains("\\text")
        || lower.contains("\\math")
        || lower.contains("\\emph")
        || lower.contains("^{")
        || lower.contains("_{")
        || lower.contains("</sup>")
        || lower.contains("</sub>")
        || lower.contains("</i>")
        || lower.contains("</b>")
        || lower.contains("</em>")
        || lower.contains("</strong>")
        || lower.contains("&amp;")
        || lower.contains("&ndash;")
        || lower.contains("&mdash;")
        || lower.contains("&#")
}

fn has_wos_symbol_artifacts(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    lower.contains(" plus plus") || lower.contains(" plus :")
}

pub fn normalize_title(raw: &str) -> String {
    let cleaned = sanitize_display_text(raw);
    let mut out = String::with_capacity(cleaned.len());
    let mut prev_space = true;
    for ch in cleaned.chars() {
        for lc in ch.to_lowercase() {
            if lc.is_alphanumeric() {
                out.push(lc);
                prev_space = false;
            } else if !prev_space {
                out.push(' ');
                prev_space = true;
            }
        }
    }
    let trimmed = out.trim();
    if trimmed == "untitled item" {
        String::new()
    } else {
        trimmed.to_string()
    }
}

fn is_all_caps_heavy(s: &str) -> bool {
    let mut alpha = 0usize;
    let mut upper = 0usize;
    for ch in s.chars() {
        if ch.is_ascii_alphabetic() {
            alpha += 1;
            if ch.is_ascii_uppercase() {
                upper += 1;
            }
        }
    }
    alpha >= 8 && upper * 10 > alpha * 7
}

fn title_quality_score(raw: &str, consensus_count: usize) -> i32 {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return i32::MIN / 2;
    }
    let cleaned = sanitize_display_text(trimmed);
    let mut score = cleaned.len().min(220) as i32;
    if has_markup_artifacts(trimmed) {
        score -= 140;
    }
    if has_wos_symbol_artifacts(trimmed) {
        score -= 100;
    }
    if is_all_caps_heavy(&cleaned) {
        score -= 90;
    }
    if trimmed.contains(" :") || trimmed.ends_with('.') {
        score -= 10;
    }
    if trimmed.contains('\u{FFFD}') {
        score -= 40;
    }
    score += ((consensus_count.saturating_sub(1)).min(3) as i32) * 25;
    score
}

/// Cleans Zotero SQLite internal date strings such as `"2026-10-00 2026 OCT"` -> `"2026-10"`
/// or `"2026-00-00 2026"` -> `"2026"`.
pub fn clean_date_string(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() >= 10 {
        let bytes = trimmed.as_bytes();
        let has_iso_prefix = bytes[0..4].iter().all(u8::is_ascii_digit)
            && bytes[4] == b'-'
            && bytes[5..7].iter().all(u8::is_ascii_digit)
            && bytes[7] == b'-'
            && bytes[8..10].iter().all(u8::is_ascii_digit)
            && (trimmed.len() == 10 || bytes[10] == b' ');
        if has_iso_prefix {
            let year = &trimmed[0..4];
            let month = &trimmed[5..7];
            let day = &trimmed[8..10];
            if month == "00" {
                return year.to_string();
            }
            if day == "00" {
                return format!("{year}-{month}");
            }
            return trimmed[0..10].to_string();
        }
    }
    trimmed.to_string()
}

fn date_quality_score(item: &Item) -> i32 {
    let cleaned = clean_date_string(&item.date);
    let base = if cleaned.len() == 10 {
        40
    } else if cleaned.len() == 7 {
        30
    } else if cleaned.len() == 4 {
        20
    } else if !cleaned.is_empty() {
        10
    } else {
        0
    };
    let year_bonus = if item.year.is_some() { 10 } else { 0 };
    let zotero_zero_penalty = if item.date.contains("-00") { 15 } else { 0 };
    base + year_bonus - zotero_zero_penalty
}

fn creator_richness(creators: &[Creator]) -> usize {
    creators
        .iter()
        .map(|c| {
            let first = c.first_name.trim();
            let last = c.last_name.trim();
            let first_score = if first.len() > 2 && !first.ends_with('.') {
                6
            } else if !first.is_empty() {
                2
            } else {
                0
            };
            let last_score = if !last.is_empty() { 4 } else { 0 };
            first_score + last_score
        })
        .sum()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AuthorCompat {
    Match,
    Unknown,
    Conflict,
}

fn normalize_author_surname(c: &Creator) -> String {
    let raw_last = c.last_name.trim();
    let token = if c.first_name.trim().is_empty() && raw_last.contains(' ') {
        // Handle single-field names like "Z. Cao" or "Shi W." by picking longest non-initial token
        raw_last
            .split_whitespace()
            .filter(|part| {
                let letters = part.trim_end_matches('.');
                letters.chars().count() > 1 || !part.ends_with('.')
            })
            .max_by_key(|part| part.chars().filter(|ch| ch.is_alphanumeric()).count())
            .unwrap_or(raw_last)
    } else {
        raw_last
    };
    token
        .chars()
        .flat_map(|ch| ch.to_lowercase())
        .filter(|ch| ch.is_alphanumeric())
        .collect()
}

fn extract_author_last_names(item: &Item) -> Vec<String> {
    item.creators
        .iter()
        .map(normalize_author_surname)
        .filter(|s| !s.is_empty())
        .collect()
}

fn author_compatibility(a: &Item, b: &Item) -> AuthorCompat {
    let la = extract_author_last_names(a);
    let lb = extract_author_last_names(b);
    if la.is_empty() || lb.is_empty() {
        return AuthorCompat::Unknown;
    }
    if la[0] == lb[0] || la[0].contains(&lb[0]) || lb[0].contains(&la[0]) {
        return AuthorCompat::Match;
    }
    let set_a: HashSet<&str> = la.iter().map(String::as_str).collect();
    let set_b: HashSet<&str> = lb.iter().map(String::as_str).collect();
    let shared = set_a.intersection(&set_b).count();
    let min_len = set_a.len().min(set_b.len());
    if shared >= 2 || (shared >= 1 && shared * 2 >= min_len) {
        AuthorCompat::Match
    } else {
        AuthorCompat::Conflict
    }
}

fn is_arxiv_doi(doi: &str) -> bool {
    doi.starts_with("10.48550/arxiv.")
}

fn identifiers_conflict(a: &Item, b: &Item) -> bool {
    if let (Some(da), Some(db)) = (normalize_doi(&a.doi), normalize_doi(&b.doi)) {
        if !is_arxiv_doi(&da) && !is_arxiv_doi(&db) && da != db {
            return true;
        }
    }
    if let (Some(axa), Some(axb)) = (extract_arxiv_base_id(a), extract_arxiv_base_id(b)) {
        if axa != axb {
            return true;
        }
    }
    false
}

fn title_word_jaccard(norm_a: &str, norm_b: &str) -> f32 {
    let wa: HashSet<&str> = norm_a.split_whitespace().filter(|w| w.len() >= 2).collect();
    let wb: HashSet<&str> = norm_b.split_whitespace().filter(|w| w.len() >= 2).collect();
    if wa.is_empty() || wb.is_empty() {
        return 1.0;
    }
    let inter = wa.intersection(&wb).count();
    let union = wa.union(&wb).count();
    if union == 0 {
        1.0
    } else {
        inter as f32 / union as f32
    }
}

fn years_compatible(a: &Item, b: &Item) -> bool {
    match (a.year, b.year) {
        (Some(ya), Some(yb)) => (ya - yb).abs() <= 1,
        _ => true,
    }
}

fn item_type_specificity(t: &ItemType) -> usize {
    match t {
        ItemType::JournalArticle => 10,
        ItemType::ConferencePaper => 10,
        ItemType::BookSection => 9,
        ItemType::Book => 9,
        ItemType::Thesis => 8,
        ItemType::Report => 8,
        ItemType::Patent | ItemType::Software => 7,
        ItemType::Preprint => 5,
        ItemType::Webpage => 3,
        ItemType::Other(_) => 2,
        ItemType::Document => 1,
    }
}

fn item_completeness_score(item: &Item) -> usize {
    let pdfs = item
        .attachments
        .iter()
        .filter(|a| !a.path.trim().is_empty())
        .count();
    let has_abs = usize::from(!item.abstract_note.trim().is_empty());
    let has_doi = usize::from(normalize_doi(&item.doi).is_some());
    let non_empty_fields = item
        .fields
        .values()
        .filter(|v| !v.trim().is_empty())
        .count();

    (if item.citekey_pinned { 50 } else { 0 })
        + pdfs * 40
        + has_abs * 25
        + has_doi * 20
        + item.annotations.len() * 10
        + item.notes.len() * 10
        + item.collections.len() * 6
        + item.tags.len() * 3
        + non_empty_fields * 2
        + creator_richness(&item.creators)
}

struct DisjointSet {
    parent: Vec<usize>,
}

impl DisjointSet {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
        }
    }

    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            let root = self.find(self.parent[x]);
            self.parent[x] = root;
        }
        self.parent[x]
    }

    fn union(&mut self, a: usize, b: usize) {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra != rb {
            self.parent[rb] = ra;
        }
    }
}

/// Detects duplicate clusters across active items using DOI, arXiv ID, and normalized title + author/year.
pub fn find_duplicate_groups(items: &[Item]) -> Vec<DuplicateGroup> {
    let active: Vec<&Item> = items.iter().filter(|i| !i.deleted).collect();
    if active.len() < 2 {
        return vec![];
    }

    let mut dsu_all = DisjointSet::new(active.len());
    let mut dsu_high = DisjointSet::new(active.len());
    let mut medium_edges: Vec<(usize, usize)> = Vec::new();
    let mut edge_reasons: Vec<BTreeSet<String>> = vec![BTreeSet::new(); active.len()];
    let mut edge_conf: Vec<Option<DuplicateConfidence>> = vec![None; active.len()];

    let mut mark_pair = |i: usize, j: usize, reason: &str, conf: DuplicateConfidence| {
        dsu_all.union(i, j);
        if conf == DuplicateConfidence::High {
            dsu_high.union(i, j);
        } else {
            medium_edges.push((i, j));
        }
        edge_reasons[i].insert(reason.to_string());
        edge_reasons[j].insert(reason.to_string());
        for idx in [i, j] {
            edge_conf[idx] = Some(match (edge_conf[idx], conf) {
                (Some(DuplicateConfidence::High), _) | (_, DuplicateConfidence::High) => {
                    DuplicateConfidence::High
                }
                _ => DuplicateConfidence::Medium,
            });
        }
    };

    // 1. Exact DOI bucket
    let mut by_doi: HashMap<String, Vec<usize>> = HashMap::new();
    for (idx, item) in active.iter().enumerate() {
        if let Some(doi) = normalize_doi(&item.doi) {
            by_doi.entry(doi).or_default().push(idx);
        }
    }
    for indices in by_doi.values() {
        if indices.len() > 1 {
            let first = indices[0];
            for &other in &indices[1..] {
                let ta = normalize_title(&active[first].title);
                let tb = normalize_title(&active[other].title);
                let conf = if !ta.is_empty()
                    && !tb.is_empty()
                    && title_word_jaccard(&ta, &tb) < 0.25
                    && author_compatibility(active[first], active[other]) == AuthorCompat::Conflict
                {
                    DuplicateConfidence::Medium
                } else {
                    DuplicateConfidence::High
                };
                mark_pair(first, other, "doi", conf);
            }
        }
    }

    // 2. Exact arXiv base ID bucket
    let mut by_arxiv: HashMap<String, Vec<usize>> = HashMap::new();
    for (idx, item) in active.iter().enumerate() {
        if let Some(ax) = extract_arxiv_base_id(item) {
            by_arxiv.entry(ax).or_default().push(idx);
        }
    }
    for indices in by_arxiv.values() {
        if indices.len() > 1 {
            let first = indices[0];
            for &other in &indices[1..] {
                let ta = normalize_title(&active[first].title);
                let tb = normalize_title(&active[other].title);
                let conf = if !ta.is_empty()
                    && !tb.is_empty()
                    && title_word_jaccard(&ta, &tb) < 0.25
                    && author_compatibility(active[first], active[other]) == AuthorCompat::Conflict
                {
                    DuplicateConfidence::Medium
                } else {
                    DuplicateConfidence::High
                };
                mark_pair(first, other, "arxiv", conf);
            }
        }
    }

    // 3. Normalized Title bucket
    let mut by_title: HashMap<String, Vec<usize>> = HashMap::new();
    for (idx, item) in active.iter().enumerate() {
        let norm = normalize_title(&item.title);
        if norm.len() >= 12 {
            by_title.entry(norm).or_default().push(idx);
        }
    }
    for (norm_title, indices) in by_title {
        if indices.len() < 2 {
            continue;
        }
        for i_pos in 0..indices.len() {
            for j_pos in (i_pos + 1)..indices.len() {
                let i = indices[i_pos];
                let j = indices[j_pos];
                if identifiers_conflict(active[i], active[j]) {
                    continue;
                }
                match author_compatibility(active[i], active[j]) {
                    AuthorCompat::Conflict => continue,
                    AuthorCompat::Match => {
                        let conf = if years_compatible(active[i], active[j]) {
                            DuplicateConfidence::High
                        } else {
                            DuplicateConfidence::Medium
                        };
                        mark_pair(i, j, "title_author", conf);
                    }
                    AuthorCompat::Unknown => {
                        if norm_title.len() >= 18 && years_compatible(active[i], active[j]) {
                            mark_pair(i, j, "title_only", DuplicateConfidence::Medium);
                        }
                    }
                }
            }
        }
    }

    // Check which clusters depend on Medium bridge edges so Medium bridges never become High
    let mut clusters_with_medium_bridge: HashSet<usize> = HashSet::new();
    for &(u, v) in &medium_edges {
        if dsu_high.find(u) != dsu_high.find(v) {
            clusters_with_medium_bridge.insert(dsu_all.find(u));
        }
    }

    // Materialize clusters
    let mut clusters: HashMap<usize, Vec<usize>> = HashMap::new();
    for idx in 0..active.len() {
        if !edge_reasons[idx].is_empty() {
            let root = dsu_all.find(idx);
            clusters.entry(root).or_default().push(idx);
        }
    }

    let mut groups = Vec::new();
    for (root, indices) in clusters {
        if indices.len() < 2 {
            continue;
        }
        let mut group_items: Vec<Item> = indices.iter().map(|&idx| active[idx].clone()).collect();
        group_items.sort_by(|a, b| {
            item_completeness_score(b)
                .cmp(&item_completeness_score(a))
                .then_with(|| a.date_added.cmp(&b.date_added))
                .then_with(|| a.key.cmp(&b.key))
        });

        let mut reasons_set = BTreeSet::new();
        let mut confidence = DuplicateConfidence::Medium;
        for &idx in &indices {
            for r in &edge_reasons[idx] {
                reasons_set.insert(r.clone());
            }
            if edge_conf[idx] == Some(DuplicateConfidence::High) {
                confidence = DuplicateConfidence::High;
            }
        }
        if clusters_with_medium_bridge.contains(&root) {
            confidence = DuplicateConfidence::Medium;
        }

        let mut sorted_keys: Vec<String> = group_items.iter().map(|i| i.key.clone()).collect();
        sorted_keys.sort();
        let id = format!("grp-{}", sorted_keys.join("+"));
        let recommended = compute_smart_merge_plan(&group_items);

        groups.push(DuplicateGroup {
            id,
            confidence,
            reasons: reasons_set.into_iter().collect(),
            items: group_items,
            recommended,
        });
    }

    groups.sort_by(|a, b| {
        let ca = usize::from(a.confidence == DuplicateConfidence::High);
        let cb = usize::from(b.confidence == DuplicateConfidence::High);
        cb.cmp(&ca)
            .then_with(|| b.items.len().cmp(&a.items.len()))
            .then_with(|| a.recommended.merged_input.title.cmp(&b.recommended.merged_input.title))
    });

    groups
}

/// Synthesizes the best combined record from a duplicate cluster, preserving collections, tags,
/// attachments, notes, and the richest metadata from every version.
pub fn compute_smart_merge_plan(cluster: &[Item]) -> SmartMergePlan {
    debug_assert!(!cluster.is_empty());

    let mut ranked: Vec<&Item> = cluster.iter().collect();
    ranked.sort_by(|a, b| {
        item_completeness_score(b)
            .cmp(&item_completeness_score(a))
            .then_with(|| a.date_added.cmp(&b.date_added))
            .then_with(|| a.key.cmp(&b.key))
    });

    let master = ranked[0];
    let duplicate_keys: Vec<String> = ranked
        .iter()
        .skip(1)
        .map(|i| i.key.clone())
        .collect();

    let mut field_sources = BTreeMap::new();
    let mut gains = Vec::new();

    // Consensus frequency maps for title & venue
    let mut title_counts: HashMap<String, usize> = HashMap::new();
    let mut venue_counts: HashMap<String, usize> = HashMap::new();
    for item in &ranked {
        let t = item.title.trim();
        if !t.is_empty() {
            *title_counts.entry(t.to_string()).or_insert(0) += 1;
        }
        let v = item.publication_title.trim();
        if !v.is_empty() {
            *venue_counts.entry(v.to_string()).or_insert(0) += 1;
        }
    }

    // Title: cleanest formatting (penalizing LaTeX/HTML/WoS/ALL-CAPS artifacts, preferring consensus)
    let best_title_item = ranked
        .iter()
        .max_by_key(|i| {
            let freq = title_counts.get(i.title.trim()).copied().unwrap_or(0);
            (title_quality_score(&i.title, freq), i.key == master.key)
        })
        .copied()
        .unwrap_or(master);
    let cleaned_best_title = sanitize_display_text(&best_title_item.title);
    let best_title_freq = title_counts.get(best_title_item.title.trim()).copied().unwrap_or(0);
    let master_title_freq = title_counts.get(master.title.trim()).copied().unwrap_or(0);
    field_sources.insert("title".to_string(), best_title_item.key.clone());
    if (best_title_item.key != master.key
        && title_quality_score(&best_title_item.title, best_title_freq)
            > title_quality_score(&master.title, master_title_freq)
        && cleaned_best_title != master.title.trim())
        || sanitize_display_text(&master.title) != master.title.trim()
    {
        gains.push("Cleaner title".to_string());
    }

    // Abstract: longest non-empty trimmed abstract
    let best_abs_item = ranked
        .iter()
        .filter(|i| !i.abstract_note.trim().is_empty())
        .max_by_key(|i| (i.abstract_note.trim().len(), i.key == master.key))
        .copied()
        .unwrap_or(master);
    field_sources.insert("abstractNote".to_string(), best_abs_item.key.clone());
    if master.abstract_note.trim().is_empty() && !best_abs_item.abstract_note.trim().is_empty() {
        gains.push("+Abstract".to_string());
    }

    // Publication title / venue
    let best_venue_item = ranked
        .iter()
        .filter(|i| !i.publication_title.trim().is_empty())
        .max_by_key(|i| {
            let freq = venue_counts.get(i.publication_title.trim()).copied().unwrap_or(0);
            (title_quality_score(&i.publication_title, freq), i.key == master.key)
        })
        .copied()
        .unwrap_or(master);
    let cleaned_best_venue = sanitize_display_text(&best_venue_item.publication_title);
    field_sources.insert("publicationTitle".to_string(), best_venue_item.key.clone());
    if master.publication_title.trim().is_empty() && !cleaned_best_venue.is_empty() {
        gains.push("+Venue".to_string());
    }

    // Creators: highest richness score
    let best_creators_item = ranked
        .iter()
        .max_by_key(|i| (creator_richness(&i.creators), i.key == master.key))
        .copied()
        .unwrap_or(master);
    field_sources.insert("creators".to_string(), best_creators_item.key.clone());
    if best_creators_item.key != master.key
        && creator_richness(&best_creators_item.creators) > creator_richness(&master.creators)
    {
        gains.push("+Fuller authors".to_string());
    }

    // ItemType: highest specificity
    let best_type_item = ranked
        .iter()
        .max_by_key(|i| (item_type_specificity(&i.item_type), i.key == master.key))
        .copied()
        .unwrap_or(master);
    field_sources.insert("itemType".to_string(), best_type_item.key.clone());

    // Year & Date: clean Zotero `-00` dates and prefer ISO precision
    let best_date_item = ranked
        .iter()
        .filter(|i| i.year.is_some() || !i.date.trim().is_empty())
        .max_by_key(|i| (date_quality_score(i), i.key == master.key))
        .copied()
        .unwrap_or(master);
    let cleaned_best_date = clean_date_string(&best_date_item.date);
    field_sources.insert("date".to_string(), best_date_item.key.clone());

    // DOI
    let best_doi_item = ranked
        .iter()
        .filter(|i| normalize_doi(&i.doi).is_some())
        .max_by_key(|i| (i.doi.trim().len(), i.key == master.key))
        .copied()
        .unwrap_or(master);
    field_sources.insert("doi".to_string(), best_doi_item.key.clone());
    if normalize_doi(&master.doi).is_none() && normalize_doi(&best_doi_item.doi).is_some() {
        gains.push("+DOI".to_string());
    }

    // ISBN
    let best_isbn_item = ranked
        .iter()
        .filter(|i| !i.isbn.trim().is_empty())
        .max_by_key(|i| (i.isbn.trim().len(), i.key == master.key))
        .copied()
        .unwrap_or(master);

    // URL
    let best_url_item = ranked
        .iter()
        .filter(|i| !i.url.trim().is_empty())
        .max_by_key(|i| (i.url.trim().len(), i.key == master.key))
        .copied()
        .unwrap_or(master);
    field_sources.insert("url".to_string(), best_url_item.key.clone());

    // Extended fields union (prefer longest non-empty)
    let mut merged_fields = BTreeMap::new();
    for item in &ranked {
        for (k, v) in &item.fields {
            let trimmed = v.trim();
            if trimmed.is_empty() {
                continue;
            }
            let replace = merged_fields
                .get(k)
                .map(|cur: &String| trimmed.len() > cur.len())
                .unwrap_or(true);
            if replace {
                merged_fields.insert(k.clone(), trimmed.to_string());
            }
        }
    }

    // Union collections across all copies preserving order
    let mut col_set = BTreeSet::new();
    let mut merged_collections = Vec::new();
    for item in &ranked {
        for c in &item.collections {
            if col_set.insert(c.clone()) {
                merged_collections.push(c.clone());
            }
        }
    }
    if merged_collections.len() > master.collections.len() {
        gains.push(format!(
            "+{} collection{}",
            merged_collections.len() - master.collections.len(),
            if merged_collections.len() - master.collections.len() == 1 {
                ""
            } else {
                "s"
            }
        ));
    }

    // Union tags case-insensitively, preferring mixed-case representation
    let mut tag_map: BTreeMap<String, String> = BTreeMap::new();
    for item in &ranked {
        for t in &item.tags {
            let clean = t.trim();
            if clean.is_empty() {
                continue;
            }
            let lower = clean.to_ascii_lowercase();
            let has_upper = clean.chars().any(|c| c.is_uppercase());
            match tag_map.get(&lower) {
                None => {
                    tag_map.insert(lower, clean.to_string());
                }
                Some(existing) if has_upper && !existing.chars().any(|c| c.is_uppercase()) => {
                    tag_map.insert(lower, clean.to_string());
                }
                _ => {}
            }
        }
    }
    let merged_tags: Vec<String> = tag_map.into_values().collect();
    if merged_tags.len() > master.tags.len() {
        gains.push(format!(
            "+{} tag{}",
            merged_tags.len() - master.tags.len(),
            if merged_tags.len() - master.tags.len() == 1 {
                ""
            } else {
                "s"
            }
        ));
    }

    // Count preserved child assets across all copies (deduplicated attachments by sha256 or title+size)
    let mut seen_att = BTreeSet::new();
    let mut total_attachments = 0usize;
    let mut total_notes = 0usize;
    let mut total_annotations = 0usize;
    let mut extra_pdfs = 0usize;
    let mut extra_notes = 0usize;
    let mut extra_anns = 0usize;

    for item in &ranked {
        total_notes += item.notes.len();
        total_annotations += item.annotations.len();
        if item.key != master.key {
            extra_notes += item.notes.len();
            extra_anns += item.annotations.len();
        }
        for att in &item.attachments {
            let fp = att
                .sha256
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .map(|s| format!("sha:{s}"))
                .unwrap_or_else(|| format!("t:{}:{}", att.title.trim(), att.file_size));
            if seen_att.insert(fp) {
                total_attachments += 1;
                if item.key != master.key && !att.path.trim().is_empty() {
                    extra_pdfs += 1;
                }
            }
        }
    }

    if extra_pdfs > 0 {
        gains.push(format!("+{extra_pdfs} PDF"));
    }
    if extra_notes > 0 {
        gains.push(format!("+{extra_notes} note(s)"));
    }
    if extra_anns > 0 {
        gains.push(format!("+{extra_anns} highlight(s)"));
    }

    let creators: Vec<Creator> = best_creators_item
        .creators
        .iter()
        .enumerate()
        .map(|(idx, c)| Creator {
            first_name: c.first_name.clone(),
            last_name: c.last_name.clone(),
            creator_type: c.creator_type.clone(),
            order_index: idx,
        })
        .collect();

    SmartMergePlan {
        master_key: master.key.clone(),
        duplicate_keys,
        merged_input: NewItemInput {
            key: Some(master.key.clone()),
            item_type: best_type_item.item_type.clone(),
            title: cleaned_best_title,
            abstract_note: best_abs_item.abstract_note.trim().to_string(),
            publication_title: cleaned_best_venue,
            date: cleaned_best_date,
            year: best_date_item.year.or(master.year),
            doi: best_doi_item.doi.trim().to_string(),
            isbn: best_isbn_item.isbn.trim().to_string(),
            url: best_url_item.url.trim().to_string(),
            citekey: Some(master.citekey.clone()).filter(|s| !s.is_empty()),
            citekey_pinned: master.citekey_pinned,
            creators,
            tags: merged_tags,
            collections: merged_collections,
            fields: merged_fields,
        },
        field_sources,
        gains,
        total_attachments,
        total_notes,
        total_annotations,
    }
}
