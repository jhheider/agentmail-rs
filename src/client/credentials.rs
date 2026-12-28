use crate::client::NoBody;
use crate::client::scope::{Credentials, Scoped};
use crate::{Error, types::*, util::urlish};

impl<S: Credentials> Scoped<'_, S> {
    /// POST `{scope}/credentials`, store or generate a credential.
    pub async fn create_credential(
        &self,
        credential: CreateCredential,
    ) -> Result<Credential, Error> {
        self.client
            .request(
                reqwest::Method::POST,
                &format!("{}/credentials", self.base()),
                &[],
                Some(&credential),
            )
            .await
    }

    /// GET `{scope}/credentials`, one page of stored credentials.
    pub async fn list_credentials(
        &self,
        filters: CredentialListFilters,
    ) -> Result<CredentialList, Error> {
        self.client
            .request(
                reqwest::Method::GET,
                &format!("{}/credentials", self.base()),
                &filters.query(),
                None::<&NoBody>,
            )
            .await
    }

    /// Every credential matching `filters`, draining pagination.
    pub async fn list_all_credentials(
        &self,
        mut filters: CredentialListFilters,
    ) -> Result<Vec<Credential>, Error> {
        let mut out = Vec::new();
        loop {
            let page = self.list_credentials(filters.clone()).await?;
            let next = page.next_page_token;
            out.extend(page.credentials);
            match next {
                Some(token) => filters.page_token = Some(token),
                None => return Ok(out),
            }
        }
    }

    /// GET `{scope}/credentials/search`, full-text search (`q` required).
    pub async fn search_credentials(
        &self,
        query: &str,
        page: Page,
    ) -> Result<CredentialList, Error> {
        let mut q = page.query();
        q.push(("q", query.to_string()));
        self.client
            .request(
                reqwest::Method::GET,
                &format!("{}/credentials/search", self.base()),
                &q,
                None::<&NoBody>,
            )
            .await
    }

    /// Every credential matching a search, draining pagination.
    pub async fn search_all_credentials(&self, query: &str) -> Result<Vec<Credential>, Error> {
        let mut out = Vec::new();
        let mut token = None;
        loop {
            let resp = self
                .search_credentials(
                    query,
                    Page {
                        limit: None,
                        page_token: token,
                    },
                )
                .await?;
            let next = resp.next_page_token;
            out.extend(resp.credentials);
            match next {
                Some(t) => token = Some(t),
                None => return Ok(out),
            }
        }
    }

    /// GET `{scope}/credentials/{credential_id}`.
    pub async fn get_credential(&self, credential_id: &str) -> Result<Credential, Error> {
        self.client
            .request(
                reqwest::Method::GET,
                &format!("{}/credentials/{}", self.base(), urlish(credential_id)),
                &[],
                None::<&NoBody>,
            )
            .await
    }

    /// PATCH `{scope}/credentials/{credential_id}`, update metadata.
    pub async fn update_credential(
        &self,
        credential_id: &str,
        update: UpdateCredential,
    ) -> Result<Credential, Error> {
        self.client
            .request(
                reqwest::Method::PATCH,
                &format!("{}/credentials/{}", self.base(), urlish(credential_id)),
                &[],
                Some(&update),
            )
            .await
    }

    /// DELETE `{scope}/credentials/{credential_id}`.
    pub async fn delete_credential(&self, credential_id: &str) -> Result<(), Error> {
        self.client
            .request(
                reqwest::Method::DELETE,
                &format!("{}/credentials/{}", self.base(), urlish(credential_id)),
                &[],
                None::<&NoBody>,
            )
            .await
    }

    /// POST `{scope}/credentials/{credential_id}/retrieve`, read secret
    /// material (password, TOTP code, or secret).
    pub async fn retrieve_credential(
        &self,
        credential_id: &str,
        req: RetrieveCredential,
    ) -> Result<RetrievedCredential, Error> {
        self.client
            .request(
                reqwest::Method::POST,
                &format!(
                    "{}/credentials/{}/retrieve",
                    self.base(),
                    urlish(credential_id)
                ),
                &[],
                Some(&req),
            )
            .await
    }

    /// POST `{scope}/credentials/{credential_id}/rotate`, replace or
    /// regenerate secret material.
    pub async fn rotate_credential(
        &self,
        credential_id: &str,
        req: RotateCredential,
    ) -> Result<Credential, Error> {
        self.client
            .request(
                reqwest::Method::POST,
                &format!(
                    "{}/credentials/{}/rotate",
                    self.base(),
                    urlish(credential_id)
                ),
                &[],
                Some(&req),
            )
            .await
    }

    /// POST `{scope}/credentials/{credential_id}/sign`, sign a payload using a
    /// `signing_key` credential.
    pub async fn sign_credential(
        &self,
        credential_id: &str,
        req: SignCredential,
    ) -> Result<SignCredentialResponse, Error> {
        self.client
            .request(
                reqwest::Method::POST,
                &format!("{}/credentials/{}/sign", self.base(), urlish(credential_id)),
                &[],
                Some(&req),
            )
            .await
    }

    /// POST `{scope}/credentials/{credential_id}/proxy`, execute an HTTP
    /// request with an `api_key` credential injected upstream.
    pub async fn proxy_credential(
        &self,
        credential_id: &str,
        req: ProxyCredential,
    ) -> Result<ProxyCredentialResponse, Error> {
        self.client
            .request(
                reqwest::Method::POST,
                &format!(
                    "{}/credentials/{}/proxy",
                    self.base(),
                    urlish(credential_id)
                ),
                &[],
                Some(&req),
            )
            .await
    }

    /// POST `{scope}/credentials/register`, register a new WebAuthn passkey.
    pub async fn register_passkey(
        &self,
        req: RegisterPasskey,
    ) -> Result<RegisterPasskeyResponse, Error> {
        self.client
            .request(
                reqwest::Method::POST,
                &format!("{}/credentials/register", self.base()),
                &[],
                Some(&req),
            )
            .await
    }

    /// POST `{scope}/credentials/assert`, sign in with an existing WebAuthn
    /// passkey.
    pub async fn assert_credential(
        &self,
        req: AssertCredential,
    ) -> Result<AssertCredentialResponse, Error> {
        self.client
            .request(
                reqwest::Method::POST,
                &format!("{}/credentials/assert", self.base()),
                &[],
                Some(&req),
            )
            .await
    }

    /// GET `{scope}/credentials/{credential_id}/mcp/prompts/list`, one page of
    /// the MCP server's prompts, for an `oauth` credential (Vault MCP).
    pub async fn list_credential_mcp_prompts(
        &self,
        credential_id: &str,
        cursor: Option<&str>,
    ) -> Result<McpPromptList, Error> {
        self.client
            .request(
                reqwest::Method::GET,
                &format!(
                    "{}/credentials/{}/mcp/prompts/list",
                    self.base(),
                    urlish(credential_id)
                ),
                &cursor_query(cursor),
                None::<&NoBody>,
            )
            .await
    }

    /// Every MCP prompt, draining `nextCursor` pagination.
    pub async fn list_all_credential_mcp_prompts(
        &self,
        credential_id: &str,
    ) -> Result<Vec<McpPrompt>, Error> {
        let mut out = Vec::new();
        let mut cursor = None;
        loop {
            let page = self
                .list_credential_mcp_prompts(credential_id, cursor.as_deref())
                .await?;
            let next = page.next_cursor;
            out.extend(page.prompts);
            match next {
                Some(c) => cursor = Some(c),
                None => return Ok(out),
            }
        }
    }

    /// GET `{scope}/credentials/{credential_id}/mcp/resources/list`, one page
    /// of the MCP server's resources.
    pub async fn list_credential_mcp_resources(
        &self,
        credential_id: &str,
        cursor: Option<&str>,
    ) -> Result<McpResourceList, Error> {
        self.client
            .request(
                reqwest::Method::GET,
                &format!(
                    "{}/credentials/{}/mcp/resources/list",
                    self.base(),
                    urlish(credential_id)
                ),
                &cursor_query(cursor),
                None::<&NoBody>,
            )
            .await
    }

    /// Every MCP resource, draining `nextCursor` pagination.
    pub async fn list_all_credential_mcp_resources(
        &self,
        credential_id: &str,
    ) -> Result<Vec<McpResource>, Error> {
        let mut out = Vec::new();
        let mut cursor = None;
        loop {
            let page = self
                .list_credential_mcp_resources(credential_id, cursor.as_deref())
                .await?;
            let next = page.next_cursor;
            out.extend(page.resources);
            match next {
                Some(c) => cursor = Some(c),
                None => return Ok(out),
            }
        }
    }

    /// GET `{scope}/credentials/{credential_id}/mcp/resources/templates/list`,
    /// one page of the MCP server's resource URI templates.
    pub async fn list_credential_mcp_resource_templates(
        &self,
        credential_id: &str,
        cursor: Option<&str>,
    ) -> Result<McpResourceTemplateList, Error> {
        self.client
            .request(
                reqwest::Method::GET,
                &format!(
                    "{}/credentials/{}/mcp/resources/templates/list",
                    self.base(),
                    urlish(credential_id)
                ),
                &cursor_query(cursor),
                None::<&NoBody>,
            )
            .await
    }

    /// Every MCP resource template, draining `nextCursor` pagination.
    pub async fn list_all_credential_mcp_resource_templates(
        &self,
        credential_id: &str,
    ) -> Result<Vec<McpResourceTemplate>, Error> {
        let mut out = Vec::new();
        let mut cursor = None;
        loop {
            let page = self
                .list_credential_mcp_resource_templates(credential_id, cursor.as_deref())
                .await?;
            let next = page.next_cursor;
            out.extend(page.resource_templates);
            match next {
                Some(c) => cursor = Some(c),
                None => return Ok(out),
            }
        }
    }

    /// GET `{scope}/credentials/{credential_id}/mcp/tools/list`, one page of
    /// the MCP server's tools.
    pub async fn list_credential_mcp_tools(
        &self,
        credential_id: &str,
        cursor: Option<&str>,
    ) -> Result<McpToolList, Error> {
        self.client
            .request(
                reqwest::Method::GET,
                &format!(
                    "{}/credentials/{}/mcp/tools/list",
                    self.base(),
                    urlish(credential_id)
                ),
                &cursor_query(cursor),
                None::<&NoBody>,
            )
            .await
    }

    /// Every MCP tool, draining `nextCursor` pagination.
    pub async fn list_all_credential_mcp_tools(
        &self,
        credential_id: &str,
    ) -> Result<Vec<McpTool>, Error> {
        let mut out = Vec::new();
        let mut cursor = None;
        loop {
            let page = self
                .list_credential_mcp_tools(credential_id, cursor.as_deref())
                .await?;
            let next = page.next_cursor;
            out.extend(page.tools);
            match next {
                Some(c) => cursor = Some(c),
                None => return Ok(out),
            }
        }
    }

    /// POST `{scope}/credentials/{credential_id}/mcp/prompts/get`, render an
    /// MCP prompt with the given arguments.
    pub async fn get_credential_mcp_prompt(
        &self,
        credential_id: &str,
        req: GetMcpPrompt,
    ) -> Result<McpPromptResponse, Error> {
        self.client
            .request(
                reqwest::Method::POST,
                &format!(
                    "{}/credentials/{}/mcp/prompts/get",
                    self.base(),
                    urlish(credential_id)
                ),
                &[],
                Some(&req),
            )
            .await
    }

    /// POST `{scope}/credentials/{credential_id}/mcp/resources/read`, read an
    /// MCP resource by URI.
    pub async fn read_credential_mcp_resource(
        &self,
        credential_id: &str,
        req: ReadMcpResource,
    ) -> Result<McpResourceRead, Error> {
        self.client
            .request(
                reqwest::Method::POST,
                &format!(
                    "{}/credentials/{}/mcp/resources/read",
                    self.base(),
                    urlish(credential_id)
                ),
                &[],
                Some(&req),
            )
            .await
    }

    /// POST `{scope}/credentials/{credential_id}/mcp/tools/call`, call an MCP
    /// tool with JSON arguments.
    pub async fn call_credential_mcp_tool(
        &self,
        credential_id: &str,
        req: CallMcpTool,
    ) -> Result<McpToolResult, Error> {
        self.client
            .request(
                reqwest::Method::POST,
                &format!(
                    "{}/credentials/{}/mcp/tools/call",
                    self.base(),
                    urlish(credential_id)
                ),
                &[],
                Some(&req),
            )
            .await
    }
}

/// Query pairs for an optional MCP `cursor` parameter.
fn cursor_query(cursor: Option<&str>) -> Vec<(&'static str, String)> {
    match cursor {
        Some(c) => vec![("cursor", c.to_string())],
        None => Vec::new(),
    }
}
