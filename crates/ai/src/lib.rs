use quire_core::{AiPolicy, Item, PolicyScope};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AiError {
    #[error("Blocked by PolicyScope ({0}): this item cannot be sent to {1}")]
    BlockedByPolicy(String, String),
    #[error("Missing credentials for provider {0}")]
    MissingCredentials(String),
    #[error("HTTP error calling AI provider: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Invalid provider response: {0}")]
    InvalidResponse(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    Gemini,
    OpenAi,
    Groq,
    Ollama,
    OpenAiCompatible,
}

impl ProviderKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ProviderKind::Gemini => "gemini",
            ProviderKind::OpenAi => "openai",
            ProviderKind::Groq => "groq",
            ProviderKind::Ollama => "ollama",
            ProviderKind::OpenAiCompatible => "openai_compatible",
        }
    }

    pub fn is_local(self) -> bool {
        matches!(self, ProviderKind::Ollama | ProviderKind::OpenAiCompatible)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelInfo {
    pub id: String,
    pub display_name: String,
    pub provider: ProviderKind,
    pub context_window: Option<u32>,
    pub supports_vision: bool,
    pub is_local: bool,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderConfig {
    pub kind: ProviderKind,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    /// Explicitly allow a local OpenAI-compatible server (such as Apple MLX / LM Studio)
    /// to count as local-only when base_url points to loopback.
    #[serde(default)]
    pub treat_as_local: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AskRequest {
    pub question: String,
    pub model_id: String,
    pub provider: ProviderConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AskResponse {
    pub answer: String,
    pub model_id: String,
    pub provider: ProviderKind,
    pub cited_keys: Vec<String>,
}

/// Filters out deprecated, retired, or non-chat legacy models across providers.
pub fn is_legacy_model(provider: ProviderKind, model_id: &str) -> bool {
    let id = model_id.trim().to_ascii_lowercase();
    if id.is_empty() {
        return true;
    }

    match provider {
        ProviderKind::Gemini => {
            id.starts_with("gemini-1.")
                || id.starts_with("gemini-2.")
                || id.contains("gemini-pro-vision")
                || id.contains("text-bison")
                || id.contains("chat-bison")
                || id.contains("embedding")
                || id.contains("aqa")
                || id.contains("imagen")
        }
        ProviderKind::OpenAi => {
            id.starts_with("gpt-3.5")
                || id.starts_with("gpt-4")
                || id.starts_with("gpt-5")
                || id == "o1"
                || id.starts_with("o1-")
                || id == "o3"
                || id.starts_with("o3-")
                || id == "o4-mini"
                || id.starts_with("o4-mini-")
                || id.contains("davinci")
                || id.contains("curie")
                || id.contains("babbage")
                || id.contains("ada")
                || id.starts_with("tts-")
                || id.starts_with("dall-e")
                || id.starts_with("whisper-")
                || id.contains("embedding")
                || id.contains("moderation")
        }
        ProviderKind::Groq => {
            id.contains("whisper")
                || id.contains("llama3-8b-8192")
                || id.contains("llama3-70b-8192")
                || id.contains("mixtral-8x7b")
                || id.contains("gemma-7b")
                || id.contains("gemma2-9b")
                || id.contains("llama-guard")
        }
        ProviderKind::Ollama | ProviderKind::OpenAiCompatible => false,
    }
}

/// Curated late-2026 non-legacy default models shown prior to live `/models` discovery.
pub fn fallback_models(provider: ProviderKind) -> Vec<ModelInfo> {
    match provider {
        ProviderKind::Gemini => vec![
            ModelInfo {
                id: "gemini-3.8-flash".to_string(),
                display_name: "Gemini 3.8 Flash".to_string(),
                provider,
                context_window: Some(1_000_000),
                supports_vision: true,
                is_local: false,
                is_default: true,
            },
            ModelInfo {
                id: "gemini-3.6-flash".to_string(),
                display_name: "Gemini 3.6 Flash".to_string(),
                provider,
                context_window: Some(1_000_000),
                supports_vision: true,
                is_local: false,
                is_default: false,
            },
            ModelInfo {
                id: "gemini-3.5-flash-lite".to_string(),
                display_name: "Gemini 3.5 Flash-Lite".to_string(),
                provider,
                context_window: Some(1_000_000),
                supports_vision: true,
                is_local: false,
                is_default: false,
            },
            ModelInfo {
                id: "gemini-3.1-pro-preview".to_string(),
                display_name: "Gemini 3.1 Pro (Preview)".to_string(),
                provider,
                context_window: Some(1_000_000),
                supports_vision: true,
                is_local: false,
                is_default: false,
            },
            ModelInfo {
                id: "gemini-4-neon".to_string(),
                display_name: "Gemini 4 Neon".to_string(),
                provider,
                context_window: Some(1_000_000),
                supports_vision: true,
                is_local: false,
                is_default: false,
            },
        ],
        ProviderKind::OpenAi => vec![
            ModelInfo {
                id: "gpt-6.2-sol".to_string(),
                display_name: "GPT-6.2 Sol".to_string(),
                provider,
                context_window: Some(400_000),
                supports_vision: true,
                is_local: false,
                is_default: true,
            },
            ModelInfo {
                id: "gpt-6.2-astra".to_string(),
                display_name: "GPT-6.2 Astra".to_string(),
                provider,
                context_window: Some(400_000),
                supports_vision: true,
                is_local: false,
                is_default: false,
            },
            ModelInfo {
                id: "gpt-6.1-terra".to_string(),
                display_name: "GPT-6.1 Terra".to_string(),
                provider,
                context_window: Some(256_000),
                supports_vision: true,
                is_local: false,
                is_default: false,
            },
            ModelInfo {
                id: "gpt-6.2-luna".to_string(),
                display_name: "GPT-6.2 Luna".to_string(),
                provider,
                context_window: Some(256_000),
                supports_vision: true,
                is_local: false,
                is_default: false,
            },
        ],
        ProviderKind::Groq => vec![
            ModelInfo {
                id: "qwen/qwen3.8-27b".to_string(),
                display_name: "Qwen 3.8 27B".to_string(),
                provider,
                context_window: Some(131_072),
                supports_vision: true,
                is_local: false,
                is_default: true,
            },
            ModelInfo {
                id: "openai/gpt-oss-120b".to_string(),
                display_name: "GPT-OSS 120B".to_string(),
                provider,
                context_window: Some(131_072),
                supports_vision: false,
                is_local: false,
                is_default: false,
            },
            ModelInfo {
                id: "openai/gpt-oss-20b".to_string(),
                display_name: "GPT-OSS 20B".to_string(),
                provider,
                context_window: Some(131_072),
                supports_vision: false,
                is_local: false,
                is_default: false,
            },
            ModelInfo {
                id: "llama-3.3-70b-versatile".to_string(),
                display_name: "Llama 3.3 70B Versatile".to_string(),
                provider,
                context_window: Some(131_072),
                supports_vision: false,
                is_local: false,
                is_default: false,
            },
            ModelInfo {
                id: "llama-3.1-8b-instant".to_string(),
                display_name: "Llama 3.1 8B Instant".to_string(),
                provider,
                context_window: Some(131_072),
                supports_vision: false,
                is_local: false,
                is_default: false,
            },
        ],
        ProviderKind::Ollama | ProviderKind::OpenAiCompatible => vec![],
    }
}

pub fn is_provider_local(cfg: &ProviderConfig) -> bool {
    match cfg.kind {
        ProviderKind::Ollama => true,
        ProviderKind::OpenAiCompatible => {
            if cfg.treat_as_local {
                return true;
            }
            let url = cfg.base_url.as_deref().unwrap_or("");
            url.contains("127.0.0.1") || url.contains("localhost") || url.contains("[::1]")
        }
        _ => false,
    }
}

/// Enforces `PolicyScope::ai_policy` before any item context leaves the device.
pub fn assert_ai_allowed(scope: PolicyScope, cfg: &ProviderConfig) -> Result<(), AiError> {
    match scope.ai_policy {
        AiPolicy::Cloud => Ok(()),
        AiPolicy::LocalOllama => {
            if is_provider_local(cfg) {
                Ok(())
            } else {
                Err(AiError::BlockedByPolicy(
                    "local_ollama".to_string(),
                    cfg.kind.as_str().to_string(),
                ))
            }
        }
        AiPolicy::Disabled => Err(AiError::BlockedByPolicy(
            "disabled".to_string(),
            cfg.kind.as_str().to_string(),
        )),
    }
}

pub fn parse_gemini_models(json: &Value) -> Vec<ModelInfo> {
    let mut out = Vec::new();
    let Some(arr) = json.get("models").and_then(|v| v.as_array()) else {
        return out;
    };
    for m in arr {
        let supports_gen = m
            .get("supportedGenerationMethods")
            .and_then(|v| v.as_array())
            .map(|methods| {
                methods
                    .iter()
                    .any(|x| x.as_str() == Some("generateContent"))
            })
            .unwrap_or(false);
        if !supports_gen {
            continue;
        }
        let raw_name = m.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let id = raw_name.strip_prefix("models/").unwrap_or(raw_name);
        if is_legacy_model(ProviderKind::Gemini, id) {
            continue;
        }
        let display_name = m
            .get("displayName")
            .and_then(|v| v.as_str())
            .unwrap_or(id)
            .to_string();
        let context_window = m
            .get("inputTokenLimit")
            .and_then(|v| v.as_u64())
            .map(|n| n as u32);
        out.push(ModelInfo {
            id: id.to_string(),
            display_name,
            provider: ProviderKind::Gemini,
            context_window,
            supports_vision: true,
            is_local: false,
            is_default: id == "gemini-3.8-flash",
        });
    }
    out
}

pub fn parse_openai_style_models(provider: ProviderKind, json: &Value, is_local: bool) -> Vec<ModelInfo> {
    let mut out = Vec::new();
    let Some(arr) = json.get("data").and_then(|v| v.as_array()) else {
        return out;
    };
    for m in arr {
        let id = m.get("id").and_then(|v| v.as_str()).unwrap_or("");
        if is_legacy_model(provider, id) {
            continue;
        }
        let context_window = m
            .get("context_window")
            .and_then(|v| v.as_u64())
            .map(|n| n as u32);
        out.push(ModelInfo {
            id: id.to_string(),
            display_name: id.to_string(),
            provider,
            context_window,
            supports_vision: true,
            is_local,
            is_default: id == "gpt-6.2-sol" || id == "qwen/qwen3.8-27b",
        });
    }
    out
}

pub fn parse_ollama_models(json: &Value) -> Vec<ModelInfo> {
    let mut out = Vec::new();
    let Some(arr) = json.get("models").and_then(|v| v.as_array()) else {
        return out;
    };
    for (idx, m) in arr.iter().enumerate() {
        let name = m
            .get("name")
            .or_else(|| m.get("model"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if name.is_empty() {
            continue;
        }
        out.push(ModelInfo {
            id: name.to_string(),
            display_name: name.to_string(),
            provider: ProviderKind::Ollama,
            context_window: None,
            supports_vision: name.contains("vision") || name.contains("vl"),
            is_local: true,
            is_default: idx == 0,
        });
    }
    out
}

pub async fn discover_models(cfg: &ProviderConfig) -> Result<Vec<ModelInfo>, AiError> {
    let client = reqwest::Client::new();
    match cfg.kind {
        ProviderKind::Gemini => {
            let key = cfg
                .api_key
                .as_deref()
                .filter(|k| !k.trim().is_empty())
                .ok_or_else(|| AiError::MissingCredentials("gemini".to_string()))?;
            let base = cfg
                .base_url
                .as_deref()
                .unwrap_or("https://generativelanguage.googleapis.com/v1beta");
            let url = format!("{base}/models?key={key}");
            let json: Value = client.get(url).send().await?.error_for_status()?.json().await?;
            Ok(parse_gemini_models(&json))
        }
        ProviderKind::OpenAi => {
            let key = cfg
                .api_key
                .as_deref()
                .filter(|k| !k.trim().is_empty())
                .ok_or_else(|| AiError::MissingCredentials("openai".to_string()))?;
            let base = cfg
                .base_url
                .as_deref()
                .unwrap_or("https://api.openai.com/v1");
            let url = format!("{}/models", base.trim_end_matches('/'));
            let json: Value = client
                .get(url)
                .bearer_auth(key)
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?;
            Ok(parse_openai_style_models(ProviderKind::OpenAi, &json, false))
        }
        ProviderKind::Groq => {
            let key = cfg
                .api_key
                .as_deref()
                .filter(|k| !k.trim().is_empty())
                .ok_or_else(|| AiError::MissingCredentials("groq".to_string()))?;
            let base = cfg
                .base_url
                .as_deref()
                .unwrap_or("https://api.groq.com/openai/v1");
            let url = format!("{}/models", base.trim_end_matches('/'));
            let json: Value = client
                .get(url)
                .bearer_auth(key)
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?;
            Ok(parse_openai_style_models(ProviderKind::Groq, &json, false))
        }
        ProviderKind::Ollama => {
            let base = cfg
                .base_url
                .as_deref()
                .unwrap_or("http://localhost:11434");
            let url = format!("{}/api/tags", base.trim_end_matches('/'));
            let json: Value = client.get(url).send().await?.error_for_status()?.json().await?;
            Ok(parse_ollama_models(&json))
        }
        ProviderKind::OpenAiCompatible => {
            let base = cfg
                .base_url
                .as_deref()
                .ok_or_else(|| AiError::MissingCredentials("openai_compatible base_url".to_string()))?;
            let url = format!("{}/models", base.trim_end_matches('/'));
            let mut req = client.get(url);
            if let Some(key) = cfg.api_key.as_deref().filter(|k| !k.trim().is_empty()) {
                req = req.bearer_auth(key);
            }
            let json: Value = req.send().await?.error_for_status()?.json().await?;
            Ok(parse_openai_style_models(
                ProviderKind::OpenAiCompatible,
                &json,
                is_provider_local(cfg),
            ))
        }
    }
}

pub async fn ask_items(
    items: &[(&Item, PolicyScope)],
    req: &AskRequest,
) -> Result<AskResponse, AiError> {
    let mut allowed_items = Vec::new();
    for (item, scope) in items {
        assert_ai_allowed(*scope, &req.provider)?;
        allowed_items.push(*item);
    }

    let context_block = allowed_items
        .iter()
        .map(|item| {
            let authors = item
                .creators
                .iter()
                .map(|c| format!("{} {}", c.first_name, c.last_name).trim().to_string())
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(", ");
            let citekey = if item.citekey.is_empty() {
                &item.key
            } else {
                &item.citekey
            };
            let mut parts = vec![format!(
                "[{citekey}] {title} ({authors}, {year})",
                title = item.title,
                authors = if authors.is_empty() { "Unknown author".to_string() } else { authors },
                year = item.year.map(|y| y.to_string()).unwrap_or_else(|| "n.d.".to_string()),
            )];
            if !item.publication_title.trim().is_empty() {
                parts.push(format!("Venue: {}", item.publication_title.trim()));
            }
            if !item.doi.trim().is_empty() {
                parts.push(format!("DOI: {}", item.doi.trim()));
            }
            if !item.tags.is_empty() {
                parts.push(format!("Tags: {}", item.tags.join(", ")));
            }
            if !item.abstract_note.trim().is_empty() {
                parts.push(format!("Abstract: {}", item.abstract_note.trim()));
            }
            if !item.notes.is_empty() {
                let notes_text = item
                    .notes
                    .iter()
                    .map(|n| format!("- {}: {}", n.title.trim(), n.content.trim()))
                    .collect::<Vec<_>>()
                    .join("\n");
                parts.push(format!("Notes:\n{notes_text}"));
            }
            if !item.annotations.is_empty() {
                let ann_text = item
                    .annotations
                    .iter()
                    .take(15)
                    .map(|a| {
                        if a.comment.trim().is_empty() {
                            format!("- (p.{}) \"{}\"", a.page_label, a.text.trim())
                        } else {
                            format!("- (p.{}) \"{}\" — Note: {}", a.page_label, a.text.trim(), a.comment.trim())
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                parts.push(format!("Highlights:\n{ann_text}"));
            }
            parts.join("\n")
        })
        .collect::<Vec<_>>()
        .join("\n\n");

    let prompt = format!(
        "You are Quire AI, a concise academic research assistant.\n\
         Answer using ONLY the provided library record(s) below. Never invent facts not present in the record.\n\
         Format your answer in clean Markdown:\n\
         - Start with a crisp 1-2 sentence direct answer.\n\
         - Use concise bullet points and **bold** labels when listing methods, findings, or metadata.\n\
         - Cite supporting records inline using brackets like [citekey].\n\n\
         {context_block}\n\n\
         Question: {}",
        req.question
    );

    let client = reqwest::Client::new();
    let answer = match req.provider.kind {
        ProviderKind::Gemini => {
            let key = req
                .provider
                .api_key
                .as_deref()
                .ok_or_else(|| AiError::MissingCredentials("gemini".to_string()))?;
            let base = req
                .provider
                .base_url
                .as_deref()
                .unwrap_or("https://generativelanguage.googleapis.com/v1beta");
            let url = format!("{base}/models/{}:generateContent?key={key}", req.model_id);
            let body = serde_json::json!({
                "contents": [{ "parts": [{ "text": prompt }] }]
            });
            let json: Value = client
                .post(url)
                .json(&body)
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?;
            json.pointer("/candidates/0/content/parts/0/text")
                .and_then(|v| v.as_str())
                .ok_or_else(|| AiError::InvalidResponse("Gemini missing candidate text".to_string()))?
                .to_string()
        }
        ProviderKind::Ollama => {
            let base = req
                .provider
                .base_url
                .as_deref()
                .unwrap_or("http://localhost:11434");
            let url = format!("{}/api/chat", base.trim_end_matches('/'));
            let body = serde_json::json!({
                "model": req.model_id,
                "stream": false,
                "messages": [{ "role": "user", "content": prompt }]
            });
            let json: Value = client
                .post(url)
                .json(&body)
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?;
            json.pointer("/message/content")
                .and_then(|v| v.as_str())
                .ok_or_else(|| AiError::InvalidResponse("Ollama missing message content".to_string()))?
                .to_string()
        }
        ProviderKind::OpenAi | ProviderKind::Groq | ProviderKind::OpenAiCompatible => {
            let base = match req.provider.kind {
                ProviderKind::OpenAi => req
                    .provider
                    .base_url
                    .as_deref()
                    .unwrap_or("https://api.openai.com/v1"),
                ProviderKind::Groq => req
                    .provider
                    .base_url
                    .as_deref()
                    .unwrap_or("https://api.groq.com/openai/v1"),
                ProviderKind::OpenAiCompatible => req
                    .provider
                    .base_url
                    .as_deref()
                    .ok_or_else(|| AiError::MissingCredentials("openai_compatible base_url".to_string()))?,
                _ => unreachable!(),
            };
            let url = format!("{}/chat/completions", base.trim_end_matches('/'));
            let body = serde_json::json!({
                "model": req.model_id,
                "messages": [{ "role": "user", "content": prompt }]
            });
            let mut http_req = client.post(url).json(&body);
            if let Some(key) = req.provider.api_key.as_deref().filter(|k| !k.trim().is_empty()) {
                http_req = http_req.bearer_auth(key);
            } else if req.provider.kind != ProviderKind::OpenAiCompatible {
                return Err(AiError::MissingCredentials(
                    req.provider.kind.as_str().to_string(),
                ));
            }
            let json: Value = http_req.send().await?.error_for_status()?.json().await?;
            json.pointer("/choices/0/message/content")
                .and_then(|v| v.as_str())
                .ok_or_else(|| AiError::InvalidResponse("Chat completion missing choice content".to_string()))?
                .to_string()
        }
    };

    let cited_keys = allowed_items
        .iter()
        .map(|i| {
            if i.citekey.is_empty() {
                i.key.clone()
            } else {
                i.citekey.clone()
            }
        })
        .collect();

    Ok(AskResponse {
        answer,
        model_id: req.model_id.clone(),
        provider: req.provider.kind,
        cited_keys,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_models_are_filtered_out() {
        assert!(is_legacy_model(ProviderKind::Gemini, "gemini-2.5-pro"));
        assert!(is_legacy_model(ProviderKind::Gemini, "gemini-1.5-flash"));
        assert!(!is_legacy_model(ProviderKind::Gemini, "gemini-3.8-flash"));
        assert!(!is_legacy_model(ProviderKind::Gemini, "gemini-4-neon"));

        assert!(is_legacy_model(ProviderKind::OpenAi, "gpt-4o"));
        assert!(is_legacy_model(ProviderKind::OpenAi, "gpt-5"));
        assert!(is_legacy_model(ProviderKind::OpenAi, "o3"));
        assert!(is_legacy_model(ProviderKind::OpenAi, "o4-mini"));
        assert!(!is_legacy_model(ProviderKind::OpenAi, "gpt-6.2-sol"));
        assert!(!is_legacy_model(ProviderKind::OpenAi, "gpt-6.2-astra"));

        assert!(is_legacy_model(ProviderKind::Groq, "llama3-8b-8192"));
        assert!(!is_legacy_model(ProviderKind::Groq, "qwen/qwen3.8-27b"));
        assert!(!is_legacy_model(ProviderKind::Groq, "openai/gpt-oss-120b"));
    }

    #[test]
    fn parses_live_discovery_payloads() {
        let gemini_json = serde_json::json!({
            "models": [
                { "name": "models/gemini-2.5-flash", "displayName": "Old", "supportedGenerationMethods": ["generateContent"] },
                { "name": "models/gemini-3.8-flash", "displayName": "Gemini 3.8 Flash", "inputTokenLimit": 1000000, "supportedGenerationMethods": ["generateContent"] }
            ]
        });
        let g = parse_gemini_models(&gemini_json);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].id, "gemini-3.8-flash");

        let groq_json = serde_json::json!({
            "data": [
                { "id": "whisper-large-v3", "context_window": 448 },
                { "id": "qwen/qwen3.8-27b", "context_window": 131072 }
            ]
        });
        let q = parse_openai_style_models(ProviderKind::Groq, &groq_json, false);
        assert_eq!(q.len(), 1);
        assert_eq!(q[0].id, "qwen/qwen3.8-27b");

        let ollama_json = serde_json::json!({
            "models": [
                { "name": "llama3.3:latest" },
                { "name": "qwen2.5-vl:latest" }
            ]
        });
        let ol = parse_ollama_models(&ollama_json);
        assert_eq!(ol.len(), 2);
        assert!(ol[1].supports_vision);
    }

    #[test]
    fn policy_blocks_cloud_models_on_local_ollama_or_disabled_items() {
        let gemini_cfg = ProviderConfig {
            kind: ProviderKind::Gemini,
            api_key: Some("k".to_string()),
            base_url: None,
            treat_as_local: false,
        };
        let ollama_cfg = ProviderConfig {
            kind: ProviderKind::Ollama,
            api_key: None,
            base_url: None,
            treat_as_local: true,
        };
        let mlx_cfg = ProviderConfig {
            kind: ProviderKind::OpenAiCompatible,
            api_key: None,
            base_url: Some("http://127.0.0.1:8080/v1".to_string()),
            treat_as_local: false,
        };

        let local_only_scope = PolicyScope {
            sync_policy: quire_core::SyncPolicy::LocalOnly,
            ai_policy: AiPolicy::LocalOllama,
        };
        assert!(assert_ai_allowed(local_only_scope, &gemini_cfg).is_err());
        assert!(assert_ai_allowed(local_only_scope, &ollama_cfg).is_ok());
        assert!(assert_ai_allowed(local_only_scope, &mlx_cfg).is_ok());

        let disabled_scope = PolicyScope {
            sync_policy: quire_core::SyncPolicy::LocalOnly,
            ai_policy: AiPolicy::Disabled,
        };
        assert!(assert_ai_allowed(disabled_scope, &ollama_cfg).is_err());
    }
}
