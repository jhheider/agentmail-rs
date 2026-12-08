use crate::common::*;

#[tokio::test]
async fn list_audit_logs_and_drain_pages() {
    let (server, client) = client().await;

    Mock::given(method("GET"))
        .and(path("/v0/audit-logs"))
        .and(query_param("limit", "1"))
        .and(query_param("ascending", "true"))
        .and(query_param("page_token", "p2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 2,
            "limit": 1,
            "has_more": false,
            "audit_logs": [{
                "event_id": "01J0000002",
                "occurred_at": "2026-12-08T12:01:00Z",
                "action": "credential.signed",
                "actor": {"type": "api_key", "id": "key_1"},
                "organization_id": "org_1",
                "targets": [{"type": "credential", "id": "cred_1"}],
                "request": {"request_id": "req_2", "ip": "1.2.3.4", "route": "POST /v0/credentials/:id/sign"}
            }]
        })))
        .with_priority(1)
        .expect(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v0/audit-logs"))
        .and(query_param("limit", "1"))
        .and(query_param("ascending", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 2,
            "limit": 1,
            "has_more": true,
            "next_page_token": "p2",
            "audit_logs": [{
                "event_id": "01J0000001",
                "occurred_at": "2026-12-08T12:00:00Z",
                "action": "inbox.updated",
                "actor": {"type": "user", "id": "usr_1"},
                "organization_id": "org_1",
                "targets": [{"type": "inbox", "id": "ib_1"}],
                "changes": {
                    "fields": ["status"],
                    "values": {"status": "paused"}
                }
            }]
        })))
        .with_priority(2)
        .expect(1)
        .mount(&server)
        .await;

    let all = client
        .org()
        .list_all_audit_logs(agentmail::AuditLogListFilters {
            limit: Some(1),
            ascending: Some(true),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].action, "inbox.updated");
    assert_eq!(all[0].actor.actor_type, "user");
    assert_eq!(all[0].targets[0].target_type, "inbox");
    assert_eq!(
        all[0].changes.as_ref().unwrap().values["status"],
        serde_json::json!("paused")
    );
    assert_eq!(all[1].action, "credential.signed");
    assert_eq!(
        all[1].request.as_ref().unwrap().ip.as_deref(),
        Some("1.2.3.4")
    );
}

#[tokio::test]
async fn pod_list_audit_logs() {
    let (server, client) = client().await;
    Mock::given(method("GET"))
        .and(path("/v0/pods/pod_1/audit-logs"))
        .and(query_param("after", "2026-12-01T00:00:00Z"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "limit": 50,
            "has_more": false,
            "audit_logs": [{
                "event_id": "01J0000003",
                "occurred_at": "2026-12-08T12:00:00Z",
                "action": "inbox.created",
                "actor": {"type": "system", "id": "agentmail"},
                "organization_id": "org_1",
                "pod_id": "pod_1",
                "targets": [{"type": "inbox", "id": "ib_2"}],
                "error": {"name": "LimitError", "message": "warning"}
            }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let list = client
        .pod("pod_1")
        .list_audit_logs(agentmail::AuditLogListFilters {
            after: Some("2026-12-01T00:00:00Z".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(list.count, 1);
    assert!(!list.has_more);
    assert_eq!(list.audit_logs[0].pod_id.as_deref(), Some("pod_1"));
    assert_eq!(
        list.audit_logs[0].error.as_ref().unwrap().name,
        "LimitError"
    );
}
