use quire_core::{
    resolver::parse_crossref_work, AiPolicy, AttachmentManager, CitekeyGenerator,
    Creator, ExportEngine, ExportFormat, ExportProfile, FieldFilterMode, ItemType, LibraryStore,
    NewItemInput, Note, PolicyEngine, PolicyScope, RenameTemplate, SearchQuery, SyncPolicy,
    ZoteroImporter,
};
use rusqlite::Connection;
use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;

fn sample_creators() -> Vec<Creator> {
    vec![Creator {
        first_name: "Ashish".to_string(),
        last_name: "Vaswani".to_string(),
        creator_type: "author".to_string(),
        order_index: 0,
    }]
}

#[test]
fn citekey_generation_handles_collisions_stopwords_and_pins() {
    let store = LibraryStore::open_in_memory().unwrap();
    let item1 = store
        .create_item(NewItemInput {
            key: None,
            item_type: ItemType::ConferencePaper,
            title: "Attention Is All You Need".to_string(),
            abstract_note: "Transformer architecture".to_string(),
            publication_title: "NeurIPS".to_string(),
            date: "2017-06-12".to_string(),
            year: Some(2017),
            doi: "10.5555/3295222.3295349".to_string(),
            isbn: String::new(),
            url: "https://arxiv.org/abs/1706.03762".to_string(),
            citekey: None,
            citekey_pinned: false,
            creators: sample_creators(),
            tags: vec!["transformers".to_string()],
            collections: vec![],
            fields: BTreeMap::new(),
        })
        .unwrap();

    assert_eq!(item1.citekey, "vaswani2017attention");

    let item2 = store
        .create_item(NewItemInput {
            key: None,
            item_type: ItemType::ConferencePaper,
            title: "Attention Variants in Practice".to_string(),
            abstract_note: String::new(),
            publication_title: "ICLR".to_string(),
            date: "2017".to_string(),
            year: Some(2017),
            doi: String::new(),
            isbn: String::new(),
            url: String::new(),
            citekey: None,
            citekey_pinned: false,
            creators: sample_creators(),
            tags: vec![],
            collections: vec![],
            fields: BTreeMap::new(),
        })
        .unwrap();

    assert_eq!(item2.citekey, "vaswani2017attentiona");

    // Pinned citekey stays untouched even if title/author changes
    let mut existing = HashSet::new();
    existing.insert("vaswani2017attention".to_string());
    let mut pinned = item1.clone();
    pinned.citekey = "custom_pinned_key".to_string();
    pinned.citekey_pinned = true;
    assert_eq!(
        CitekeyGenerator::default().generate_for_item(&pinned, &existing),
        "custom_pinned_key"
    );
}

#[test]
fn policy_engine_enforces_most_restrictive_precedence() {
    let store = LibraryStore::open_in_memory().unwrap();
    let col_cloud = store
        .upsert_collection(
            Some("COL1"),
            "Reading List",
            None,
            SyncPolicy::Cloud,
            AiPolicy::Cloud,
        )
        .unwrap();
    let col_private = store
        .upsert_collection(
            Some("COL2"),
            "Confidential Grants",
            None,
            SyncPolicy::LocalOnly,
            AiPolicy::LocalOllama,
        )
        .unwrap();

    let item = store
        .create_item(NewItemInput {
            key: Some("ITEM0001".to_string()),
            item_type: ItemType::Report,
            title: "Private Draft".to_string(),
            abstract_note: String::new(),
            publication_title: String::new(),
            date: "2026".to_string(),
            year: Some(2026),
            doi: String::new(),
            isbn: String::new(),
            url: String::new(),
            citekey: None,
            citekey_pinned: false,
            creators: sample_creators(),
            tags: vec![],
            collections: vec![col_cloud.key.clone(), col_private.key.clone()],
            fields: BTreeMap::new(),
        })
        .unwrap();

    let effective = store.resolve_item_policy(&item.key).unwrap();
    assert_eq!(effective.sync_policy, SyncPolicy::LocalOnly);
    assert_eq!(effective.ai_policy, AiPolicy::LocalOllama);

    // LocalOnly items must NOT appear in cloud dirty sync snapshot
    let dirty = store.get_dirty_changes().unwrap();
    assert!(dirty.dirty_items.iter().all(|i| i.key != "ITEM0001"));

    // Item-level Disabled overrides collection LocalOllama
    store
        .set_item_policy(
            &item.key,
            PolicyScope {
                sync_policy: SyncPolicy::LocalOnly,
                ai_policy: AiPolicy::Disabled,
            },
        )
        .unwrap();
    let resolved = PolicyEngine::resolve(
        Some(PolicyScope {
            sync_policy: SyncPolicy::Cloud,
            ai_policy: AiPolicy::Disabled,
        }),
        &[col_private],
    );
    assert_eq!(resolved.sync_policy, SyncPolicy::LocalOnly);
    assert_eq!(resolved.ai_policy, AiPolicy::Disabled);
}

