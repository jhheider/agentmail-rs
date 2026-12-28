use crate::client::NoBody;
use crate::client::scope::{Addresses, Scoped};
use crate::{Error, types::*};

impl<S: Addresses> Scoped<'_, S> {
    /// GET `{scope}/addresses/availability`: whether `username` on `domain`
    /// can be claimed for a new inbox. `domain` defaults to `agentmail.to`
    /// when `None`. An unavailable address comes back
    /// [`AddressAvailability::available`] false with up to three suggested
    /// usernames. The check neither reserves the address nor checks inbox
    /// limits.
    pub async fn check_address_availability(
        &self,
        username: &str,
        domain: Option<&str>,
    ) -> Result<AddressAvailability, Error> {
        let mut query: Vec<(&str, String)> = vec![("username", username.to_string())];
        if let Some(domain) = domain {
            query.push(("domain", domain.to_string()));
        }
        self.client
            .request(
                reqwest::Method::GET,
                &format!("{}/addresses/availability", self.base()),
                &query,
                None::<&NoBody>,
            )
            .await
    }
}
