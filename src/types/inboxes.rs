use serde::{Deserialize, Serialize};

/// Inbox signature added to every sent message.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Signature {
    /// Plain-text signature.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// HTML signature.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
}

/// Request body for `create_inbox`. All fields optional; the API
/// generates a username when none is given.
#[derive(Clone, Debug, Default, Serialize)]
pub struct CreateInbox {
    /// Local part of the address; random when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// A verified domain (or subdomain of one); defaults to `agentmail.to`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    /// Human-readable sender name shown in email clients.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// Your own idempotency/reference id for this inbox.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// Initial traffic state: `active` (default) or `paused`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Arbitrary JSON stored alongside the inbox.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
    /// Inbox signature added to every sent message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<Signature>,
    /// Scheduled deactivation timestamp (RFC 3339).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deactivate_at: Option<String>,
}

/// Request body for `update_inbox`. Fields left `None` are omitted
/// and stay unchanged; set `metadata` to `Some(Value::Null)` to clear it.
#[derive(Clone, Debug, Default, Serialize)]
pub struct UpdateInbox {
    /// New main address, on `agentmail.to` or a verified domain. The old one
    /// stays as an alias; `inbox_id` does not change. Org/pod-scoped keys only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Addresses to add as aliases (at most 5 per inbox). Org/pod-scoped keys
    /// only.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub add_aliases: Vec<String>,
    /// Aliases to remove. The main address and the creation address cannot
    /// be removed. Org/pod-scoped keys only.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub remove_aliases: Vec<String>,
    /// Replace the human-readable sender name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    /// `active` to resume traffic, `paused` to hold it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Replace the stored metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
    /// Replace the inbox signature (null to remove).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<Signature>,
    /// Scheduled deactivation timestamp (RFC 3339).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deactivate_at: Option<String>,
}
/// An agent-owned inbox, as the API returns it.
#[derive(Clone, Debug, Deserialize)]
pub struct Inbox {
    /// Unique id, used in every message call.
    pub inbox_id: String,
    /// The address itself, e.g. `my-agent@agentmail.to`.
    pub email: String,
    /// The inbox's other addresses. Mail to any of them arrives in the inbox.
    #[serde(default)]
    pub aliases: Vec<String>,
    /// Human-readable sender name, when set.
    #[serde(default)]
    pub display_name: Option<String>,
    /// Owning pod, when the account uses pods.
    #[serde(default)]
    pub pod_id: Option<String>,
    /// Your reference id from creation, when set.
    #[serde(default)]
    pub client_id: Option<String>,
    /// Whether the inbox accepts traffic: `active` or `paused`.
    #[serde(default)]
    pub status: Option<String>,
    /// Arbitrary JSON stored alongside the inbox.
    #[serde(default)]
    pub metadata: Option<serde_json::Value>,
    /// Inbox signature, when set.
    #[serde(default)]
    pub signature: Option<Signature>,
    /// Scheduled deactivation timestamp (RFC 3339), when set.
    #[serde(default)]
    pub deactivate_at: Option<String>,
    /// RFC 3339 last-update timestamp.
    #[serde(default)]
    pub updated_at: Option<String>,
    /// RFC 3339 creation timestamp.
    #[serde(default)]
    pub created_at: Option<String>,
}
/// One page of inboxes from `list_inboxes_page`.
#[derive(Clone, Debug, Deserialize)]
pub struct InboxList {
    /// Total inboxes in the account (not just this page).
    pub count: u64,
    /// This page of inboxes.
    #[serde(default)]
    pub inboxes: Vec<Inbox>,
    /// Cursor for the next page; `None` on the last page.
    #[serde(default)]
    pub next_page_token: Option<String>,
}

/// Body for `authorize_inbox`: complete a human authorization started in the
/// browser. The `auth_token` comes from that flow.
#[derive(Clone, Debug, Default, Serialize)]
pub struct AuthorizeInbox {
    /// The one-time token from the browser authorization flow.
    pub auth_token: String,
    /// Confirm the app's disclosure on the human's behalf.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accept_disclosure: Option<bool>,
}

/// The response to `authorize_inbox`.
#[derive(Clone, Debug, Deserialize)]
pub struct AuthorizeInboxResult {
    /// The API key minted for the authorized inbox.
    pub api_key_id: String,
    /// What to do next (return to the browser).
    pub instructions: String,
}