#[test]
fn export_engine_strips_fields_skips_private_tags_and_renders_all_formats() {
    let store = LibraryStore::open_in_memory().unwrap();
    let public_item = store
        .create_item(NewItemInput {
            key: Some("PUB00001".to_string()),
            item_type: ItemType::JournalArticle,
            title: "Scaling Laws for Neural Models".to_string(),
            abstract_note: "Detailed abstract text".to_string(),
            publication_title: "Nature".to_string(),
            date: "2024".to_string(),
            year: Some(2024),
            doi: "10.1038/test".to_string(),
            isbn: String::new(),
            url: "https://example.org/paper".to_string(),
            citekey: Some("kaplan2024scaling".to_string()),
            citekey_pinned: true,
            creators: vec![Creator {
                first_name: "Jared".to_string(),
                last_name: "Kaplan".to_string(),
                creator_type: "author".to_string(),
                order_index: 0,
            }],
            tags: vec!["ml".to_string(), "_private".to_string()],
            collections: vec![],
            fields: BTreeMap::from([("pages".to_string(), "1-12".to_string())]),
        })
        .unwrap();

    store
        .add_note(&Note {
            key: "NOTE1".to_string(),
            item_key: Some(public_item.key.clone()),
            title: "Critique".to_string(),
            content: "Secret internal critique".to_string(),
            date_modified: "2026-01-01T00:00:00Z".to_string(),
        })
        .unwrap();

    let private_item = store
        .create_item(NewItemInput {
            key: Some("PRIV0001".to_string()),
            item_type: ItemType::Document,
            title: "Unpublished Internal Memo".to_string(),
            abstract_note: String::new(),
            publication_title: String::new(),
            date: "2026".to_string(),
            year: Some(2026),
            doi: String::new(),
            isbn: String::new(),
            url: String::new(),
            citekey: None,
            citekey_pinned: false,
            creators: sample_creators(),
            tags: vec!["_private".to_string()],
            collections: vec![],
            fields: BTreeMap::new(),
        })
        .unwrap();

    let items = store.list_items().unwrap();

    let clean_bib_profile = ExportProfile {
        id: "clean".to_string(),
        name: "Clean".to_string(),
        format: ExportFormat::Bibtex,
        field_filter_mode: FieldFilterMode::ExcludeListed,
        field_list: vec![],
        excluded_tags: vec!["_private".to_string()],
        skip_items_with_excluded_tags: true,
        include_notes: false,
        include_annotations: false,
        include_file_paths: false,
        include_urls: false,
        include_abstract: false,
    };

    let res = ExportEngine::export_items(&items, &clean_bib_profile);
    // Both items have _private tag, so skip_items_with_excluded_tags skips both
    assert_eq!(res.included_count, 0);
    assert_eq!(res.excluded_count, 2);

    // Now test stripping only tags/fields on public_item while skipping private_item
    let mut mixed_profile = clean_bib_profile.clone();
    mixed_profile.skip_items_with_excluded_tags = false;
    let public_only = vec![store.get_item(&public_item.key).unwrap().unwrap()];
    let res2 = ExportEngine::export_items(&public_only, &mixed_profile);
    assert_eq!(res2.included_count, 1);
    assert!(res2.output.contains("@article{kaplan2024scaling,"));
    assert!(!res2.output.contains("Detailed abstract text"));
    assert!(!res2.output.contains("https://example.org/paper"));
    assert!(!res2.output.contains("Secret internal critique"));
    assert!(!res2.output.contains("_private"));
    assert!(res2.output.contains("keywords = {ml}"));

    // Obsidian Markdown includes notes & annotations
    let md_profile = ExportProfile {
        id: "md".to_string(),
        name: "Obsidian".to_string(),
        format: ExportFormat::ObsidianMarkdown,
        field_filter_mode: FieldFilterMode::ExcludeListed,
        field_list: vec![],
        excluded_tags: vec!["_private".to_string()],
        skip_items_with_excluded_tags: false,
        include_notes: true,
        include_annotations: true,
        include_file_paths: true,
        include_urls: true,
        include_abstract: true,
    };
    let res_md = ExportEngine::export_items(&public_only, &md_profile);
    assert!(res_md.output.contains("citekey: kaplan2024scaling"));
    assert!(res_md.output.contains("Secret internal critique"));
    assert_ne!(private_item.key, public_item.key);

    // CSL JSON & RIS
    let mut csl_profile = md_profile.clone();
    csl_profile.format = ExportFormat::CslJson;
    assert!(ExportEngine::export_items(&public_only, &csl_profile)
        .output
        .contains("article-journal"));

    let mut ris_profile = md_profile;
    ris_profile.format = ExportFormat::Ris;
    assert!(ExportEngine::export_items(&public_only, &ris_profile)
        .output
        .contains("TY  - JOUR"));
}

#[test]
fn hybrid_fts5_and_semantic_search_works() {
    let store = LibraryStore::open_in_memory().unwrap();
    let a = store
        .create_item(NewItemInput {
            key: None,
            item_type: ItemType::JournalArticle,
            title: "Graph Neural Networks for Molecular Docking".to_string(),
            abstract_note: "Predicting binding affinity with equivariant layers.".to_string(),
            publication_title: "JCIM".to_string(),
            date: "2025".to_string(),
            year: Some(2025),
            doi: String::new(),
            isbn: String::new(),
            url: String::new(),
            citekey: None,
            citekey_pinned: false,
            creators: sample_creators(),
            tags: vec!["chemistry".to_string()],
            collections: vec![],
            fields: BTreeMap::new(),
        })
        .unwrap();

    store
        .set_fulltext(&a.key, "Protein ligand scoring function and RMSD validation.", 12)
        .unwrap();
    store
        .set_embedding(&a.key, "local-embed", &[0.9, 0.1, 0.0])
        .unwrap();

    let hits = store
        .search(&SearchQuery {
            text: "RMSD protein".to_string(),
            collection_key: None,
            tag: None,
            query_embedding: Some(vec![0.88, 0.12, 0.0]),
            limit: 10,
        })
        .unwrap();

    assert_eq!(hits.len(), 1);
    assert!(hits[0].keyword_score > 0.0);
    assert!(hits[0].semantic_score > 0.99);
}

