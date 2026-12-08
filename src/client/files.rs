use crate::client::NoBody;
use crate::client::scope::{InboxScope, Scoped};
use crate::{Error, types::*, util::urlish};

/// Files exist within an inbox, so these methods live on `client.inbox(id)`.
impl Scoped<'_, InboxScope<'_>> {
    /// POST `/v0/inboxes/{inbox_id}/files`, register a file and get presigned
    /// upload instructions.
    pub async fn create_file(
        &self,
        file: CreateInboxFile,
    ) -> Result<CreateInboxFileResponse, Error> {
        self.client
            .request(
                reqwest::Method::POST,
                &format!("{}/files", self.base()),
                &[],
                Some(&file),
            )
            .await
    }

    /// GET `/v0/inboxes/{inbox_id}/files`, one page of files in path order.
    pub async fn list_files(&self, filters: InboxFileListFilters) -> Result<InboxFileList, Error> {
        self.client
            .request(
                reqwest::Method::GET,
                &format!("{}/files", self.base()),
                &filters.query(),
                None::<&NoBody>,
            )
            .await
    }

    /// Every file matching `filters`, draining pagination.
    pub async fn list_all_files(
        &self,
        mut filters: InboxFileListFilters,
    ) -> Result<Vec<InboxFile>, Error> {
        let mut out = Vec::new();
        loop {
            let page = self.list_files(filters.clone()).await?;
            let next = page.next_page_token;
            out.extend(page.files);
            match next {
                Some(token) => filters.page_token = Some(token),
                None => return Ok(out),
            }
        }
    }

    /// GET `/v0/inboxes/{inbox_id}/files/{file_id}`, fetch file metadata and a
    /// presigned `download_url`.
    pub async fn get_file(&self, file_id: &str) -> Result<InboxFile, Error> {
        self.client
            .request(
                reqwest::Method::GET,
                &format!("{}/files/{}", self.base(), urlish(file_id)),
                &[],
                None::<&NoBody>,
            )
            .await
    }

    /// DELETE `/v0/inboxes/{inbox_id}/files/{file_id}`.
    pub async fn delete_file(&self, file_id: &str) -> Result<(), Error> {
        self.client
            .request(
                reqwest::Method::DELETE,
                &format!("{}/files/{}", self.base(), urlish(file_id)),
                &[],
                None::<&NoBody>,
            )
            .await
    }

    /// POST `/v0/inboxes/{inbox_id}/files/{file_id}/complete`, mark an
    /// uploaded file ready after PUTting bytes to `upload.url`.
    pub async fn complete_file(&self, file_id: &str) -> Result<InboxFile, Error> {
        self.client
            .request(
                reqwest::Method::POST,
                &format!("{}/files/{}/complete", self.base(), urlish(file_id)),
                &[],
                None::<&NoBody>,
            )
            .await
    }
}
