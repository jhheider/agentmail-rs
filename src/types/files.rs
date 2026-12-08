use crate::util::QueryBuilder;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Lifecycle status of an inbox file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileStatus {
    /// Upload URL has been issued; upload not yet completed.
    Pending,
    /// Upload completed and verified; file is ready to read.
    Ready,
    /// A status this client version does not recognize.
    #[serde(other)]
    Unknown,
}

/// Presigned upload instructions returned by `create_file`.
#[derive(Clone, Debug, Deserialize)]
pub struct FileUpload {
    /// HTTP method to use (`PUT`).
    pub method: String,
    /// Presigned upload URL.
    pub url: String,
    /// Required HTTP headers to include on the upload request.
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    /// When the upload URL expires (RFC 3339).
    pub expires_at: String,
}

/// A file stored in an inbox.
#[derive(Clone, Debug, Deserialize)]
pub struct InboxFile {
    /// Unique file id.
    pub file_id: String,
    /// Owning inbox id.
    #[serde(default)]
    pub inbox_id: Option<String>,
    /// Owning inbox email address.
    #[serde(default)]
    pub email: Option<String>,
    /// Normalized path inside the inbox.
    pub path: String,
    /// File basename.
    #[serde(default)]
    pub name: Option<String>,
    /// File size in bytes.
    #[serde(default)]
    pub size: Option<u64>,
    /// MIME content type.
    #[serde(default)]
    pub content_type: Option<String>,
    /// Hex-encoded SHA-256 digest of the file bytes.
    #[serde(default)]
    pub sha256: Option<String>,
    /// Lifecycle status (`pending` or `ready`).
    #[serde(default)]
    pub status: Option<FileStatus>,
    /// Creation timestamp (RFC 3339).
    #[serde(default)]
    pub created_at: Option<String>,
    /// Last-update timestamp (RFC 3339).
    #[serde(default)]
    pub updated_at: Option<String>,
    /// Expiration timestamp (RFC 3339), when set.
    #[serde(default)]
    pub expires_at: Option<String>,
    /// Presigned download URL (returned by `get_file`, `complete_file`, and
    /// `create_file` when already ready).
    #[serde(default)]
    pub download_url: Option<String>,
    /// When `download_url` expires (RFC 3339).
    #[serde(default)]
    pub download_expires_at: Option<String>,
}

/// Request body for `create_file`.
#[derive(Clone, Debug, Default, Serialize)]
pub struct CreateInboxFile {
    /// Target path within the inbox.
    pub path: String,
    /// Exact byte size of the file to upload.
    pub size: u64,
    /// Hex-encoded SHA-256 digest of the file bytes.
    pub sha256: String,
    /// Optional MIME content type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    /// Optional expiration timestamp (RFC 3339).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
}

/// Response from `create_file`: the file record plus optional upload
/// instructions when the file is pending upload.
#[derive(Clone, Debug, Deserialize)]
pub struct CreateInboxFileResponse {
    /// The created (or existing) file record.
    #[serde(flatten)]
    pub file: InboxFile,
    /// Presigned upload instructions, present while `status` is `pending`.
    #[serde(default)]
    pub upload: Option<FileUpload>,
}

/// One page of inbox files from `list_files`.
#[derive(Clone, Debug, Deserialize)]
pub struct InboxFileList {
    /// Total files matched.
    pub count: u64,
    /// Page size limit used for the query.
    #[serde(default)]
    pub limit: Option<u32>,
    /// Cursor for the next page; `None` on the last page.
    #[serde(default)]
    pub next_page_token: Option<String>,
    /// This page of files.
    #[serde(default)]
    pub files: Vec<InboxFile>,
}

/// Filters and pagination for `list_files` and `list_all_files`.
#[derive(Clone, Debug, Default)]
pub struct InboxFileListFilters {
    /// Restrict results to paths starting with this prefix.
    pub path_prefix: Option<String>,
    /// Maximum items per page.
    pub limit: Option<u32>,
    /// Cursor from a previous response's `next_page_token`.
    pub page_token: Option<String>,
    /// Return ascending order.
    pub ascending: Option<bool>,
}

impl InboxFileListFilters {
    pub(crate) fn query(&self) -> Vec<(&'static str, String)> {
        QueryBuilder::new()
            .opt("path_prefix", self.path_prefix.as_ref())
            .opt("limit", self.limit.as_ref())
            .opt("page_token", self.page_token.as_ref())
            .opt("ascending", self.ascending.as_ref())
            .build()
    }
}