#[test]
fn smart_rename_and_crossref_parser_work() {
    let store = LibraryStore::open_in_memory().unwrap();
    let item = store
        .create_item(NewItemInput {
            key: None,
            item_type: ItemType::JournalArticle,
            title: "The Alignment Problem in Practice".to_string(),
            abstract_note: String::new(),
            publication_title: String::new(),
            date: "2025".to_string(),
            year: Some(2025),
            doi: String::new(),
            isbn: String::new(),
            url: String::new(),
            citekey: None,
            citekey_pinned: false,
            creators: vec![Creator {
                first_name: "Brian".to_string(),
                last_name: "Christian".to_string(),
                creator_type: "author".to_string(),
                order_index: 0,
            }],
            tags: vec![],
            collections: vec![],
            fields: BTreeMap::new(),
        })
        .unwrap();

    let name = AttachmentManager::format_filename(&item, &RenameTemplate::default(), "pdf");
    assert_eq!(name, "Christian_2025_alignment.pdf");

    let crossref = serde_json::json!({
        "message": {
            "DOI": "10.1000/xyz",
            "title": ["Deep Residual Learning"],
            "container-title": ["CVPR"],
            "type": "proceedings-article",
            "published": { "date-parts": [[2016]] },
            "author": [{ "given": "Kaiming", "family": "He" }],
            "page": "770-778"
        }
    });
    let parsed = parse_crossref_work(&crossref).unwrap();
    assert_eq!(parsed.title, "Deep Residual Learning");
    assert_eq!(parsed.year, Some(2016));
    assert_eq!(parsed.item_type, ItemType::ConferencePaper);
    assert_eq!(parsed.fields.get("pages").map(String::as_str), Some("770-778"));
}

#[test]
fn zotero_importer_reads_synthetic_zotero_10_v131_database() {
    let tmp = tempfile::tempdir().unwrap();
    let zdb_path = tmp.path().join("zotero.sqlite");
    let zconn = Connection::open(&zdb_path).unwrap();

    zconn
        .execute_batch(
            r#"
            CREATE TABLE itemTypesCombined (itemTypeID INT PRIMARY KEY, typeName TEXT NOT NULL, display INT DEFAULT 1, custom INT NOT NULL);
            CREATE TABLE fieldsCombined (fieldID INT PRIMARY KEY, fieldName TEXT NOT NULL, label TEXT, fieldFormatID INT, custom INT NOT NULL);
            CREATE TABLE creatorTypes (creatorTypeID INTEGER PRIMARY KEY, creatorType TEXT);
            CREATE TABLE items (itemID INTEGER PRIMARY KEY, itemTypeID INT NOT NULL, dateAdded TEXT NOT NULL, dateModified TEXT NOT NULL, key TEXT NOT NULL);
            CREATE TABLE deletedItems (itemID INTEGER PRIMARY KEY);
            CREATE TABLE itemDataValues (valueID INTEGER PRIMARY KEY, value UNIQUE);
            CREATE TABLE itemData (itemID INT, fieldID INT, valueID INT, PRIMARY KEY (itemID, fieldID));
            CREATE TABLE creators (creatorID INTEGER PRIMARY KEY, firstName TEXT, lastName TEXT, fieldMode INT);
            CREATE TABLE itemCreators (itemID INT, creatorID INT, creatorTypeID INT, orderIndex INT);
            CREATE TABLE collections (collectionID INTEGER PRIMARY KEY, collectionName TEXT NOT NULL, parentCollectionID INT, key TEXT NOT NULL);
            CREATE TABLE collectionItems (collectionID INT, itemID INT);
            CREATE TABLE tags (tagID INTEGER PRIMARY KEY, name TEXT NOT NULL);
            CREATE TABLE itemTags (itemID INT, tagID INT, type INT);
            CREATE TABLE itemNotes (itemID INTEGER PRIMARY KEY, parentItemID INT, note TEXT, title TEXT);
            CREATE TABLE itemAttachments (itemID INTEGER PRIMARY KEY, parentItemID INT, linkMode INT, contentType TEXT, path TEXT, storageModTime INT, storageHash TEXT);
            CREATE TABLE itemAnnotations (itemID INTEGER PRIMARY KEY, parentItemID INT NOT NULL, type INTEGER NOT NULL, authorName TEXT, text TEXT, comment TEXT, color TEXT, pageLabel TEXT, sortIndex TEXT NOT NULL, position TEXT NOT NULL);

            INSERT INTO itemTypesCombined VALUES (1, 'journalArticle', 1, 0), (2, 'note', 0, 0), (3, 'attachment', 0, 0), (4, 'annotation', 0, 0);
            INSERT INTO fieldsCombined VALUES (1, 'title', 'Title', NULL, 0), (2, 'date', 'Date', NULL, 0), (3, 'DOI', 'DOI', NULL, 0);
            INSERT INTO creatorTypes VALUES (1, 'author');
            INSERT INTO collections VALUES (10, 'ML Papers', NULL, 'COLML001');
            INSERT INTO items VALUES
              (100, 1, '2026-01-01', '2026-01-02', 'ITEMZ001'),
              (101, 2, '2026-01-01', '2026-01-02', 'NOTEZ001'),
              (102, 3, '2026-01-01', '2026-01-02', 'ATTZ0001'),
              (103, 4, '2026-01-01', '2026-01-02', 'ANNZ0001');
            INSERT INTO itemDataValues VALUES (1, 'Foundations of Quire'), (2, '2026-05-01'), (3, '10.1234/quire');
            INSERT INTO itemData VALUES (100, 1, 1), (100, 2, 2), (100, 3, 3);
            INSERT INTO creators VALUES (1, 'Ada', 'Lovelace', 0);
            INSERT INTO itemCreators VALUES (100, 1, 1, 0);
            INSERT INTO collectionItems VALUES (10, 100);
            INSERT INTO tags VALUES (1, 'classic');
            INSERT INTO itemTags VALUES (100, 1, 0);
            INSERT INTO itemNotes VALUES (101, 100, 'Key insight', 'Summary');
            INSERT INTO itemAttachments VALUES (102, 100, 0, 'application/pdf', 'storage:paper.pdf', 1700000000, 'abc123');
            INSERT INTO itemAnnotations VALUES (103, 102, 1, 'Ada', 'Important quote', 'Check proof', '#ffd400', '3', '00003|00001', '{"pageIndex":2}');
            "#,
        )
        .unwrap();

    let att_src_dir = tmp.path().join("storage").join("ATTZ0001");
    std::fs::create_dir_all(&att_src_dir).unwrap();
    std::fs::write(att_src_dir.join("paper.pdf"), b"%PDF-1.4 fake").unwrap();

    let quire_storage = tempfile::tempdir().unwrap();
    let mgr = AttachmentManager::new(quire_storage.path());
    let store = LibraryStore::open_in_memory().unwrap();

    let summary = ZoteroImporter::import_from_zotero_dir(tmp.path(), &store, Some(&mgr)).unwrap();
    assert_eq!(summary.collections_imported, 1);
    assert_eq!(summary.items_imported, 1);
    assert_eq!(summary.notes_imported, 1);
    assert_eq!(summary.attachments_imported, 1);
    assert_eq!(summary.annotations_imported, 1);
    assert_eq!(summary.files_copied, 1);

    let imported = store.get_item("ITEMZ001").unwrap().unwrap();
    assert_eq!(imported.citekey, "lovelace2026foundations");
    assert_eq!(imported.annotations.len(), 1);
    assert_eq!(imported.annotations[0].text, "Important quote");

    // Re-running import is idempotent
    let summary2 = ZoteroImporter::import_from_zotero_dir(tmp.path(), &store, Some(&mgr)).unwrap();
    assert_eq!(summary2.items_imported, 0);
    assert_eq!(summary2.items_skipped, 1);
}

