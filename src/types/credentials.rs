use crate::util::QueryBuilder;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Kind of stored credential.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CredentialType {
    /// Username/password credential.
    Password,
    /// Time-based one-time password seed.
    Totp,
    /// Opaque secret string.
    Secret,
    /// Asymmetric signing key (`ECDSA_SHA_256` or `ED25519`).
    SigningKey,
    /// WebAuthn passkey.
    Passkey,
    /// API key used with `proxy_credential`.
    ApiKey,
    /// OAuth-authorized connection to a remote resource.
    #[serde(rename = "oauth")]
    OAuth,
    /// A credential type this client version does not recognize.
    #[serde(other)]
    Unknown,
}

/// Status of an `oauth` credential's authorization.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OAuthStatus {
    /// The user has not finished authorizing yet.
    Pending,
    /// Authorized and usable.
    Active,
    /// The grant expired or was revoked; the user must authorize again.
    NeedsReauth,
    /// A status this client version does not recognize.
    #[serde(other)]
    Unknown,
}

/// Asymmetric signing algorithm for `signing_key` credentials.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SigningAlgorithm {
    /// ECDSA with P-256 and SHA-256.
    #[serde(rename = "ECDSA_SHA_256")]
    EcdsaSha256,
    /// Ed25519 signature.
    #[serde(rename = "ED25519")]
    Ed25519,
    /// An algorithm this client version does not recognize.
    #[serde(other)]
    Unknown,
}

/// Hash algorithm for `totp` credentials.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TotpAlgorithm {
    /// HMAC-SHA1.
    #[serde(rename = "SHA1")]
    Sha1,
    /// HMAC-SHA256.
    #[serde(rename = "SHA256")]
    Sha256,
    /// HMAC-SHA512.
    #[serde(rename = "SHA512")]
    Sha512,
    /// An algorithm this client version does not recognize.
    #[serde(other)]
    Unknown,
}

/// HTTP method for `proxy_credential`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ProxyMethod {
    /// HTTP GET.
    Get,
    /// HTTP POST.
    Post,
    /// HTTP PUT.
    Put,
    /// HTTP PATCH.
    Patch,
    /// HTTP DELETE.
    Delete,
}

/// Encoding of `ProxyCredentialResponse::body`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProxyBodyEncoding {
    /// Body is UTF-8 text.
    Utf8,
    /// Body is base64-encoded binary.
    Base64,
    /// An encoding this client version does not recognize.
    #[serde(other)]
    Unknown,
}

/// Where an `api_key` credential injects its secret during `proxy_credential`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiKeyAuth {
    /// Injection location (`header` or `query`).
    #[serde(rename = "in")]
    pub location: String,
    /// Header or query parameter name.
    pub name: String,
    /// Optional header value prefix (e.g. `"Bearer "`), for `location == "header"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
}

impl ApiKeyAuth {
    /// Inject the API key in an HTTP header.
    pub fn header(name: impl Into<String>, prefix: Option<String>) -> Self {
        Self {
            location: "header".to_string(),
            name: name.into(),
            prefix,
        }
    }

    /// Inject the API key in a query parameter.
    pub fn query(name: impl Into<String>) -> Self {
        Self {
            location: "query".to_string(),
            name: name.into(),
            prefix: None,
        }
    }
}

/// TOTP generator parameters.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TotpSettings {
    /// Hash algorithm.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub algorithm: Option<TotpAlgorithm>,
    /// Code length in digits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub digits: Option<i64>,
    /// Time step in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period: Option<i64>,
    /// Issuer label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issuer: Option<String>,
}

/// User metadata attached to a stored credential.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct CredentialUser {
    /// User identifier, when present (e.g. passkey user handle).
    #[serde(default)]
    pub id: Option<String>,
    /// Username or email.
    #[serde(default)]
    pub name: Option<String>,
    /// Human-readable display name.
    #[serde(default)]
    pub display_name: Option<String>,
}

