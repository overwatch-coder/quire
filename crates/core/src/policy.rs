use crate::models::{AiPolicy, Collection, PolicyScope, SyncPolicy};

/// Resolves effective Sync and AI boundaries using most-restrictive precedence.
pub struct PolicyEngine;

impl PolicyEngine {
    pub fn resolve(
        item_override: Option<PolicyScope>,
        collections: &[Collection],
    ) -> PolicyScope {
        let mut sync_policy = item_override
            .map(|p| p.sync_policy)
            .unwrap_or(SyncPolicy::Cloud);
        let mut ai_policy = item_override
            .map(|p| p.ai_policy)
            .unwrap_or(AiPolicy::Cloud);

        for col in collections {
            if col.policy_sync > sync_policy {
                sync_policy = col.policy_sync;
            }
            if col.policy_ai > ai_policy {
                ai_policy = col.policy_ai;
            }
        }

        PolicyScope {
            sync_policy,
            ai_policy,
        }
    }
}
