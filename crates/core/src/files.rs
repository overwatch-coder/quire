use crate::citekey::{extract_year, sanitize_ascii, short_title_word};
use crate::models::{Attachment, Item, RenameTemplate};
use md5::Md5;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum FileError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// Manages Quire's own attachment storage directory (`storage/<item_key>/`)
/// and deterministic smart PDF renaming.
pub struct AttachmentManager {
    pub storage_root: PathBuf,
}

impl AttachmentManager {
    pub fn new(storage_root: impl Into<PathBuf>) -> Self {
        Self {
            storage_root: storage_root.into(),
        }
    }

    pub fn format_filename(item: &Item, template: &RenameTemplate, extension: &str) -> String {
        let author = item
            .creators
            .first()
            .map(|c| {
                if !c.last_name.trim().is_empty() {
                    sanitize_filename_part(&c.last_name)
                } else {
                    sanitize_filename_part(&c.first_name)
                }
            })
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Anon".to_string());

        let year = {
            let y = extract_year(item.year, &item.date);
            if y.is_empty() {
                "nd".to_string()
            } else {
                y
            }
        };

        let short_title = {
            let w = short_title_word(&item.title);
            if w.is_empty() {
                "document".to_string()
            } else {
                w
            }
        };

        let citekey = if item.citekey.is_empty() {
            item.key.clone()
        } else {
            item.citekey.clone()
        };

        let stem = template
            .pattern
            .replace("{author}", &author)
            .replace("{year}", &year)
            .replace("{shortTitle}", &short_title)
            .replace("{citekey}", &citekey);

        let clean_stem = sanitize_filename_part(&stem);
        let ext = extension.trim_start_matches('.');
        if ext.is_empty() {
            clean_stem
        } else {
            format!("{clean_stem}.{ext}")
        }
    }

    pub fn ingest_file(
        &self,
        attachment_key: &str,
        source_path: &Path,
        target_filename: &str,
        content_type: &str,
        item_key: &str,
    ) -> Result<Attachment, FileError> {
        let bytes = fs::read(source_path)?;
        let sha256 = hex_encode(&Sha256::digest(&bytes));
        let md5 = hex_encode(&Md5::digest(&bytes));

        let dest_dir = self.storage_root.join(attachment_key);
        fs::create_dir_all(&dest_dir)?;
        let dest_path = dest_dir.join(target_filename);
        fs::write(&dest_path, &bytes)?;

        let meta = fs::metadata(&dest_path)?;
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        Ok(Attachment {
            key: attachment_key.to_string(),
            item_key: item_key.to_string(),
            title: target_filename.to_string(),
            path: dest_path.to_string_lossy().to_string(),
            content_type: content_type.to_string(),
            sha256: Some(sha256),
            md5: Some(md5),
            file_size: bytes.len() as u64,
            mtime,
            sync_state: "pending".to_string(),
            storage_mode: "managed".to_string(),
        })
    }
}

fn sanitize_filename_part(s: &str) -> String {
    let ascii = sanitize_ascii(s);
    if !ascii.is_empty() && s.is_ascii() {
        s.chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                    c
                } else if c.is_whitespace() {
                    '_'
                } else {
                    '_'
                }
            })
            .collect::<String>()
            .trim_matches('_')
            .to_string()
    } else if ascii.is_empty() {
        "file".to_string()
    } else {
        ascii
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0f) as usize] as char);
    }
    s
}
