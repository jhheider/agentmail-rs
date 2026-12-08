use crate::client::NoBody;
use crate::client::scope::{AuditLogs, Scoped};
use crate::{Error, types::*};

impl<S: AuditLogs> Scoped<'_, S> {
    /// GET `{scope}/audit-logs`, one page of organization or pod audit logs.
    pub async fn list_audit_logs(
        &self,
        filters: AuditLogListFilters,
    ) -> Result<AuditLogList, Error> {
        self.client
            .request(
                reqwest::Method::GET,
                &format!("{}/audit-logs", self.base()),
                &filters.query(),
                None::<&NoBody>,
            )
            .await
    }

    /// Every audit log entry matching `filters`, draining pagination.
    pub async fn list_all_audit_logs(
        &self,
        mut filters: AuditLogListFilters,
    ) -> Result<Vec<AuditLog>, Error> {
        let mut out = Vec::new();
        loop {
            let page = self.list_audit_logs(filters.clone()).await?;
            let next = page.next_page_token;
            out.extend(page.audit_logs);
            match next {
                Some(token) => filters.page_token = Some(token),
                None => return Ok(out),
            }
        }
    }
}
