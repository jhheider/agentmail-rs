use crate::common::*;

#[tokio::test]
async fn smart_labels_get_update_delete_across_scopes() {
    let (server, client) = client().await;

    Mock::given(method("GET"))
        .and(path("/v0/smart-labels"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "scope": {"type": "organization", "id": "org_1"},
            "smart_labels": [{
                "name": "invoice",
                "description": "Is this an invoice or a receipt?",
                "threshold": 0.7
            }],
            "created_at": "2026-12-14T00:00:00Z",
            "updated_at": "2026-12-14T00:00:00Z"
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/v0/inboxes/ib_1/smart-labels"))
        .and(body_json(serde_json::json!({
            "smart_labels": [{
                "name": "invoice",
                "description": "Is this an invoice or a receipt?",
                "threshold": 0.8
            }, {
                "name": "receipt",
                "description": "Is this a receipt?"
            }]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "scope": {"type": "inbox", "id": "ib_1@agentmail.to"},
            "smart_labels": [
                {"name": "invoice", "description": "Is this an invoice or a receipt?", "threshold": 0.8},
                {"name": "receipt", "description": "Is this a receipt?", "threshold": 0.7}
            ],
            "inherited": [{
                "name": "urgent",
                "description": "Does this need a reply today?",
                "threshold": 0.7,
                "scope": {"type": "organization", "id": "org_1"},
                "overridden": false
            }],
            "updated_at": "2026-12-14T01:00:00Z"
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/v0/pods/pod_1/smart-labels"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "scope": {"type": "pod", "id": "pod_1"},
            "smart_labels": []
        })))
        .expect(1)
        .mount(&server)
        .await;

    let org = client.org().get_smart_labels().await.unwrap();
    assert_eq!(org.scope.as_ref().unwrap().id, "org_1");
    assert_eq!(
        org.scope.as_ref().unwrap().scope_type,
        agentmail::SmartLabelScopeType::Organization
    );
    assert_eq!(org.smart_labels.len(), 1);
    assert_eq!(org.smart_labels[0].name, "invoice");
    assert!(org.created_at.is_some());

    let updated = client
        .inbox("ib_1")
        .update_smart_labels(agentmail::UpdateSmartLabels {
            smart_labels: vec![
                agentmail::SmartLabelInput {
                    name: "invoice".into(),
                    description: "Is this an invoice or a receipt?".into(),
                    threshold: Some(0.8),
                },
                agentmail::SmartLabelInput {
                    name: "receipt".into(),
                    description: "Is this a receipt?".into(),
                    threshold: None,
                },
            ],
        })
        .await
        .unwrap();
    // The API fills in the default threshold the request left out.
    assert_eq!(updated.smart_labels[1].threshold, 0.7);
    assert_eq!(updated.inherited.len(), 1);
    assert_eq!(
        updated.inherited[0].scope.scope_type,
        agentmail::SmartLabelScopeType::Organization
    );
    assert!(updated.inherited[0].scope.id == "org_1");

    let deleted = client.pod("pod_1").delete_smart_labels().await.unwrap();
    assert!(deleted.smart_labels.is_empty());
}

#[tokio::test]
async fn smart_label_scores_parse_on_messages() {
    let (server, client) = client().await;

    Mock::given(method("GET"))
        .and(path("/v0/inboxes/ib_1/messages/m1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "message_id": "m1",
            "labels": ["received", "invoice"],
            "smart_label_scores": [{
                "smart_label": "invoice",
                "scope": "organization",
                "score": 0.91,
                "threshold": 0.7
            }, {
                "smart_label": "urgent",
                "scope": "organization",
                "score": 0.12,
                "threshold": 0.7
            }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let message = client.inbox("ib_1").get_message("m1").await.unwrap();
    let scores = message.smart_label_scores.as_ref().unwrap();
    assert_eq!(scores.len(), 2);
    assert_eq!(scores[0].smart_label, "invoice");
    assert_eq!(
        scores[0].scope,
        agentmail::SmartLabelScopeType::Organization
    );
    assert!(scores[0].score > scores[0].threshold);
    assert!(scores[1].score < scores[1].threshold);

    // A message the API never scored carries no scores at all.
    let plain: agentmail::Message =
        serde_json::from_value(serde_json::json!({"message_id": "m2"})).unwrap();
    assert!(plain.smart_label_scores.is_none());
}
