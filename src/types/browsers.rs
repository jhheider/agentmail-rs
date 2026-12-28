use crate::util::QueryBuilder;
use serde::{Deserialize, Serialize};

/// Lifecycle status of a browser session.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BrowserStatus {
    /// Session is being provisioned.
    Starting,
    /// Session is up; `cdp_url` accepts connections.
    Active,
    /// Session was stopped via `stop_browser`.
    Stopped,
    /// Session reached its lifetime limit.
    Expired,
    /// A status this client version does not recognize.
    #[serde(other)]
    Unknown,
}

/// A browser session, as `get_browser` and `create_browser` return it.
#[derive(Clone, Debug, Deserialize)]
pub struct Browser {
    /// Unique browser id.
    pub browser_id: String,
    /// Owning organization id.
    pub organization_id: String,
    /// Owning pod id, when the session belongs to a pod.
    #[serde(default)]
    pub pod_id: Option<String>,
    /// Owning inbox id, when the session belongs to an inbox.
    #[serde(default)]
    pub inbox_id: Option<String>,
    /// API key that created the session.
    #[serde(default)]
    pub api_key_id: Option<String>,
    /// Lifecycle status.
    #[serde(default)]
    pub status: Option<BrowserStatus>,
    /// Whether stealth mode is on for this session.
    #[serde(default)]
    pub stealth: Option<bool>,
    /// Whether the session's traffic goes through a proxy.
    #[serde(default)]
    pub proxy: Option<bool>,
    /// When the session was created (RFC 3339).
    pub created_at: String,
    /// When the session expires (RFC 3339).
    pub expires_at: String,
    /// When the session was stopped (RFC 3339), if it has been.
    #[serde(default)]
    pub stopped_at: Option<String>,
    /// Chrome DevTools Protocol endpoint, present while the session is active.
    #[serde(default)]
    pub cdp_url: Option<String>,
    /// Live view URL, present while the session is active.
    #[serde(default)]
    pub live_url: Option<String>,
    /// URL to load in a browser extension for this session, present while it
    /// is active.
    #[serde(default)]
    pub extension_url: Option<String>,
}

/// A browser session as the list endpoints return it (no connection URLs).
#[derive(Clone, Debug, Deserialize)]
pub struct BrowserItem {
    /// Unique browser id.
    pub browser_id: String,
    /// Owning organization id.
    pub organization_id: String,
    /// Owning pod id, when the session belongs to a pod.
    #[serde(default)]
    pub pod_id: Option<String>,
    /// Owning inbox id, when the session belongs to an inbox.
    #[serde(default)]
    pub inbox_id: Option<String>,
    /// API key that created the session.
    #[serde(default)]
    pub api_key_id: Option<String>,
    /// Lifecycle status.
    #[serde(default)]
    pub status: Option<BrowserStatus>,
    /// Whether stealth mode is on for this session.
    #[serde(default)]
    pub stealth: Option<bool>,
    /// Whether the session's traffic goes through a proxy.
    #[serde(default)]
    pub proxy: Option<bool>,
    /// When the session was created (RFC 3339).
    pub created_at: String,
    /// When the session expires (RFC 3339).
    pub expires_at: String,
    /// When the session was stopped (RFC 3339), if it has been.
    #[serde(default)]
    pub stopped_at: Option<String>,
}

/// Request body for `create_browser`.
#[derive(Clone, Debug, Default, Serialize)]
pub struct CreateBrowser {
    /// Session lifetime in minutes (1 to 60); the API picks the default when
    /// unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_minutes: Option<u8>,
    /// Turn on stealth mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stealth: Option<bool>,
    /// Route the session's traffic through a proxy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxy: Option<bool>,
}

/// One page of browser sessions.
#[derive(Clone, Debug, Deserialize)]
pub struct BrowserList {
    /// Total sessions matched.
    pub count: u64,
    /// Page size limit used for the query.
    #[serde(default)]
    pub limit: Option<u32>,
    /// Cursor for the next page; `None` on the last page.
    #[serde(default)]
    pub next_page_token: Option<String>,
    /// This page of sessions.
    #[serde(default)]
    pub browsers: Vec<BrowserItem>,
}

/// Filters and pagination for `list_browsers` and `list_all_browsers`.
#[derive(Clone, Debug, Default)]
pub struct BrowserListFilters {
    /// Maximum items per page.
    pub limit: Option<u32>,
    /// Cursor from a previous response's `next_page_token`.
    pub page_token: Option<String>,
    /// Return oldest first instead of newest first.
    pub ascending: Option<bool>,
    /// Restrict to one lifecycle status (`starting`, `active`, `stopped`, or
    /// `expired`), left as the wire string so unknown statuses still filter.
    pub status: Option<String>,
}

impl BrowserListFilters {
    pub(crate) fn query(&self) -> Vec<(&'static str, String)> {
        QueryBuilder::new()
            .opt("limit", self.limit.as_ref())
            .opt("page_token", self.page_token.as_ref())
            .opt("ascending", self.ascending.as_ref())
            .opt("status", self.status.as_ref())
            .build()
    }
}