#[test]
fn non_destructive_smoke_import_real_user_zotero_snapshot_if_present() {
    let Some(home) = std::env::var_os("HOME") else {
        return;
    };
    let zotero_dir = PathBuf::from(home).join("Zotero");
    if !zotero_dir.join("zotero.sqlite").exists() {
        return;
    }
    let store = LibraryStore::open_in_memory().unwrap();
    let summary = ZoteroImporter::import_from_zotero_dir(&zotero_dir, &store, None).unwrap();
    assert!(summary.items_imported > 0);
    assert!(summary.collections_imported > 0);
}

#[test]
fn resolve_identifier_normalization_and_arxiv_atom_parsing() {
    use quire_core::resolver::{normalize_arxiv_id, parse_arxiv_atom};

    assert_eq!(
        normalize_arxiv_id("https://arxiv.org/abs/2401.12345v2").as_deref(),
        Some("2401.12345v2")
    );
    assert_eq!(
        normalize_arxiv_id("https://arxiv.org/pdf/2401.12345.pdf").as_deref(),
        Some("2401.12345")
    );
    assert_eq!(
        normalize_arxiv_id("arXiv:2606.01277").as_deref(),
        Some("2606.01277")
    );
    assert_eq!(
        normalize_arxiv_id("2606.01277").as_deref(),
        Some("2606.01277")
    );
    assert_eq!(normalize_arxiv_id("10.1038/s41586-021-03819-2"), None);

    let atom_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom" xmlns:arxiv="http://arxiv.org/schemas/atom">
  <title>ArXiv Query: search_query=&amp;id_list=2401.12345</title>
  <entry>
    <id>http://arxiv.org/abs/2401.12345v1</id>
    <published>2024-01-22T18:00:00Z</published>
    <title>Event-Aware   Multimodal
      Sensor Fusion</title>
    <summary>A detailed abstract &amp; proof of concept.</summary>
    <author><name>Ada Lovelace</name></author>
    <author><name>Grace Hopper</name></author>
  </entry>
</feed>"#;

    let parsed = parse_arxiv_atom(atom_xml).unwrap();
    assert_eq!(parsed.item_type, ItemType::Preprint);
    assert_eq!(parsed.title, "Event-Aware Multimodal Sensor Fusion");
    assert_eq!(parsed.abstract_note, "A detailed abstract & proof of concept.");
    assert_eq!(parsed.year, Some(2024));
    assert_eq!(parsed.doi, "10.48550/arXiv.2401.12345");
    assert_eq!(parsed.creators.len(), 2);
    assert_eq!(parsed.creators[0].last_name, "Lovelace");
    assert_eq!(parsed.creators[1].first_name, "Grace");
}

