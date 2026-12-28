use crate::common::*;

#[tokio::test]
async fn create_domain_returns_records() {
    let (server, client) = client().await;
    Mock::given(method("POST"))
        .and(path("/v0/domains"))
        .and(body_json(serde_json::json!({ "domain": "mail.example.com" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "domain_id": "dom_1",
            "domain": "mail.example.com",
            "status": "pending",
            "feedback_enabled": true,
            "subdomains_enabled": false,
            "records": [
                {"type": "TXT", "name": "mail", "value": "v=spf1 ...", "status": "pending"},
                {"type": "MX", "name": "mail", "value": "feedback-smtp", "status": "pending", "priority": 10}
            ],
            "updated_at": "2026-01-01T00:00:00Z",
            "created_at": "2026-01-01T00:00:00Z"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let domain = client
        .org()
        .create_domain(agentmail::CreateDomain {
            domain: "mail.example.com".into(),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(domain.domain_id, "dom_1");
    assert_eq!(domain.records.len(), 2);
    assert_eq!(domain.records[1].record_type, "MX");
    assert_eq!(domain.records[1].priority, Some(10));
}

#[tokio::test]
async fn list_get_update_delete_domain() {
    let (server, client) = client().await;
    Mock::given(method("GET"))
        .and(path("/v0/domains"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1, "domains": [{"domain_id": "dom_1", "domain": "a.com"}]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v0/domains/dom_1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "domain_id": "dom_1", "domain": "a.com", "status": "verified"
        })))
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/v0/domains/dom_1"))
        .and(body_json(serde_json::json!({ "feedback_enabled": false })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "domain_id": "dom_1"
        })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/v0/domains/dom_1"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&server)
        .await;

    assert_eq!(
        client
            .org()
            .list_domains(Default::default())
            .await
            .unwrap()
            .count,
        1
    );
    assert_eq!(
        client
            .org()
            .get_domain("dom_1")
            .await
            .unwrap()
            .status
            .as_deref(),
        Some("verified")
    );
    client
        .org()
        .update_domain(
            "dom_1",
            agentmail::UpdateDomain {
                feedback_enabled: Some(false),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    client.org().delete_domain("dom_1").await.unwrap();
}

#[tokio::test]
async fn verify_domain_and_zone_file() {
    let (server, client) = client().await;
    Mock::given(method("POST"))
        .and(path("/v0/domains/dom_1/verify"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v0/domains/dom_1/zone-file"))
        .respond_with(ResponseTemplate::new(200).set_body_string("mail 300 IN TXT \"v=spf1\"\n"))
        .expect(1)
        .mount(&server)
        .await;

    client.org().verify_domain("dom_1").await.unwrap();
    let zone = client.org().get_domain_zone_file("dom_1").await.unwrap();
    assert!(zone.contains("v=spf1"));
}

#[tokio::test]
async fn get_domain_setup_link_is_org_only() {
    let (server, client) = client().await;
    Mock::given(method("GET"))
        .and(path("/v0/domains/dom_1/setup-link"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "supported": true,
            "provider_name": "Cloudflare",
            "url": "https://dash.example.com/setup?state=s1",
            "width": 240, "height": 240, "state": "s1"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let link = client.org().get_domain_setup_link("dom_1").await.unwrap();
    assert!(link.supported);
    assert_eq!(link.provider_name.as_deref(), Some("Cloudflare"));
}

#[tokio::test]
async fn domain_decodes_tracking_and_inbound_flags() {
    let (server, client) = client().await;
    Mock::given(method("GET"))
        .and(path("/v0/domains/dom_2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "domain_id": "dom_2", "domain": "mail.example.com",
            "status": "VERIFIED", "reason": "dkim aligned",
            "feedback_enabled": true, "inbound_enabled": true,
            "subdomains_enabled": false, "tracking_enabled": true,
            "tracking_status": "VERIFIED", "tracking_reason": "cname active",
            "records": [{"type": "TXT", "name": "mail.example.com",
                         "value": "v=spf1", "status": "VALID",
                         "reason": "matched"}],
            "updated_at": "2026-01-01T00:00:00Z",
            "created_at": "2026-01-01T00:00:00Z"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let domain = client.org().get_domain("dom_2").await.unwrap();
    assert_eq!(domain.tracking_enabled, Some(true));
    assert_eq!(domain.tracking_status.as_deref(), Some("VERIFIED"));
    assert_eq!(domain.tracking_reason.as_deref(), Some("cname active"));
    assert_eq!(domain.inbound_enabled, Some(true));
    assert_eq!(domain.reason.as_deref(), Some("dkim aligned"));
    assert_eq!(domain.records[0].reason.as_deref(), Some("matched"));
}

#[tokio::test]
async fn search_domains_sends_q_and_include_organization() {
    let (server, client) = client().await;
    Mock::given(method("GET"))
        .and(path("/v0/pods/pod_1/domains/search"))
        .and(query_param("q", "example"))
        .and(query_param("include_organization", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "domains": [{
                "domain_id": "dom_1",
                "domain": "mail.example.com",
                "subdomains_enabled": true,
                "tracking_enabled": true,
                "client_id": "client-a"
            }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let list = client
        .pod("pod_1")
        .search_domains(
            "example",
            agentmail::DomainSearchFilters {
                include_organization: Some(true),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(list.count, 1);
    assert_eq!(list.domains[0].client_id.as_deref(), Some("client-a"));
}
