use crate::common::*;

#[tokio::test]
async fn get_webhook_decodes_full_shape() {
    let (server, client) = client().await;
    Mock::given(method("GET"))
        .and(path("/v0/webhooks/wh_1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "webhook_id": "wh_1",
            "url": "https://example.com/hook",
            "event_types": ["message.received"],
            "inbox_ids": ["ib_1"],
            "pod_ids": [],
            "secret": "whsec_abc",
            "enabled": true,
            "client_id": "ref-1",
            "updated_at": "2026-01-01T00:00:00Z",
            "created_at": "2026-01-01T00:00:00Z"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let wh = client.org().get_webhook("wh_1").await.unwrap();
    assert_eq!(wh.webhook_id, "wh_1");
    assert!(wh.enabled);
    assert_eq!(wh.client_id.as_deref(), Some("ref-1"));
}

#[tokio::test]
async fn update_webhook_sends_delta_body() {
    let (server, client) = client().await;
    Mock::given(method("PATCH"))
        .and(path("/v0/webhooks/wh_1"))
        .and(body_json(serde_json::json!({
            "event_types": ["message.received", "message.bounced"],
            "add_inbox_ids": ["ib_2"]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "webhook_id": "wh_1",
            "url": "https://example.com/hook",
            "secret": "whsec_abc",
            "enabled": true,
            "updated_at": "2026-01-01T00:00:00Z",
            "created_at": "2026-01-01T00:00:00Z"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let wh = client
        .org()
        .update_webhook(
            "wh_1",
            agentmail::UpdateWebhook {
                event_types: vec!["message.received".into(), "message.bounced".into()],
                add_inbox_ids: vec!["ib_2".into()],
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(wh.webhook_id, "wh_1");
}

#[tokio::test]
async fn get_and_update_webhook_headers() {
    let (server, client) = client().await;
    Mock::given(method("GET"))
        .and(path("/v0/webhooks/wh_1/headers"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "header_names": ["X-Trace-Id", "X-Tenant"]
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/v0/webhooks/wh_1/headers"))
        .and(body_json(serde_json::json!({
            "headers": {"X-Trace-Id": "abc"},
            "remove_headers": ["X-Tenant"]
        })))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;

    let names = client.org().get_webhook_headers("wh_1").await.unwrap();
    assert_eq!(names.header_names, vec!["X-Trace-Id", "X-Tenant"]);

    client
        .org()
        .update_webhook_headers(
            "wh_1",
            agentmail::UpdateWebhookHeaders {
                headers: Some(serde_json::json!({ "X-Trace-Id": "abc" })),
                remove_headers: vec!["X-Tenant".into()],
            },
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn polling_webhook_round_trip() {
    let (server, client) = client().await;
    Mock::given(method("POST"))
        .and(path("/v0/webhooks/polling"))
        .and(body_json(serde_json::json!({
            "client_id": "ref-1",
            "event_types": ["message.received"],
            "inbox_ids": ["ib_1"]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "webhook_id": "pwh_1",
            "client_id": "ref-1",
            "event_types": ["message.received"],
            "inbox_ids": ["ib_1"],
            "pod_ids": [],
            "updated_at": "2026-01-01T00:00:00Z",
            "created_at": "2026-01-01T00:00:00Z",
            "token": "pwtok_secret"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let created = client
        .org()
        .create_polling_webhook(agentmail::CreatePollingWebhook {
            client_id: "ref-1".into(),
            event_types: vec!["message.received".into()],
            inbox_ids: vec!["ib_1".into()],
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(created.webhook.webhook_id, "pwh_1");
    assert_eq!(created.token, "pwtok_secret");

    Mock::given(method("GET"))
        .and(path("/v0/webhooks/polling/ref-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "webhook_id": "pwh_1",
            "client_id": "ref-1",
            "event_types": ["message.received"],
            "inbox_ids": ["ib_1"],
            "pod_ids": []
        })))
        .expect(1)
        .mount(&server)
        .await;
    let wh = client.org().get_polling_webhook("ref-1").await.unwrap();
    assert_eq!(wh.client_id, "ref-1");
    assert_eq!(wh.event_types, vec!["message.received"]);

    Mock::given(method("DELETE"))
        .and(path("/v0/webhooks/polling/pwh_1"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;
    client.org().delete_polling_webhook("pwh_1").await.unwrap();
}

#[tokio::test]
async fn list_polling_webhooks_decodes_list_shape() {
    let (server, client) = client().await;
    Mock::given(method("GET"))
        .and(path("/v0/webhooks/polling"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "polling_webhooks": [{
                "webhook_id": "pwh_1",
                "client_id": "ref-1",
                "event_types": ["message.bounced"]
            }],
            "limit": 25
        })))
        .expect(1)
        .mount(&server)
        .await;

    let list = client
        .org()
        .list_polling_webhooks(agentmail::Page {
            limit: None,
            page_token: None,
        })
        .await
        .unwrap();
    assert_eq!(list.count, 1);
    assert_eq!(list.polling_webhooks[0].webhook_id, "pwh_1");
    assert!(list.next_page_token.is_none());
}

#[tokio::test]
async fn update_polling_webhook_toggles_enabled() {
    let (server, client) = client().await;
    Mock::given(method("PATCH"))
        .and(path("/v0/inboxes/ib_1/webhooks/polling/pwh_1"))
        .and(body_json(serde_json::json!({ "enabled": false })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "webhook_id": "pwh_1",
            "client_id": "ref-1",
            "event_types": ["message.received"],
            "inbox_id": "ib_1",
            "enabled": false
        })))
        .expect(1)
        .mount(&server)
        .await;

    let updated = client
        .inbox("ib_1")
        .update_polling_webhook(
            "pwh_1",
            agentmail::UpdatePollingWebhook {
                enabled: Some(false),
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.enabled, Some(false));
}

#[tokio::test]
async fn rotate_webhook_secret_at_each_scope() {
    let (server, client) = client().await;
    for p in [
        "/v0/webhooks/wh_1/rotate-secret",
        "/v0/inboxes/ib_1/webhooks/wh_1/rotate-secret",
        "/v0/pods/pod_1/webhooks/wh_1/rotate-secret",
    ] {
        Mock::given(method("POST"))
            .and(path(p))
            .and(body_json(serde_json::json!({"grace_period_seconds": 3600})))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "webhook_id": "wh_1",
                "url": "https://example.com/hook",
                "enabled": true,
                "secret": "whsec_new",
                "description": "prod events"
            })))
            .expect(1)
            .mount(&server)
            .await;
    }

    let req = agentmail::RotateWebhookSecret {
        grace_period_seconds: Some(3600),
    };
    let org = client
        .org()
        .rotate_webhook_secret("wh_1", req.clone())
        .await
        .unwrap();
    assert_eq!(org.secret.as_deref(), Some("whsec_new"));
    assert_eq!(org.description.as_deref(), Some("prod events"));

    let inbox = client
        .inbox("ib_1")
        .rotate_webhook_secret("wh_1", req.clone())
        .await
        .unwrap();
    assert_eq!(inbox.webhook_id, "wh_1");

    let pod = client
        .pod("pod_1")
        .rotate_webhook_secret("wh_1", req)
        .await
        .unwrap();
    assert_eq!(pod.webhook_id, "wh_1");
}
