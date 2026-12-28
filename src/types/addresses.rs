use serde::Deserialize;

/// Result of `check_address_availability`: whether an address can be claimed
/// for a new inbox, plus suggested alternative usernames when it cannot.
#[derive(Clone, Debug, Deserialize)]
pub struct AddressAvailability {
    /// Whether the address is available to claim at the time of the check.
    pub available: bool,
    /// Up to three alternative usernames on the same domain. Empty when the
    /// address is available or no alternatives were found.
    #[serde(default)]
    pub suggestions: Vec<String>,
}