#[test]
fn settings_and_annotation_deletion_roundtrip() {
    use quire_core::{Annotation, Attachment};
    let store = LibraryStore::open_in_memory().unwrap();
    assert_eq!(store.get_setting("preferred_port").unwrap(), None);
    store.set_setting("preferred_port", "23119").unwrap();
    assert_eq!(
        store.get_setting("preferred_port").unwrap().as_deref(),
        Some("23119")
    );

    let item = store
        .create_item(NewItemInput {
            key: Some("ANNITEM1".to_string()),
            item_type: ItemType::JournalArticle,
            title: "Highlightable Paper".to_string(),
            abstract_note: String::new(),
            publication_title: String::new(),
            date: "2026".to_string(),
            year: Some(2026),
            doi: String::new(),
            isbn: String::new(),
            url: String::new(),
            citekey: None,
            citekey_pinned: false,
            creators: sample_creators(),
            tags: vec![],
            collections: vec![],
            fields: BTreeMap::new(),
        })
        .unwrap();

    store
        .add_attachment(&Attachment {
            key: "ATTANN01".to_string(),
            item_key: item.key.clone(),
            title: "Paper.pdf".to_string(),
            path: String::new(),
            content_type: "application/pdf".to_string(),
            sha256: None,
            md5: None,
            file_size: 0,
            mtime: 0,
            sync_state: "local".to_string(),
            storage_mode: "virtual".to_string(),
        })
        .unwrap();

    store
        .add_annotation(&Annotation {
            key: "ANN00001".to_string(),
            attachment_key: "ATTANN01".to_string(),
            annotation_type: "highlight".to_string(),
            author_name: "Quire".to_string(),
            text: "Selected phrase".to_string(),
            comment: "Check claim".to_string(),
            color: "#ffd400".to_string(),
            page_label: "2".to_string(),
            sort_index: "00002|00001".to_string(),
            position_json: r#"{"pageIndex":1,"rects":[[0.1,0.2,0.4,0.22]]}"#.to_string(),
        })
        .unwrap();

    assert_eq!(store.get_item(&item.key).unwrap().unwrap().annotations.len(), 1);
    assert!(store.delete_annotation("ANN00001").unwrap());
    assert!(!store.delete_annotation("ANN00001").unwrap());
    assert_eq!(store.get_item(&item.key).unwrap().unwrap().annotations.len(), 0);

    // Global Privacy & AI access policy propagates to resolve_item_policy
    use quire_core::{AiPolicy, PolicyScope, SyncPolicy};
    let initial = store.get_global_policy().unwrap();
    assert_eq!(initial.sync_policy, SyncPolicy::Cloud);
    assert_eq!(initial.ai_policy, AiPolicy::Cloud);

    let private_scope = PolicyScope {
        sync_policy: SyncPolicy::LocalOnly,
        ai_policy: AiPolicy::LocalOllama,
    };
    store.set_global_policy(private_scope).unwrap();
    assert_eq!(store.get_global_policy().unwrap(), private_scope);
    assert_eq!(store.resolve_item_policy(&item.key).unwrap(), private_scope);

    let strict_scope = PolicyScope {
        sync_policy: SyncPolicy::LocalOnly,
        ai_policy: AiPolicy::Disabled,
    };
    store.set_global_policy(strict_scope).unwrap();
    assert_eq!(store.resolve_item_policy(&item.key).unwrap(), strict_scope);
}

#[test]
fn duplicate_detection_and_smart_merge_combine_best_features() {
    use quire_core::{find_duplicate_groups, Annotation, Attachment, Creator, DuplicateConfidence, Note};

    let store = LibraryStore::open_in_memory().unwrap();
    let col_ieee = store
        .upsert_collection(
            Some("COL_IEEE"),
            "IEEE",
            None,
            SyncPolicy::Cloud,
            AiPolicy::Cloud,
        )
        .unwrap();
    let col_wos = store
        .upsert_collection(
            Some("COL_WOS"),
            "WOS",
            None,
            SyncPolicy::Cloud,
            AiPolicy::Cloud,
        )
        .unwrap();

    // Copy A: has ALL-CAPS title, no abstract, initials only, in IEEE, has a PDF attachment
    let item_a = store
        .create_item(NewItemInput {
            key: Some("DUPA0001".to_string()),
            item_type: ItemType::JournalArticle,
            title: "MULTIMODAL SENSOR FUSION FOR AUTONOMOUS DRIVING".to_string(),
            abstract_note: String::new(),
            publication_title: "IEEE Access".to_string(),
            date: "2025".to_string(),
            year: Some(2025),
            doi: "10.1109/FUSION.2025.1001".to_string(),
            isbn: String::new(),
            url: String::new(),
            citekey: None,
            citekey_pinned: false,
            creators: vec![Creator {
                first_name: "A.".to_string(),
                last_name: "Lovelace".to_string(),
                creator_type: "author".to_string(),
                order_index: 0,
            }],
            tags: vec!["fusion".to_string()],
            collections: vec![col_ieee.key.clone()],
            fields: BTreeMap::new(),
        })
        .unwrap();

    store
        .add_attachment(&Attachment {
            key: "ATTA_DUP".to_string(),
            item_key: item_a.key.clone(),
            title: "paper.pdf".to_string(),
            path: "/tmp/paper.pdf".to_string(),
            content_type: "application/pdf".to_string(),
            sha256: Some("deadbeef".to_string()),
            md5: None,
            file_size: 4200,
            mtime: 0,
            sync_state: "local".to_string(),
            storage_mode: "managed".to_string(),
        })
        .unwrap();

    // Copy B: mixed-case title, full abstract, full first name, in WOS, has a note and a highlight on identical PDF
    let item_b = store
        .create_item(NewItemInput {
            key: Some("DUPB0002".to_string()),
            item_type: ItemType::JournalArticle,
            title: "Multimodal Sensor Fusion for Autonomous Driving".to_string(),
            abstract_note: "We propose an evidential fusion framework that improves robustness in rain and fog."
                .to_string(),
            publication_title: "IEEE Access".to_string(),
            date: "2025".to_string(),
            year: Some(2025),
            doi: "https://doi.org/10.1109/fusion.2025.1001".to_string(),
            isbn: String::new(),
            url: "https://ieeexplore.ieee.org/document/1001".to_string(),
            citekey: None,
            citekey_pinned: false,
            creators: vec![Creator {
                first_name: "Ada".to_string(),
                last_name: "Lovelace".to_string(),
                creator_type: "author".to_string(),
                order_index: 0,
            }],
            tags: vec!["Fusion".to_string(), "autonomy".to_string()],
            collections: vec![col_wos.key.clone()],
            fields: BTreeMap::new(),
        })
        .unwrap();

    store
        .add_note(&Note {
            key: "NOTE_DUPB".to_string(),
            item_key: Some(item_b.key.clone()),
            title: "Key Equation".to_string(),
            content: "Check section 3.2 fusion weight.".to_string(),
            date_modified: "2025-05-01T00:00:00Z".to_string(),
        })
        .unwrap();

    store
        .add_attachment(&Attachment {
            key: "ATTB_DUP".to_string(),
            item_key: item_b.key.clone(),
            title: "paper.pdf".to_string(),
            path: "/tmp/paper.pdf".to_string(),
            content_type: "application/pdf".to_string(),
            sha256: Some("deadbeef".to_string()),
            md5: None,
            file_size: 4200,
            mtime: 0,
            sync_state: "local".to_string(),
            storage_mode: "managed".to_string(),
        })
        .unwrap();

    store
        .add_annotation(&Annotation {
            key: "ANN_DUPB".to_string(),
            attachment_key: "ATTB_DUP".to_string(),
            annotation_type: "highlight".to_string(),
            author_name: "Quire".to_string(),
            text: "evidential fusion".to_string(),
            comment: "Strong baseline".to_string(),
            color: "#ffd400".to_string(),
            page_label: "1".to_string(),
            sort_index: "00001|00001".to_string(),
            position_json: "{}".to_string(),
        })
        .unwrap();

    let items = store.list_items().unwrap();
    let groups = find_duplicate_groups(&items);
    assert_eq!(groups.len(), 1);
    let grp = &groups[0];
    assert_eq!(grp.confidence, DuplicateConfidence::High);
    assert!(grp.reasons.contains(&"doi".to_string()));

    let plan = &grp.recommended;
    assert_eq!(
        plan.merged_input.title,
        "Multimodal Sensor Fusion for Autonomous Driving"
    );
    assert!(plan.merged_input.abstract_note.contains("evidential fusion"));
    assert_eq!(plan.merged_input.creators[0].first_name, "Ada");
    assert_eq!(plan.merged_input.collections.len(), 2);
    assert_eq!(plan.merged_input.tags.len(), 2);

    // Execute atomic merge
    let merged = store
        .merge_duplicate_group(
            &plan.master_key,
            &plan.duplicate_keys,
            plan.merged_input.clone(),
        )
        .unwrap();

    assert_eq!(merged.collections.len(), 2);
    assert_eq!(merged.notes.len(), 1);
    // Identical sha256 attachments deduplicated to 1 while preserving annotation!
    assert_eq!(merged.attachments.len(), 1);
    assert_eq!(merged.annotations.len(), 1);

    // No active duplicates remain
    let remaining = store.list_items().unwrap();
    assert_eq!(remaining.len(), 1);
    assert!(find_duplicate_groups(&remaining).is_empty());
}

