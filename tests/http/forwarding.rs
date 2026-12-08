use crate::common::*;

#[tokio::test]
async fn forwarding_get_update_delete_across_scopes() {
    let (server, client) = client().await;

    Mock::given(method("GET"))
        .and(path("/v0/forwarding"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "destinations": ["ops@example.com"],
            "unverified": ["pending@example.com"]
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/v0/inboxes/ib_1/forwarding"))
        .and(body_json(serde_json::json!({
            "destinations": ["a@example.com", "b@example.com"]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "destinations": ["a@example.com", "b@example.com"]
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/v0/pods/pod_1/forwarding"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "destinations": null,
            "unverified": []
        })))
        .expect(1)
        .mount(&server)
        .await;

    let cfg = client.org().get_forwarding().await.unwrap();
    assert_eq!(cfg.destinations, Some(vec!["ops@example.com".to_string()]));
    assert_eq!(cfg.unverified, vec!["pending@example.com".to_string()]);

    let updated = client
        .inbox("ib_1")
        .update_forwarding(agentmail::UpdateForwarding {
            destinations: vec!["a@example.com".into(), "b@example.com".into()],
        })
        .await
        .unwrap();
    assert_eq!(
        updated.destinations,
        Some(vec![
            "a@example.com".to_string(),
            "b@example.com".to_string()
        ])
    );

    let deleted = client.pod("pod_1").delete_forwarding().await.unwrap();
    assert!(deleted.destinations.is_none());
    assert!(deleted.unverified.is_empty());
}

#[tokio::test]
async fn forwarding_verifications_are_org_scoped() {
    let (server, client) = client().await;

    Mock::given(method("POST"))
        .and(path("/v0/forwarding/verifications"))
        .and(body_json(serde_json::json!({
            "destination": "dest@example.com"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "expires_at": "2026-12-09T00:00:00Z"
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v0/forwarding/verifications/confirm"))
        .and(body_json(serde_json::json!({
            "destination": "dest@example.com",
            "code": "ABCDE-12345"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "verified_at": "2026-12-08T12:00:00Z"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let started = client
        .org()
        .create_forwarding_verification(agentmail::CreateForwardingVerification {
            destination: "dest@example.com".into(),
        })
        .await
        .unwrap();
    assert_eq!(started.expires_at, "2026-12-09T00:00:00Z");

    let confirmed = client
        .org()
        .confirm_forwarding_verification(agentmail::ConfirmForwardingVerification {
            destination: "dest@example.com".into(),
            code: "ABCDE-12345".into(),
        })
        .await
        .unwrap();
    assert_eq!(confirmed.verified_at, "2026-12-08T12:00:00Z");
}
