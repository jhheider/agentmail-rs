use crate::common::*;

fn browser_json(browser_id: &str, status: &str) -> serde_json::Value {
    serde_json::json!({
        "browser_id": browser_id,
        "organization_id": "org_1",
        "pod_id": "pod_1",
        "api_key_id": "ak_1",
        "status": status,
        "stealth": true,
        "proxy": false,
        "created_at": "2026-12-21T09:00:00Z",
        "expires_at": "2026-12-21T09:30:00Z",
        "stopped_at": null,
        "cdp_url": "wss://cdp.agentmail.to/bw_1",
        "extension_url": "https://cdp.agentmail.to/bw_1/ext",
        "future_field": 1
    })
}

#[tokio::test]
async fn browsers_create_list_get_stop_across_scopes() {
    let (server, client) = client().await;

    Mock::given(method("POST"))
        .and(path("/v0/pods/pod_1/browsers"))
        .and(body_json(serde_json::json!({
            "duration_minutes": 30,
            "stealth": true
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(browser_json("bw_1", "starting")))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v0/browsers"))
        .and(query_param("status", "active"))
        .and(query_param("ascending", "true"))
        .and(query_param("limit", "2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "limit": 2,
            "next_page_token": "next",
            "browsers": [{ "browser_id": "bw_1", "organization_id": "org_1",
                           "status": "active", "created_at": "2026-12-21T09:00:00Z",
                           "expires_at": "2026-12-21T09:30:00Z" }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v0/inboxes/ib_1/browsers/bw_2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(browser_json("bw_2", "active")))
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("PATCH"))
        .and(path("/v0/browsers/bw_2"))
        .and(body_json(serde_json::json!({ "status": "stopped" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "browser_id": "bw_2",
            "organization_id": "org_1",
            "status": "stopped",
            "created_at": "2026-12-21T09:00:00Z",
            "expires_at": "2026-12-21T09:30:00Z",
            "stopped_at": "2026-12-21T09:05:00Z"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let created = client
        .pod("pod_1")
        .create_browser(agentmail::CreateBrowser {
            duration_minutes: Some(30),
            stealth: Some(true),
            proxy: None,
        })
        .await
        .unwrap();
    assert_eq!(created.browser_id, "bw_1");
    assert_eq!(created.status, Some(agentmail::BrowserStatus::Starting));
    assert_eq!(
        created.cdp_url.as_deref(),
        Some("wss://cdp.agentmail.to/bw_1")
    );

    let page = client
        .org()
        .list_browsers(agentmail::BrowserListFilters {
            limit: Some(2),
            ascending: Some(true),
            status: Some("active".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(page.count, 1);
    assert_eq!(page.browsers[0].browser_id, "bw_1");
    assert!(page.browsers[0].stopped_at.is_none());

    let fetched = client.inbox("ib_1").get_browser("bw_2").await.unwrap();
    assert_eq!(fetched.pod_id.as_deref(), Some("pod_1"));
    assert_eq!(fetched.status, Some(agentmail::BrowserStatus::Active));

    let stopped = client.org().stop_browser("bw_2").await.unwrap();
    assert_eq!(stopped.status, Some(agentmail::BrowserStatus::Stopped));
    assert_eq!(stopped.stopped_at.as_deref(), Some("2026-12-21T09:05:00Z"));
}

#[tokio::test]
async fn list_all_browsers_drains_pagination() {
    let (server, client) = client().await;

    Mock::given(method("GET"))
        .and(path("/v0/browsers"))
        .and(query_param("page_token", "next"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 2,
            "browsers": [{ "browser_id": "bw_2", "organization_id": "org_1",
                           "status": "expired", "created_at": "2026-12-21T08:00:00Z",
                           "expires_at": "2026-12-21T08:30:00Z" }]
        })))
        .with_priority(1)
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v0/browsers"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 2,
            "next_page_token": "next",
            "browsers": [{ "browser_id": "bw_1", "organization_id": "org_1",
                           "status": "active", "created_at": "2026-12-21T09:00:00Z",
                           "expires_at": "2026-12-21T09:30:00Z" }]
        })))
        .with_priority(2)
        .expect(1)
        .mount(&server)
        .await;

    let all = client
        .org()
        .list_all_browsers(Default::default())
        .await
        .unwrap();
    assert_eq!(
        all.iter()
            .map(|b| b.browser_id.as_str())
            .collect::<Vec<_>>(),
        vec!["bw_1", "bw_2"]
    );
}
