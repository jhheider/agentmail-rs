use crate::client::NoBody;
use crate::client::scope::{Browsers, Scoped};
use crate::{Error, types::*, util::urlish};
use serde::Serialize;

/// Browser sessions exist at every scope: org-wide, for one inbox, and for one
/// pod. Each scope lists and starts sessions under its own prefix.
impl<S: Browsers> Scoped<'_, S> {
    /// POST `{scope}/browsers`, start a browser session.
    pub async fn create_browser(&self, browser: CreateBrowser) -> Result<Browser, Error> {
        self.client
            .request(
                reqwest::Method::POST,
                &format!("{}/browsers", self.base()),
                &[],
                Some(&browser),
            )
            .await
    }

    /// GET `{scope}/browsers`, one page of sessions.
    pub async fn list_browsers(&self, filters: BrowserListFilters) -> Result<BrowserList, Error> {
        self.client
            .request(
                reqwest::Method::GET,
                &format!("{}/browsers", self.base()),
                &filters.query(),
                None::<&NoBody>,
            )
            .await
    }

    /// Every session matching `filters`, draining pagination.
    pub async fn list_all_browsers(
        &self,
        mut filters: BrowserListFilters,
    ) -> Result<Vec<BrowserItem>, Error> {
        let mut out = Vec::new();
        loop {
            let page = self.list_browsers(filters.clone()).await?;
            let next = page.next_page_token;
            out.extend(page.browsers);
            match next {
                Some(token) => filters.page_token = Some(token),
                None => return Ok(out),
            }
        }
    }

    /// GET `{scope}/browsers/{browser_id}`, including the session's
    /// `cdp_url` while it is active.
    pub async fn get_browser(&self, browser_id: &str) -> Result<Browser, Error> {
        self.client
            .request(
                reqwest::Method::GET,
                &format!("{}/browsers/{}", self.base(), urlish(browser_id)),
                &[],
                None::<&NoBody>,
            )
            .await
    }

    /// PATCH `{scope}/browsers/{browser_id}`, stop the session. Stopping is
    /// the only update the API accepts.
    pub async fn stop_browser(&self, browser_id: &str) -> Result<Browser, Error> {
        self.client
            .request(
                reqwest::Method::PATCH,
                &format!("{}/browsers/{}", self.base(), urlish(browser_id)),
                &[],
                Some(&StopBrowser { status: "stopped" }),
            )
            .await
    }
}

/// Request body for `stop_browser`; the API's only accepted transition.
#[derive(Serialize)]
struct StopBrowser {
    status: &'static str,
}
