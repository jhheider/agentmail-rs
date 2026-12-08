use crate::common::*;
use std::collections::BTreeMap;

#[tokio::test]
async fn credentials_crud_retrieve_rotate_sign_proxy() {
    let (server, client) = client().await;

    Mock::given(method("POST"))
        .and(path("/v0/credentials"))
        .and(body_json(serde_json::json!({
            "type": "api_key",
            "name": "github",
            "origin": "https://api.github.com",
            "value": "ghp_secret",
            "auth": {"in": "header", "name": "Authorization", "prefix": "Bearer "}
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "credential_id": "cred_1",
            "organization_id": "org_1",
            "type": "api_key",
            "name": "github",
            "origin": "https://api.github.com",
            "auth": {"in": "header", "name": "Authorization", "prefix": "Bearer "},
            "version": 1,
            "use_count": 0,
            "created_at": "2026-12-08T00:00:00Z",
            "updated_at": "2026-12-08T00:00:00Z"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let created = client
        .org()
        .create_credential(agentmail::CreateCredential::ApiKey {
            name: Some("github".into()),
            client_id: None,
            origin: "https://api.github.com".into(),
            value: "ghp_secret".into(),
            auth: agentmail::ApiKeyAuth::header("Authorization", Some("Bearer ".into())),
            expires_at: None,
        })
        .await
        .unwrap();
    assert_eq!(created.credential_id, "cred_1");
    assert_eq!(created.credential_type, agentmail::CredentialType::ApiKey);

    Mock::given(method("GET"))
        .and(path("/v0/inboxes/ib_1/credentials"))
        .and(query_param("name", "github"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "credentials": [{
                "credential_id": "cred_1",
                "organization_id": "org_1",
                "inbox_id": "ib_1",
                "type": "api_key",
                "name": "github"
            }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let listed = client
        .inbox("ib_1")
        .list_all_credentials(agentmail::CredentialListFilters {
            name: Some("github".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].inbox_id.as_deref(), Some("ib_1"));

    Mock::given(method("GET"))
        .and(path("/v0/pods/pod_1/credentials/cred_1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "credential_id": "cred_1",
            "organization_id": "org_1",
            "pod_id": "pod_1",
            "type": "signing_key",
            "public_key": {"algorithm": "ED25519", "jwk": {"kty": "OKP"}},
            "version": 2
        })))
        .expect(1)
        .mount(&server)
        .await;

    let got = client.pod("pod_1").get_credential("cred_1").await.unwrap();
    assert_eq!(got.version, Some(2));
    assert_eq!(got.public_key.as_ref().unwrap().algorithm, "ED25519");

    Mock::given(method("PATCH"))
        .and(path("/v0/credentials/cred_1"))
        .and(body_json(serde_json::json!({
            "name": "github-prod",
            "totp": {"issuer": "GitHub"}
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "credential_id": "cred_1",
            "organization_id": "org_1",
            "type": "totp",
            "name": "github-prod",
            "version": 2
        })))
        .expect(1)
        .mount(&server)
        .await;

    let updated = client
        .org()
        .update_credential(
            "cred_1",
            agentmail::UpdateCredential {
                name: Some("github-prod".into()),
                totp: Some(agentmail::UpdateCredentialTotp {
                    issuer: Some("GitHub".into()),
                }),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.name.as_deref(), Some("github-prod"));

    Mock::given(method("POST"))
        .and(path("/v0/credentials/cred_1/retrieve"))
        .and(body_json(
            serde_json::json!({"origin": "https://example.com"}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "type": "totp",
            "code": "123456",
            "expires_at": "2026-12-08T00:00:30Z"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let retrieved = client
        .org()
        .retrieve_credential(
            "cred_1",
            agentmail::RetrieveCredential {
                origin: Some("https://example.com".into()),
            },
        )
        .await
        .unwrap();
    assert_eq!(retrieved.credential_type, agentmail::CredentialType::Totp);
    assert_eq!(retrieved.code.as_deref(), Some("123456"));

    Mock::given(method("POST"))
        .and(path("/v0/credentials/cred_1/rotate"))
        .and(body_json(serde_json::json!({
            "type": "secret",
            "value": "new-secret"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "credential_id": "cred_1",
            "organization_id": "org_1",
            "type": "secret",
            "version": 3
        })))
        .expect(1)
        .mount(&server)
        .await;

    let rotated = client
        .org()
        .rotate_credential(
            "cred_1",
            agentmail::RotateCredential::Secret {
                value: "new-secret".into(),
                expires_at: None,
            },
        )
        .await
        .unwrap();
    assert_eq!(rotated.version, Some(3));

    Mock::given(method("POST"))
        .and(path("/v0/credentials/cred_1/sign"))
        .and(body_json(serde_json::json!({"data": "aGVsbG8="})))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "type": "signing_key",
            "signature": "sig_hex",
            "algorithm": "ED25519",
            "version": 1
        })))
        .expect(1)
        .mount(&server)
        .await;

    let signed = client
        .org()
        .sign_credential(
            "cred_1",
            agentmail::SignCredential {
                data: "aGVsbG8=".into(),
            },
        )
        .await
        .unwrap();
    assert_eq!(signed.algorithm, agentmail::SigningAlgorithm::Ed25519);
    assert_eq!(signed.signature, "sig_hex");

    Mock::given(method("POST"))
        .and(path("/v0/credentials/cred_1/proxy"))
        .and(body_json(serde_json::json!({
            "method": "POST",
            "url": "https://api.github.com/user",
            "headers": {"accept": "application/json"},
            "body": "{}"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "status": 200,
            "headers": {"content-type": "application/json"},
            "body": "{\"login\":\"agent\"}",
            "body_encoding": "utf8"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let proxied = client
        .org()
        .proxy_credential(
            "cred_1",
            agentmail::ProxyCredential {
                method: Some(agentmail::ProxyMethod::Post),
                url: "https://api.github.com/user".into(),
                headers: BTreeMap::from([("accept".into(), "application/json".into())]),
                body: Some("{}".into()),
            },
        )
        .await
        .unwrap();
    assert_eq!(proxied.status, 200);
    assert_eq!(proxied.body_encoding, agentmail::ProxyBodyEncoding::Utf8);

    Mock::given(method("DELETE"))
        .and(path("/v0/credentials/cred_1"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;

    client.org().delete_credential("cred_1").await.unwrap();
}

#[tokio::test]
async fn passkey_register_and_assert_wire_shapes() {
    let (server, client) = client().await;

    Mock::given(method("POST"))
        .and(path("/v0/inboxes/ib_1/credentials/register"))
        .and(body_json(serde_json::json!({
            "name": "example-passkey",
            "origin": "https://example.com",
            "options": {
                "rp": {"id": "example.com", "name": "Example"},
                "user": {"id": "dXNlcl8x", "name": "bot@example.com", "displayName": "Bot"},
                "challenge": "Y2hhbGxlbmdl",
                "pubKeyCredParams": [{"type": "public-key", "alg": -7}]
            }
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "credential": {
                "credential_id": "cred_pk",
                "organization_id": "org_1",
                "inbox_id": "ib_1",
                "type": "passkey",
                "version": 1
            },
            "registration": {
                "id": "pk_1",
                "rawId": "pk_1",
                "type": "public-key",
                "response": {
                    "clientDataJSON": "cdj",
                    "attestationObject": "ao",
                    "authenticatorData": "ad",
                    "publicKey": "pk",
                    "publicKeyAlgorithm": -7,
                    "transports": ["internal"]
                },
                "authenticatorAttachment": "platform",
                "clientExtensionResults": {}
            }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let reg = client
        .inbox("ib_1")
        .register_passkey(agentmail::RegisterPasskey {
            name: Some("example-passkey".into()),
            client_id: None,
            origin: "https://example.com".into(),
            options: agentmail::PublicKeyCredentialCreationOptions {
                rp: agentmail::PublicKeyCredentialRpEntity {
                    id: Some("example.com".into()),
                    name: Some("Example".into()),
                },
                user: agentmail::PublicKeyCredentialUserEntity {
                    id: "dXNlcl8x".into(),
                    name: Some("bot@example.com".into()),
                    display_name: Some("Bot".into()),
                },
                challenge: "Y2hhbGxlbmdl".into(),
                pub_key_cred_params: vec![agentmail::PublicKeyCredentialParameters {
                    kind: "public-key".into(),
                    alg: -7,
                }],
                ..Default::default()
            },
        })
        .await
        .unwrap();
    assert_eq!(
        reg.credential.credential_type,
        agentmail::CredentialType::Passkey
    );
    assert_eq!(reg.registration.response.public_key_algorithm, -7);

    Mock::given(method("POST"))
        .and(path("/v0/inboxes/ib_1/credentials/assert"))
        .and(body_json(serde_json::json!({
            "origin": "https://example.com",
            "options": {
                "challenge": "Y2hhbGxlbmdlMg",
                "rpId": "example.com",
                "allowCredentials": [{"id": "pk_1", "type": "public-key"}]
            },
            "credential_id": "cred_pk"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "credential_id": "cred_pk",
            "assertion": {
                "id": "pk_1",
                "rawId": "pk_1",
                "type": "public-key",
                "response": {
                    "clientDataJSON": "cdj2",
                    "authenticatorData": "ad2",
                    "signature": "sig2",
                    "userHandle": "dXNlcl8x"
                },
                "authenticatorAttachment": "platform",
                "clientExtensionResults": {}
            }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let assertion = client
        .inbox("ib_1")
        .assert_credential(agentmail::AssertCredential {
            origin: "https://example.com".into(),
            options: agentmail::PublicKeyCredentialRequestOptions {
                challenge: "Y2hhbGxlbmdlMg".into(),
                rp_id: Some("example.com".into()),
                allow_credentials: vec![agentmail::PublicKeyCredentialDescriptor {
                    id: "pk_1".into(),
                    kind: Some("public-key".into()),
                    ..Default::default()
                }],
            },
            credential_id: Some("cred_pk".into()),
        })
        .await
        .unwrap();
    assert_eq!(assertion.credential_id, "cred_pk");
    assert_eq!(assertion.assertion.response.signature, "sig2");
}
