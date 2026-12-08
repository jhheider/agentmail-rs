use crate::util::QueryBuilder;
use serde::Deserialize;
use std::collections::BTreeMap;

/// Who made an audited change.
#[derive(Clone, Debug, Deserialize)]
pub struct AuditLogActor {
    /// Kind of actor (`api_key`, `user`, or `system`).
    #[serde(rename = "type")]
    pub actor_type: String,
    /// Identifier of the actor (key id, user id, or system actor name).
    pub id: String,
}

/// A resource affected by an audited change.
#[derive(Clone, Debug, Deserialize)]
pub struct AuditLogTarget {
    /// Resource type (e.g. `inbox`, `domain`, `credential`).
    #[serde(rename = "type")]
    pub target_type: String,
    /// Resource identifier.
    pub id: String,
}

/// Summary of fields changed by an audited update.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct AuditLogChanges {
    /// Names of fields set by the change.
    #[serde(default)]
    pub fields: Vec<String>,
    /// New values for boolean or fixed-set fields (`null` when cleared).
    #[serde(default)]
    pub values: BTreeMap<String, serde_json::Value>,
}

/// HTTP request context for an audited change.
#[derive(Clone, Debug, Deserialize)]
pub struct AuditLogRequest {
    /// Unique request identifier.
    pub request_id: String,
    /// Client IP address, when recorded.
    #[serde(default)]
    pub ip: Option<String>,
    /// Client User-Agent header, when recorded.
    #[serde(default)]
    pub user_agent: Option<String>,
    /// API route that handled the request.
    pub route: String,
}

/// Error returned after an audited change took effect.
#[derive(Clone, Debug, Deserialize)]
pub struct AuditLogError {
    /// Error name.
    pub name: String,
    /// Error message.
    pub message: String,
}

/// An organization or pod audit log entry.
#[derive(Clone, Debug, Deserialize)]
pub struct AuditLog {
    /// ULID event identifier (stored order).
    pub event_id: String,
    /// When the change occurred (RFC 3339).
    pub occurred_at: String,
    /// `<resource>.<verb>` action (e.g. `inbox.created`, `credential.signed`).
    pub action: String,
    /// Who made the change.
    pub actor: AuditLogActor,
    /// Owning organization id.
    pub organization_id: String,
    /// Owning pod id, when scoped to a pod.
    #[serde(default)]
    pub pod_id: Option<String>,
    /// Resources the change applied to.
    #[serde(default)]
    pub targets: Vec<AuditLogTarget>,
    /// What an update changed, when applicable.
    #[serde(default)]
    pub changes: Option<AuditLogChanges>,
    /// Request metadata, when triggered by an API request.
    #[serde(default)]
    pub request: Option<AuditLogRequest>,
    /// Post-change error, when the request failed after applying the change.
    #[serde(default)]
    pub error: Option<AuditLogError>,
}

/// One page of audit log entries from `list_audit_logs`.
#[derive(Clone, Debug, Deserialize)]
pub struct AuditLogList {
    /// Number of entries matched.
    pub count: u64,
    /// Page size limit used for the query.
    #[serde(default)]
    pub limit: Option<u32>,
    /// Whether more pages follow.
    #[serde(default)]
    pub has_more: bool,
    /// Cursor for the next page; `None` on the last page.
    #[serde(default)]
    pub next_page_token: Option<String>,
    /// This page of audit log entries.
    #[serde(default)]
    pub audit_logs: Vec<AuditLog>,
}

/// Filters and pagination for `list_audit_logs` and `list_all_audit_logs`.
#[derive(Clone, Debug, Default)]
pub struct AuditLogListFilters {
    /// Maximum items per page.
    pub limit: Option<u32>,
    /// Cursor from a previous response's `next_page_token`.
    pub page_token: Option<String>,
    /// Return oldest first instead of newest first.
    pub ascending: Option<bool>,
    /// Only entries at or after this timestamp (RFC 3339).
    pub after: Option<String>,
    /// Only entries before this timestamp (RFC 3339).
    pub before: Option<String>,
}

impl AuditLogListFilters {
    pub(crate) fn query(&self) -> Vec<(&'static str, String)> {
        QueryBuilder::new()
            .opt("limit", self.limit.as_ref())
            .opt("page_token", self.page_token.as_ref())
            .opt("ascending", self.ascending.as_ref())
            .opt("after", self.after.as_ref())
            .opt("before", self.before.as_ref())
            .build()
    }
}