/// User metadata for creating a `password` credential.
#[derive(Clone, Debug, Default, Serialize)]
pub struct PasswordUser {
    /// Username or email.
    pub name: String,
    /// Optional display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

/// User metadata for creating a `totp` credential.
#[derive(Clone, Debug, Default, Serialize)]
pub struct TotpUser {
    /// Username or email.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Optional display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

/// Relying party metadata on a passkey credential.
#[derive(Clone, Debug, Deserialize)]
pub struct CredentialRp {
    /// Relying party identifier.
    pub id: String,
    /// Relying party display name.
    #[serde(default)]
    pub name: Option<String>,
}

/// Public key material for `signing_key` or `passkey` credentials.
#[derive(Clone, Debug, Deserialize)]
pub struct CredentialPublicKey {
    /// Key algorithm name.
    pub algorithm: String,
    /// Public key in JWK format.
    pub jwk: serde_json::Value,
    /// WebAuthn credential id, when applicable.
    #[serde(default)]
    pub webauthn_id: Option<String>,
}

/// A stored credential, as returned by `create_credential`, `get_credential`,
/// `list_credentials`, `update_credential`, and `rotate_credential`.
#[derive(Clone, Debug, Deserialize)]
pub struct Credential {
    /// Unique credential id.
    pub credential_id: String,
    /// Owning organization id.
    pub organization_id: String,
    /// Owning pod id, when scoped to a pod.
    #[serde(default)]
    pub pod_id: Option<String>,
    /// Owning inbox id, when scoped to an inbox.
    #[serde(default)]
    pub inbox_id: Option<String>,
    /// Caller-supplied idempotency/reference id.
    #[serde(default)]
    pub client_id: Option<String>,
    /// Kind of credential.
    #[serde(rename = "type")]
    pub credential_type: CredentialType,
    /// Human-readable label.
    #[serde(default)]
    pub name: Option<String>,
    /// Origin URLs or domains associated with the credential.
    #[serde(default)]
    pub origins: Vec<String>,
    /// The resource an `oauth` credential authorizes (e.g. an MCP server URL).
    #[serde(default)]
    pub resource: Option<String>,
    /// OAuth authorization status (`pending`, `active`, `needs_reauth`).
    #[serde(default)]
    pub status: Option<OAuthStatus>,
    /// Scopes the user granted, on an `oauth` credential.
    #[serde(default)]
    pub granted_scopes: Vec<String>,
    /// Where the user completes consent, while the credential is pending.
    #[serde(default)]
    pub authorization_url: Option<String>,
    /// When the authorization URL stops working (RFC 3339).
    #[serde(default)]
    pub authorization_expires_at: Option<String>,
    /// Associated user metadata.
    #[serde(default)]
    pub user: Option<CredentialUser>,
    /// Relying party metadata (passkeys).
    #[serde(default)]
    pub rp: Option<CredentialRp>,
    /// TOTP parameters (`totp` credentials).
    #[serde(default)]
    pub totp: Option<TotpSettings>,
    /// API key injection configuration (`api_key` credentials).
    #[serde(default)]
    pub auth: Option<ApiKeyAuth>,
    /// Expiration timestamp (RFC 3339), when set.
    #[serde(default)]
    pub expires_at: Option<String>,
    /// Creation timestamp (RFC 3339).
    #[serde(default)]
    pub created_at: Option<String>,
    /// Last-update timestamp (RFC 3339).
    #[serde(default)]
    pub updated_at: Option<String>,
    /// Public key metadata, when applicable.
    #[serde(default)]
    pub public_key: Option<CredentialPublicKey>,
    /// Opaque key material the API attaches to the credential, when it
    /// returns any.
    #[serde(default)]
    pub key: Option<String>,
    /// Credential version counter (absent on list items).
    #[serde(default)]
    pub version: Option<u64>,
    /// Number of times the credential has been used (absent on list items).
    #[serde(default)]
    pub use_count: Option<u64>,
    /// Last time the credential was used (RFC 3339; absent on list items).
    #[serde(default)]
    pub last_used_at: Option<String>,
}

/// One page of credentials from `list_credentials`.
#[derive(Clone, Debug, Deserialize)]
pub struct CredentialList {
    /// Total credentials matched.
    pub count: u64,
    /// Page size limit used for the query.
    #[serde(default)]
    pub limit: Option<u32>,
    /// Cursor for the next page; `None` on the last page.
    #[serde(default)]
    pub next_page_token: Option<String>,
    /// This page of credentials.
    #[serde(default)]
    pub credentials: Vec<Credential>,
}

/// Filters and pagination for `list_credentials` and `list_all_credentials`.
#[derive(Clone, Debug, Default)]
pub struct CredentialListFilters {
    /// Maximum items per page.
    pub limit: Option<u32>,
    /// Cursor from a previous response's `next_page_token`.
    pub page_token: Option<String>,
    /// Return oldest first instead of newest first.
    pub ascending: Option<bool>,
    /// Filter by origin.
    pub origin: Option<String>,
    /// Filter by WebAuthn relying party id.
    pub rp_id: Option<String>,
    /// Filter by site.
    pub site: Option<String>,
    /// Filter by credential name.
    pub name: Option<String>,
}

impl CredentialListFilters {
    pub(crate) fn query(&self) -> Vec<(&'static str, String)> {
        QueryBuilder::new()
            .opt("limit", self.limit.as_ref())
            .opt("page_token", self.page_token.as_ref())
            .opt("ascending", self.ascending.as_ref())
            .opt("origin", self.origin.as_ref())
            .opt("rp_id", self.rp_id.as_ref())
            .opt("site", self.site.as_ref())
            .opt("name", self.name.as_ref())
            .build()
    }
}

/// Request body for `create_credential`.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CreateCredential {
    /// Store (or generate) a username/password credential.
    Password {
        /// Human-readable label.
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// Optional lookup alias for the credential.
        #[serde(skip_serializing_if = "Option::is_none")]
        key: Option<String>,
        /// Caller-supplied idempotency/reference id.
        #[serde(skip_serializing_if = "Option::is_none")]
        client_id: Option<String>,
        /// Origin URLs or domains the credential is associated with.
        origins: Vec<String>,
        /// Username metadata.
        user: PasswordUser,
        /// Password value (omit to let the vault generate one).
        #[serde(skip_serializing_if = "Option::is_none")]
        password: Option<String>,
        /// Optional expiration timestamp (RFC 3339).
        #[serde(skip_serializing_if = "Option::is_none")]
        expires_at: Option<String>,
    },
    /// Store a TOTP seed or `otpauth://` URI.
    Totp {
        /// Human-readable label.
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// Optional lookup alias for the credential.
        #[serde(skip_serializing_if = "Option::is_none")]
        key: Option<String>,
        /// Caller-supplied idempotency/reference id.
        #[serde(skip_serializing_if = "Option::is_none")]
        client_id: Option<String>,
        /// Origin URLs or domains the credential is associated with.
        origins: Vec<String>,
        /// Base32 TOTP secret seed.
        #[serde(skip_serializing_if = "Option::is_none")]
        seed: Option<String>,
        /// Full `otpauth://` URI.
        #[serde(skip_serializing_if = "Option::is_none")]
        otpauth_uri: Option<String>,
        /// TOTP generator settings.
        #[serde(skip_serializing_if = "Option::is_none")]
        totp: Option<TotpSettings>,
        /// Optional user metadata.
        #[serde(skip_serializing_if = "Option::is_none")]
        user: Option<TotpUser>,
    },
    /// Store an opaque secret value.
    Secret {
        /// Human-readable label.
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// Optional lookup alias for the credential.
        #[serde(skip_serializing_if = "Option::is_none")]
        key: Option<String>,
        /// Caller-supplied idempotency/reference id.
        #[serde(skip_serializing_if = "Option::is_none")]
        client_id: Option<String>,
        /// Origin URLs or domains the credential is associated with.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        origins: Vec<String>,
        /// Secret value to store.
        value: String,
        /// Optional expiration timestamp (RFC 3339).
        #[serde(skip_serializing_if = "Option::is_none")]
        expires_at: Option<String>,
    },
    /// Store or generate an asymmetric signing key.
    SigningKey {
        /// Human-readable label.
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// Optional lookup alias for the credential.
        #[serde(skip_serializing_if = "Option::is_none")]
        key: Option<String>,
        /// Caller-supplied idempotency/reference id.
        #[serde(skip_serializing_if = "Option::is_none")]
        client_id: Option<String>,
        /// Origin URLs or domains the credential is associated with.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        origins: Vec<String>,
        /// Signing algorithm.
        algorithm: SigningAlgorithm,
        /// Optional private key material (omit to generate in-vault).
        #[serde(skip_serializing_if = "Option::is_none")]
        private_key: Option<String>,
        /// Optional expiration timestamp (RFC 3339).
        #[serde(skip_serializing_if = "Option::is_none")]
        expires_at: Option<String>,
    },
    /// Store an API key for authenticated HTTP proxying.
    ApiKey {
        /// Human-readable label.
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// Optional lookup alias for the credential.
        #[serde(skip_serializing_if = "Option::is_none")]
        key: Option<String>,
        /// Caller-supplied idempotency/reference id.
        #[serde(skip_serializing_if = "Option::is_none")]
        client_id: Option<String>,
        /// Origin URLs or domains the credential is associated with.
        origins: Vec<String>,
        /// API key secret value.
        value: String,
        /// How the proxy injects the API key.
        auth: ApiKeyAuth,
        /// Optional expiration timestamp (RFC 3339).
        #[serde(skip_serializing_if = "Option::is_none")]
        expires_at: Option<String>,
    },
    /// Start an OAuth connection to a remote resource (e.g. an MCP server).
    /// The response carries the `authorization_url` to send the user to.
    #[serde(rename = "oauth")]
    OAuth {
        /// Human-readable label.
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// Optional lookup alias for the credential.
        #[serde(skip_serializing_if = "Option::is_none")]
        key: Option<String>,
        /// The OAuth resource to authorize against.
        resource: String,
        /// Scopes to request.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        scopes: Vec<String>,
        /// Optional expiration timestamp (RFC 3339).
        #[serde(skip_serializing_if = "Option::is_none")]
        expires_at: Option<String>,
    },
}

/// User fields updated via `UpdateCredential`.
#[derive(Clone, Debug, Default, Serialize)]
pub struct UpdateCredentialUser {
    /// Updated username.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Updated display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

/// Relying party fields updated via `UpdateCredential`.
#[derive(Clone, Debug, Default, Serialize)]
pub struct UpdateCredentialRp {
    /// Updated relying party display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// TOTP fields updated via `UpdateCredential`.
#[derive(Clone, Debug, Default, Serialize)]
pub struct UpdateCredentialTotp {
    /// Updated TOTP issuer label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issuer: Option<String>,
}

/// Request body for `update_credential`. Fields left `None` stay unchanged.
#[derive(Clone, Debug, Default, Serialize)]
pub struct UpdateCredential {
    /// Replace all associated origin URLs or domains.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub origins: Vec<String>,
    /// Origins to add to the credential's set.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub add_origins: Vec<String>,
    /// Origins to remove from the credential's set.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub remove_origins: Vec<String>,
    /// Updated credential label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Updated user metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<UpdateCredentialUser>,
    /// Updated relying party metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rp: Option<UpdateCredentialRp>,
    /// Updated TOTP metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub totp: Option<UpdateCredentialTotp>,
    /// Updated expiration timestamp (RFC 3339).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
}

/// Request body for `rotate_credential`.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RotateCredential {
    /// Rotate a `password` credential (omit `password` to generate one).
    Password {
        /// New password value.
        #[serde(skip_serializing_if = "Option::is_none")]
        password: Option<String>,
        /// New expiration timestamp (RFC 3339).
        #[serde(skip_serializing_if = "Option::is_none")]
        expires_at: Option<String>,
    },
    /// Rotate a `totp` credential.
    Totp {
        /// New base32 seed.
        #[serde(skip_serializing_if = "Option::is_none")]
        seed: Option<String>,
        /// New `otpauth://` URI.
        #[serde(skip_serializing_if = "Option::is_none")]
        otpauth_uri: Option<String>,
        /// New TOTP settings.
        #[serde(skip_serializing_if = "Option::is_none")]
        totp: Option<TotpSettings>,
    },
    /// Rotate a `secret` credential.
    Secret {
        /// New secret value.
        value: String,
        /// New expiration timestamp (RFC 3339).
        #[serde(skip_serializing_if = "Option::is_none")]
        expires_at: Option<String>,
    },
    /// Rotate a `signing_key` credential (omit `private_key` to generate).
    SigningKey {
        /// New private key material.
        #[serde(skip_serializing_if = "Option::is_none")]
        private_key: Option<String>,
        /// New expiration timestamp (RFC 3339).
        #[serde(skip_serializing_if = "Option::is_none")]
        expires_at: Option<String>,
    },
    /// Rotate an `api_key` credential.
    ApiKey {
        /// New API key secret value.
        value: String,
        /// New expiration timestamp (RFC 3339).
        #[serde(skip_serializing_if = "Option::is_none")]
        expires_at: Option<String>,
    },
}

/// Request body for `retrieve_credential`.
#[derive(Clone, Debug, Default, Serialize)]
pub struct RetrieveCredential {
    /// Expected origin check, when verifying against a site origin.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
}

/// Retrieved secret material from `retrieve_credential`. Modeled flat so
/// password, TOTP code, and secret responses decode uniformly.
#[derive(Clone, Debug, Deserialize)]
pub struct RetrievedCredential {
    /// Credential kind (`password`, `totp`, or `secret`).
    #[serde(rename = "type")]
    pub credential_type: CredentialType,
    /// Associated user (`password` credentials).
    #[serde(default)]
    pub user: Option<CredentialUser>,
    /// Retrieved password (`password` credentials).
    #[serde(default)]
    pub password: Option<String>,
    /// Generated TOTP code (`totp` credentials).
    #[serde(default)]
    pub code: Option<String>,
    /// When the generated TOTP code expires (RFC 3339; `totp` credentials).
    #[serde(default)]
    pub expires_at: Option<String>,
    /// Retrieved secret value (`secret` credentials).
    #[serde(default)]
    pub value: Option<String>,
}

/// Request body for `sign_credential`.
#[derive(Clone, Debug, Serialize)]
pub struct SignCredential {
    /// Base64-encoded or string payload to sign.
    pub data: String,
}

/// Response from `sign_credential`.
#[derive(Clone, Debug, Deserialize)]
pub struct SignCredentialResponse {
    /// Credential kind (`signing_key`).
    #[serde(rename = "type")]
    pub credential_type: CredentialType,
    /// Computed signature.
    pub signature: String,
    /// Signing algorithm used.
    pub algorithm: SigningAlgorithm,
    /// Credential version that produced the signature.
    pub version: u64,
}

/// Request body for `proxy_credential`.
#[derive(Clone, Debug, Serialize)]
pub struct ProxyCredential {
    /// HTTP method (`GET` when omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<ProxyMethod>,
    /// Target URL to call with the injected credential.
    pub url: String,
    /// Extra headers to forward upstream.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub headers: BTreeMap<String, String>,
    /// Optional request body.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

/// Response from `proxy_credential`.
#[derive(Clone, Debug, Deserialize)]
pub struct ProxyCredentialResponse {
    /// Upstream HTTP status code.
    pub status: u16,
    /// Upstream response headers.
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    /// Upstream response body.
    pub body: String,
    /// Encoding of `body` (`utf8` or `base64`).
    pub body_encoding: ProxyBodyEncoding,
}

/// WebAuthn relying party entity in passkey creation options.
#[derive(Clone, Debug, Default, Serialize)]
pub struct PublicKeyCredentialRpEntity {
    /// Relying party identifier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Relying party display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// WebAuthn user entity in passkey creation options.
#[derive(Clone, Debug, Default, Serialize)]
pub struct PublicKeyCredentialUserEntity {
    /// User handle (base64url).
    pub id: String,
    /// Username or email.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Human-readable display name.
    #[serde(rename = "displayName", skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

/// WebAuthn algorithm parameter entry.
#[derive(Clone, Debug, Serialize)]
pub struct PublicKeyCredentialParameters {
    /// Credential type (e.g. `"public-key"`).
    #[serde(rename = "type")]
    pub kind: String,
    /// COSE algorithm identifier (e.g. `-7` for ES256).
    pub alg: i64,
}

/// WebAuthn credential descriptor.
#[derive(Clone, Debug, Default, Serialize)]
pub struct PublicKeyCredentialDescriptor {
    /// Credential id (base64url).
    pub id: String,
    /// Credential type (e.g. `"public-key"`).
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Supported transports.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub transports: Vec<String>,
}

/// WebAuthn `PublicKeyCredentialCreationOptions` passed to `register_passkey`.
#[derive(Clone, Debug, Default, Serialize)]
pub struct PublicKeyCredentialCreationOptions {
    /// Relying party details.
    pub rp: PublicKeyCredentialRpEntity,
    /// User details.
    pub user: PublicKeyCredentialUserEntity,
    /// Registration challenge (base64url).
    pub challenge: String,
    /// Supported algorithms.
    #[serde(rename = "pubKeyCredParams", skip_serializing_if = "Vec::is_empty")]
    pub pub_key_cred_params: Vec<PublicKeyCredentialParameters>,
    /// Existing credentials to exclude.
    #[serde(rename = "excludeCredentials", skip_serializing_if = "Vec::is_empty")]
    pub exclude_credentials: Vec<PublicKeyCredentialDescriptor>,
    /// Optional WebAuthn client extensions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extensions: Option<serde_json::Value>,
}

/// Request body for `register_passkey`.
#[derive(Clone, Debug, Serialize)]
pub struct RegisterPasskey {
    /// Human-readable label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Caller-supplied idempotency/reference id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// Target origin URL.
    pub origin: String,
    /// WebAuthn creation options from the relying party.
    pub options: PublicKeyCredentialCreationOptions,
}

/// WebAuthn `AuthenticatorAttestationResponse` returned by `register_passkey`.
#[derive(Clone, Debug, Deserialize)]
pub struct AuthenticatorAttestationResponse {
    /// Base64url clientDataJSON.
    #[serde(rename = "clientDataJSON")]
    pub client_data_json: String,
    /// Base64url attestationObject.
    #[serde(rename = "attestationObject")]
    pub attestation_object: String,
    /// Base64url authenticatorData.
    #[serde(rename = "authenticatorData")]
    pub authenticator_data: String,
    /// Base64url SPKI public key.
    #[serde(rename = "publicKey")]
    pub public_key: String,
    /// COSE algorithm identifier.
    #[serde(rename = "publicKeyAlgorithm")]
    pub public_key_algorithm: i64,
    /// Credential transports.
    #[serde(default)]
    pub transports: Vec<String>,
}

/// WebAuthn registration payload returned by `register_passkey`.
#[derive(Clone, Debug, Deserialize)]
pub struct PasskeyRegistrationResponse {
    /// Credential identifier.
    pub id: String,
    /// Raw credential identifier (base64url).
    #[serde(rename = "rawId")]
    pub raw_id: String,
    /// Credential type (`"public-key"`).
    #[serde(rename = "type")]
    pub kind: String,
    /// Attestation response.
    pub response: AuthenticatorAttestationResponse,
    /// Authenticator attachment (`"platform"`).
    #[serde(rename = "authenticatorAttachment")]
    pub authenticator_attachment: String,
    /// Client extension outputs.
    #[serde(rename = "clientExtensionResults", default)]
    pub client_extension_results: serde_json::Value,
}

/// Response from `register_passkey`.
#[derive(Clone, Debug, Deserialize)]
pub struct RegisterPasskeyResponse {
    /// The newly stored passkey credential.
    pub credential: Credential,
    /// The signed WebAuthn registration response to submit to the relying party.
    pub registration: PasskeyRegistrationResponse,
}

/// WebAuthn `PublicKeyCredentialRequestOptions` passed to `assert_credential`.
#[derive(Clone, Debug, Default, Serialize)]
pub struct PublicKeyCredentialRequestOptions {
    /// Authentication challenge (base64url).
    pub challenge: String,
    /// Relying party identifier.
    #[serde(rename = "rpId", skip_serializing_if = "Option::is_none")]
    pub rp_id: Option<String>,
    /// Allowed credentials.
    #[serde(rename = "allowCredentials", skip_serializing_if = "Vec::is_empty")]
    pub allow_credentials: Vec<PublicKeyCredentialDescriptor>,
}

/// Request body for `assert_credential`.
#[derive(Clone, Debug, Serialize)]
pub struct AssertCredential {
    /// Target origin URL.
    pub origin: String,
    /// WebAuthn request options from the relying party.
    pub options: PublicKeyCredentialRequestOptions,
    /// Specific credential id to assert with, when known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credential_id: Option<String>,
}

/// WebAuthn `AuthenticatorAssertionResponse` returned by `assert_credential`.
#[derive(Clone, Debug, Deserialize)]
pub struct AuthenticatorAssertionResponse {
    /// Base64url clientDataJSON.
    #[serde(rename = "clientDataJSON")]
    pub client_data_json: String,
    /// Base64url authenticatorData.
    #[serde(rename = "authenticatorData")]
    pub authenticator_data: String,
    /// Base64url assertion signature.
    pub signature: String,
    /// Optional base64url user handle.
    #[serde(rename = "userHandle", default)]
    pub user_handle: Option<String>,
}

/// WebAuthn authentication payload returned by `assert_credential`.
#[derive(Clone, Debug, Deserialize)]
pub struct PasskeyAuthenticationResponse {
    /// Credential identifier.
    pub id: String,
    /// Raw credential identifier (base64url).
    #[serde(rename = "rawId")]
    pub raw_id: String,
    /// Credential type (`"public-key"`).
    #[serde(rename = "type")]
    pub kind: String,
    /// Assertion response.
    pub response: AuthenticatorAssertionResponse,
    /// Authenticator attachment (`"platform"`).
    #[serde(rename = "authenticatorAttachment")]
    pub authenticator_attachment: String,
    /// Client extension outputs.
    #[serde(rename = "clientExtensionResults", default)]
    pub client_extension_results: serde_json::Value,
}

/// Response from `assert_credential`.
#[derive(Clone, Debug, Deserialize)]
pub struct AssertCredentialResponse {
    /// Id of the passkey credential used.
    pub credential_id: String,
    /// The signed WebAuthn assertion response to submit to the relying party.
    pub assertion: PasskeyAuthenticationResponse,
}

/// A prompt exposed by an MCP server through an `oauth` credential
/// (Vault MCP).
#[derive(Clone, Debug, Deserialize)]
pub struct McpPrompt {
    /// Prompt name.
    pub name: String,
    /// Human-readable title.
    #[serde(default)]
    pub title: Option<String>,
    /// What the prompt does.
    #[serde(default)]
    pub description: Option<String>,
    /// Arguments the prompt accepts.
    #[serde(default)]
    pub arguments: Vec<McpPromptArgument>,
}

/// One argument accepted by an MCP prompt.
#[derive(Clone, Debug, Deserialize)]
pub struct McpPromptArgument {
    /// Argument name.
    pub name: String,
    /// What the argument is for.
    #[serde(default)]
    pub description: Option<String>,
    /// Whether the argument must be supplied.
    #[serde(default)]
    pub required: Option<bool>,
}

/// One page of MCP prompts from `list_credential_mcp_prompts`.
#[derive(Clone, Debug, Deserialize)]
pub struct McpPromptList {
    /// This page of prompts.
    #[serde(default)]
    pub prompts: Vec<McpPrompt>,
    /// Cursor for the next page; `None` on the last page.
    #[serde(default, rename = "nextCursor")]
    pub next_cursor: Option<String>,
}

/// Role of an MCP prompt message.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum McpPromptRole {
    /// User-role message.
    User,
    /// Assistant-role message.
    Assistant,
    /// A role this client version does not recognize.
    #[serde(other)]
    Unknown,
}

/// A content block in an MCP prompt message or tool result.
#[derive(Clone, Debug, Deserialize)]
pub struct McpContent {
    /// Content type (e.g. `text`).
    #[serde(rename = "type")]
    pub content_type: String,
    /// Text content.
    #[serde(default)]
    pub text: Option<String>,
    /// Base64-encoded binary content.
    #[serde(default)]
    pub data: Option<String>,
    /// MIME type of the content.
    #[serde(default, rename = "mimeType")]
    pub mime_type: Option<String>,
    /// URI the content refers to.
    #[serde(default)]
    pub uri: Option<String>,
    /// Embedded resource payload.
    #[serde(default)]
    pub resource: Option<serde_json::Value>,
}

/// One message of an MCP prompt, from `get_credential_mcp_prompt`.
#[derive(Clone, Debug, Deserialize)]
pub struct McpPromptMessage {
    /// Message role.
    pub role: McpPromptRole,
    /// Message content.
    pub content: McpContent,
}

/// Request body for `get_credential_mcp_prompt`.
#[derive(Clone, Debug, Default, Serialize)]
pub struct GetMcpPrompt {
    /// Prompt name.
    pub name: String,
    /// Prompt argument values, keyed by argument name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub arguments: BTreeMap<String, String>,
}

/// Response from `get_credential_mcp_prompt`.
#[derive(Clone, Debug, Deserialize)]
pub struct McpPromptResponse {
    /// Description of the prompt.
    #[serde(default)]
    pub description: Option<String>,
    /// The prompt's messages.
    #[serde(default)]
    pub messages: Vec<McpPromptMessage>,
}

/// A resource exposed by an MCP server through an `oauth` credential.
#[derive(Clone, Debug, Deserialize)]
pub struct McpResource {
    /// Resource URI.
    pub uri: String,
    /// Resource name.
    pub name: String,
    /// Human-readable title.
    #[serde(default)]
    pub title: Option<String>,
    /// What the resource contains.
    #[serde(default)]
    pub description: Option<String>,
    /// MIME type of the resource.
    #[serde(default, rename = "mimeType")]
    pub mime_type: Option<String>,
    /// Size in bytes, when known.
    #[serde(default)]
    pub size: Option<i64>,
}

/// One page of MCP resources from `list_credential_mcp_resources`.
#[derive(Clone, Debug, Deserialize)]
pub struct McpResourceList {
    /// This page of resources.
    #[serde(default)]
    pub resources: Vec<McpResource>,
    /// Cursor for the next page; `None` on the last page.
    #[serde(default, rename = "nextCursor")]
    pub next_cursor: Option<String>,
}

/// A URI template for MCP resources.
#[derive(Clone, Debug, Deserialize)]
pub struct McpResourceTemplate {
    /// The URI template.
    #[serde(rename = "uriTemplate")]
    pub uri_template: String,
    /// Template name.
    pub name: String,
    /// Human-readable title.
    #[serde(default)]
    pub title: Option<String>,
    /// What the template resolves to.
    #[serde(default)]
    pub description: Option<String>,
    /// MIME type of the resources the template yields.
    #[serde(default, rename = "mimeType")]
    pub mime_type: Option<String>,
}

/// One page of MCP resource templates from
/// `list_credential_mcp_resource_templates`.
#[derive(Clone, Debug, Deserialize)]
pub struct McpResourceTemplateList {
    /// This page of templates.
    #[serde(default, rename = "resourceTemplates")]
    pub resource_templates: Vec<McpResourceTemplate>,
    /// Cursor for the next page; `None` on the last page.
    #[serde(default, rename = "nextCursor")]
    pub next_cursor: Option<String>,
}

/// Request body for `read_credential_mcp_resource`.
#[derive(Clone, Debug, Serialize)]
pub struct ReadMcpResource {
    /// URI of the resource to read.
    pub uri: String,
}

/// One content block read from an MCP resource.
#[derive(Clone, Debug, Deserialize)]
pub struct McpResourceContents {
    /// URI of the content.
    pub uri: String,
    /// MIME type of the content.
    #[serde(default, rename = "mimeType")]
    pub mime_type: Option<String>,
    /// Text form of the content.
    #[serde(default)]
    pub text: Option<String>,
    /// Base64-encoded binary form of the content.
    #[serde(default)]
    pub blob: Option<String>,
}

/// Response from `read_credential_mcp_resource`.
#[derive(Clone, Debug, Deserialize)]
pub struct McpResourceRead {
    /// The content blocks read.
    #[serde(default)]
    pub contents: Vec<McpResourceContents>,
}

/// A tool exposed by an MCP server through an `oauth` credential.
#[derive(Clone, Debug, Deserialize)]
pub struct McpTool {
    /// Tool name.
    pub name: String,
    /// Human-readable title.
    #[serde(default)]
    pub title: Option<String>,
    /// What the tool does.
    #[serde(default)]
    pub description: Option<String>,
    /// JSON schema of the tool's arguments.
    #[serde(default, rename = "inputSchema")]
    pub input_schema: Option<serde_json::Value>,
    /// JSON schema of the tool's result, when it declares one.
    #[serde(default, rename = "outputSchema")]
    pub output_schema: Option<serde_json::Value>,
    /// Tool annotations (behavior hints).
    #[serde(default)]
    pub annotations: Option<serde_json::Value>,
}

/// One page of MCP tools from `list_credential_mcp_tools`.
#[derive(Clone, Debug, Deserialize)]
pub struct McpToolList {
    /// This page of tools.
    #[serde(default)]
    pub tools: Vec<McpTool>,
    /// Cursor for the next page; `None` on the last page.
    #[serde(default, rename = "nextCursor")]
    pub next_cursor: Option<String>,
}

/// Request body for `call_credential_mcp_tool`.
#[derive(Clone, Debug, Serialize)]
pub struct CallMcpTool {
    /// Tool name.
    pub name: String,
    /// Tool arguments, as a JSON object; omitted when `None`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arguments: Option<serde_json::Value>,
}

/// Response from `call_credential_mcp_tool`.
#[derive(Clone, Debug, Deserialize)]
pub struct McpToolResult {
    /// The tool's content blocks.
    #[serde(default)]
    pub content: Vec<McpContent>,
    /// Structured tool output, when the tool returns one.
    #[serde(default, rename = "structuredContent")]
    pub structured_content: Option<serde_json::Value>,
    /// Whether the tool reported an error.
    #[serde(default, rename = "isError")]
    pub is_error: Option<bool>,
}
