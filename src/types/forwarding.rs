use serde::{Deserialize, Serialize};

/// Forwarding configuration for an org/pod/inbox.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct ForwardingConfig {
    /// Addresses this level forwards to. `None` when the level sets nothing
    /// and inherits forwarding from the level above; `Some(vec![])` turns
    /// forwarding off at this level.
    #[serde(default)]
    pub destinations: Option<Vec<String>>,
    /// Addresses in `destinations` that receive nothing yet because they are
    /// not verified.
    #[serde(default)]
    pub unverified: Vec<String>,
}

/// Request body for replacing forwarding addresses.
#[derive(Clone, Debug, Default, Serialize)]
pub struct UpdateForwarding {
    /// Replacement address list (empty disables forwarding at this level).
    pub destinations: Vec<String>,
}

/// Request body for starting a forwarding verification.
#[derive(Clone, Debug, Serialize)]
pub struct CreateForwardingVerification {
    /// Email address to verify.
    pub destination: String,
}

/// Response from starting a forwarding verification.
#[derive(Clone, Debug, Deserialize)]
pub struct ForwardingVerification {
    /// Time at which the emailed code stops working (RFC 3339).
    pub expires_at: String,
}

/// Request body for confirming a forwarding verification.
#[derive(Clone, Debug, Serialize)]
pub struct ConfirmForwardingVerification {
    /// Email address being verified.
    pub destination: String,
    /// Confirmation code received by email (`XXXXX-XXXXX`).
    pub code: String,
}

/// Response from confirming a forwarding verification.
#[derive(Clone, Debug, Deserialize)]
pub struct ForwardingVerificationConfirmed {
    /// Time at which the address was verified (RFC 3339).
    pub verified_at: String,
}
