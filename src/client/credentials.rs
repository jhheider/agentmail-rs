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
}