#[test]
fn bidirectional_zotero_sqlite_sync_pushes_new_updates_and_trashes_with_backup() {
    use quire_core::{get_zotero_sync_status, pull_from_zotero, push_to_zotero_sqlite};

    let tmp = tempfile::tempdir().unwrap();
    let zdb_path = tmp.path().join("zotero.sqlite");
    let zconn = Connection::open(&zdb_path).unwrap();

    zconn
        .execute_batch(
            r#"
            CREATE TABLE libraries (libraryID INTEGER PRIMARY KEY, type TEXT, editable INT, filesEditable INT, version INT, storageVersion INT, lastSync INT);
            INSERT INTO libraries VALUES (1, 'user', 1, 1, 0, 0, 0);
            CREATE TABLE itemTypesCombined (itemTypeID INT PRIMARY KEY, typeName TEXT NOT NULL, display INT DEFAULT 1, custom INT NOT NULL);
            CREATE TABLE fieldsCombined (fieldID INT PRIMARY KEY, fieldName TEXT NOT NULL, label TEXT, fieldFormatID INT, custom INT NOT NULL);
            CREATE TABLE creatorTypes (creatorTypeID INTEGER PRIMARY KEY, creatorType TEXT);
            CREATE TABLE items (itemID INTEGER PRIMARY KEY, itemTypeID INT NOT NULL, dateAdded TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, dateModified TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, clientDateModified TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, libraryID INT NOT NULL DEFAULT 1, key TEXT NOT NULL, version INT NOT NULL DEFAULT 0, synced INT NOT NULL DEFAULT 0, clientVersion INT NOT NULL DEFAULT 0, UNIQUE (libraryID, key));
            CREATE TABLE deletedItems (itemID INTEGER PRIMARY KEY, dateDeleted TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
            CREATE TABLE itemDataValues (valueID INTEGER PRIMARY KEY, value UNIQUE, valueNormalized TEXT);
            CREATE TABLE itemData (itemID INT, fieldID INT, valueID INT, PRIMARY KEY (itemID, fieldID));
            CREATE TABLE creators (creatorID INTEGER PRIMARY KEY, firstName TEXT, lastName TEXT, fieldMode INT, UNIQUE (lastName, firstName, fieldMode));
            CREATE TABLE itemCreators (itemID INT, creatorID INT, creatorTypeID INT, orderIndex INT, PRIMARY KEY (itemID, creatorID, creatorTypeID, orderIndex));
            CREATE TABLE collections (collectionID INTEGER PRIMARY KEY, collectionName TEXT NOT NULL, parentCollectionID INT, clientDateModified TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, libraryID INT NOT NULL DEFAULT 1, key TEXT NOT NULL, version INT NOT NULL DEFAULT 0, synced INT NOT NULL DEFAULT 0, clientVersion INT NOT NULL DEFAULT 0, UNIQUE (libraryID, key));
            CREATE TABLE collectionItems (collectionID INT, itemID INT, orderIndex INT NOT NULL DEFAULT 0, PRIMARY KEY (collectionID, itemID));
            CREATE TABLE tags (tagID INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE);
            CREATE TABLE itemTags (itemID INT, tagID INT, type INT NOT NULL DEFAULT 0, PRIMARY KEY (itemID, tagID));
            CREATE TABLE itemNotes (itemID INTEGER PRIMARY KEY, parentItemID INT, note TEXT, title TEXT);
            CREATE TABLE itemAttachments (itemID INTEGER PRIMARY KEY, parentItemID INT, linkMode INT, contentType TEXT, path TEXT, storageModTime INT, storageHash TEXT);
            CREATE TABLE itemAnnotations (itemID INTEGER PRIMARY KEY, parentItemID INT NOT NULL, type INTEGER NOT NULL, authorName TEXT, text TEXT, comment TEXT, color TEXT, pageLabel TEXT, sortIndex TEXT NOT NULL, position TEXT NOT NULL);

            INSERT INTO itemTypesCombined VALUES (1, 'journalArticle', 1, 0), (2, 'note', 0, 0), (3, 'attachment', 0, 0), (4, 'annotation', 0, 0);
            INSERT INTO fieldsCombined VALUES (1, 'title', 'Title', NULL, 0), (2, 'abstractNote', 'Abstract', NULL, 0), (3, 'DOI', 'DOI', NULL, 0), (4, 'date', 'Date', NULL, 0), (5, 'publicationTitle', 'Publication', NULL, 0);
            INSERT INTO creatorTypes VALUES (1, 'author');
            INSERT INTO collections (collectionID, collectionName, parentCollectionID, key) VALUES (10, 'SLR', NULL, 'COL_SLR');
            INSERT INTO items (itemID, itemTypeID, key) VALUES (100, 1, 'ZITEM1'), (101, 1, 'ZITEM2');
            INSERT INTO itemDataValues (valueID, value) VALUES (1, 'Existing Paper'), (2, 'Duplicate Paper'), (3, '10.1000/dup');
            INSERT INTO itemData VALUES (100, 1, 1), (101, 1, 2), (101, 3, 3);
            INSERT INTO collectionItems (collectionID, itemID) VALUES (10, 100);
            "#,
        )
        .unwrap();
    drop(zconn);

    let store = LibraryStore::open_in_memory().unwrap();
    let (pulled_new, _, _, _) = pull_from_zotero(tmp.path(), &store, None).unwrap();
    assert_eq!(pulled_new, 2);

    // Trash ZITEM2 in Quire (as after duplicate merge) and add a brand-new Quire paper + abstract on ZITEM1
    store.delete_item("ZITEM2").unwrap();
    let z1 = store.get_item("ZITEM1").unwrap().unwrap();
    store
        .update_item(
            "ZITEM1",
            NewItemInput {
                key: Some("ZITEM1".to_string()),
                item_type: z1.item_type,
                title: z1.title,
                abstract_note: "Enriched abstract added inside Quire".to_string(),
                publication_title: "Nature".to_string(),
                date: "2026".to_string(),
                year: Some(2026),
                doi: "10.1038/enriched".to_string(),
                isbn: String::new(),
                url: String::new(),
                citekey: None,
                citekey_pinned: false,
                creators: vec![],
                tags: vec!["verified".to_string()],
                collections: z1.collections,
                fields: BTreeMap::new(),
            },
        )
        .unwrap();

    store
        .create_item(NewItemInput {
            key: Some("QNEW0001".to_string()),
            item_type: ItemType::JournalArticle,
            title: "Brand New Quire Paper".to_string(),
            abstract_note: "Discovered via Quire DOI lookup".to_string(),
            publication_title: "IEEE TPAMI".to_string(),
            date: "2026".to_string(),
            year: Some(2026),
            doi: "10.1109/tpami.2026.99".to_string(),
            isbn: String::new(),
            url: String::new(),
            citekey: None,
            citekey_pinned: false,
            creators: sample_creators(),
            tags: vec![],
            collections: vec!["COL_SLR".to_string()],
            fields: BTreeMap::new(),
        })
        .unwrap();

    let status = get_zotero_sync_status(tmp.path(), &store).unwrap();
    assert_eq!(status.new_in_quire, 1);
    assert_eq!(status.trashed_in_quire, 1);

    let summary = push_to_zotero_sqlite(tmp.path(), &store).unwrap();
    assert!(summary.backup_path.is_some());
    assert!(PathBuf::from(summary.backup_path.as_ref().unwrap()).exists());
    assert_eq!(summary.pushed_new, 1);
    assert_eq!(summary.pushed_updated, 1);
    assert_eq!(summary.pushed_trashed, 1);

    // Pull again -> ZITEM2 must NOT resurrect, and counts match cleanly
    let (pulled_again, _, _, _) = pull_from_zotero(tmp.path(), &store, None).unwrap();
    assert_eq!(pulled_again, 0);
    assert_eq!(store.list_items().unwrap().len(), 2);
}

#[test]
fn dedupe_sanitizes_latex_titles_and_blocks_false_positive_merges() {
    use quire_core::{clean_date_string, find_duplicate_groups, sanitize_display_text, Creator, DuplicateConfidence};

    assert_eq!(
        sanitize_display_text(
            r#"$\text{Co-D}^{2}$: Collaborative Detection and De-Ghosting"#
        ),
        "Co-D2: Collaborative Detection and De-Ghosting"
    );
    assert_eq!(clean_date_string("2026-10-00 2026 OCT"), "2026-10");
    assert_eq!(clean_date_string("2026-00-00 2026"), "2026");
    assert_eq!(clean_date_string("2026-11-14 2026 NOV 14"), "2026-11-14");

    let store = LibraryStore::open_in_memory().unwrap();
    let mk_item = |key: &str, title: &str, doi: &str, date: &str, year: i32, authors: Vec<(&str, &str)>| {
        store
            .create_item(NewItemInput {
                key: Some(key.to_string()),
                item_type: ItemType::JournalArticle,
                title: title.to_string(),
                abstract_note: String::new(),
                publication_title: "IEEE Transactions on Mobile Computing".to_string(),
                date: date.to_string(),
                year: Some(year),
                doi: doi.to_string(),
                isbn: String::new(),
                url: String::new(),
                citekey: None,
                citekey_pinned: false,
                creators: authors
                    .into_iter()
                    .enumerate()
                    .map(|(idx, (f, l))| Creator {
                        first_name: f.to_string(),
                        last_name: l.to_string(),
                        creator_type: "author".to_string(),
                        order_index: idx,
                    })
                    .collect(),
                tags: vec![],
                collections: vec![],
                fields: BTreeMap::new(),
            })
            .unwrap();
    };

    // 1. Co-D2 cluster: LaTeX title vs clean copies + Zotero -00 date cleanup
    mk_item(
        "COD1",
        "Co-D2: Collaborative Detection and De-Ghosting With Radar-Guided Infrared Perception",
        "10.1109/TMC.2026.3698057",
        "2026-00-00 2026",
        2026,
        vec![("Z.", "Cao"), ("L.", "Xu")],
    );
    mk_item(
        "COD2",
        "Co-D2: Collaborative Detection and De-Ghosting With Radar-Guided Infrared Perception",
        "10.1109/TMC.2026.3698057",
        "2026-10-00 2026 OCT",
        2026,
        vec![("Z.", "Cao"), ("L.", "Xu")],
    );
    mk_item(
        "COD3",
        r#"$\text{Co-D}^{2}$: Collaborative Detection and De-Ghosting With Radar-Guided Infrared Perception"#,
        "10.1109/TMC.2026.3698057",
        "2026-00-00 2026",
        2026,
        vec![("Z.", "Cao"), ("L.", "Xu")],
    );

    // 2. WoS "plus plus" vs clean "++"
    mk_item(
        "WOS1",
        "Extending Artery/OMNeT++ for Evaluating V2X Sensor Fusion Algorithms",
        "10.1109/ACCESS.2025.3591028",
        "2025",
        2025,
        vec![("H.", "Hejazi")],
    );
    mk_item(
        "WOS2",
        "Extending Artery/OMNeT plus plus for Evaluating V2X Sensor Fusion Algorithms",
        "10.1109/ACCESS.2025.3591028",
        "2025",
        2025,
        vec![("H.", "Hejazi")],
    );

    // 3. Same title, DIFFERENT DOIs, DIFFERENT authors -> MUST remain 2 separate duplicate groups (NOT merged together!)
    mk_item(
        "PED_A1",
        "Pedestrian Detection Using Event Cameras and YOLOv8: An Optimized Event Stream to Event Frame Conversion Algorithm",
        "10.1142/s0218001425320027",
        "2025",
        2025,
        vec![("A.", "Wang"), ("B.", "Guo")],
    );
    mk_item(
        "PED_A2",
        "Pedestrian Detection Using Event Cameras and YOLOv8: An Optimized Event Stream to Event Frame Conversion Algorithm",
        "10.1142/s0218001425320027",
        "2025",
        2025,
        vec![("A.", "Wang"), ("B.", "Guo")],
    );
    mk_item(
        "PED_B1",
        "Pedestrian Detection Using Event Cameras and YOLOv8: An Optimized Event Stream to Event Frame Conversion Algorithm",
        "10.1145/3696952.3696971",
        "2024",
        2024,
        vec![("X.", "Tian"), ("Y.", "Li")],
    );
    mk_item(
        "PED_B2",
        "Pedestrian Detection Using Event Cameras and YOLOv8: An Optimized Event Stream to Event Frame Conversion Algorithm",
        "10.1145/3696952.3696971",
        "2024",
        2024,
        vec![("X.", "Tian"), ("Y.", "Li")],
    );

    // 4. Same title, no DOIs, completely different authors -> MUST NOT be grouped as duplicates
    mk_item(
        "DIFF1",
        "Autonomous Vehicle Perception in Adverse Weather Conditions",
        "",
        "2025",
        2025,
        vec![("Alice", "Smith")],
    );
    mk_item(
        "DIFF2",
        "Autonomous Vehicle Perception in Adverse Weather Conditions",
        "",
        "2025",
        2025,
        vec![("Bob", "Jones")],
    );

    let items = store.list_items().unwrap();
    let groups = find_duplicate_groups(&items);

    assert_eq!(groups.len(), 4, "Expected 4 groups (Co-D2, Artery, Ped A, Ped B), not 3 or 5");

    let cod = groups
        .iter()
        .find(|g| g.items.iter().any(|i| i.key == "COD1"))
        .unwrap();
    assert_eq!(cod.confidence, DuplicateConfidence::High);
    assert_eq!(
        cod.recommended.merged_input.title,
        "Co-D2: Collaborative Detection and De-Ghosting With Radar-Guided Infrared Perception"
    );
    assert_eq!(cod.recommended.merged_input.date, "2026-10");

    let wos = groups
        .iter()
        .find(|g| g.items.iter().any(|i| i.key == "WOS1"))
        .unwrap();
    assert_eq!(
        wos.recommended.merged_input.title,
        "Extending Artery/OMNeT++ for Evaluating V2X Sensor Fusion Algorithms"
    );

    let ped_a = groups
        .iter()
        .find(|g| g.items.iter().any(|i| i.key == "PED_A1"))
        .unwrap();
    assert_eq!(ped_a.items.len(), 2);
    assert!(ped_a.items.iter().all(|i| i.key.starts_with("PED_A")));

    let ped_b = groups
        .iter()
        .find(|g| g.items.iter().any(|i| i.key == "PED_B1"))
        .unwrap();
    assert_eq!(ped_b.items.len(), 2);
    assert!(ped_b.items.iter().all(|i| i.key.starts_with("PED_B")));

    assert!(
        !groups.iter().any(|g| g.items.iter().any(|i| i.key.starts_with("DIFF"))),
        "Papers with completely different authors and no DOI must not be grouped"
    );
}
