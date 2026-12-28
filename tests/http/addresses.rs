use crate::common::*;

#[tokio::test]
async fn address_availability_at_org_and_pod_scopes() {
    let (server, client) = client().await;
    for p in [
        "/v0/addresses/availability",
        "/v0/pods/pod_1/addresses/availability",
    ] {
        Mock::given(method("GET"))
            .and(path(p))
            .and(query_param("username", "velvet"))
            .and(query_param("domain", "agentmail.to"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "available": false,
                "suggestions": ["velvet2", "velvet3"]
            })))
            .expect(1)
            .mount(&server)
            .await;
    }

    let org = client
        .org()
        .check_address_availability("velvet", Some("agentmail.to"))
        .await
        .unwrap();
    assert!(!org.available);
    assert_eq!(
        org.suggestions,
        vec!["velvet2".to_string(), "velvet3".to_string()]
    );

    let pod = client
        .pod("pod_1")
        .check_address_availability("velvet", Some("agentmail.to"))
        .await
        .unwrap();
    assert!(!pod.available);
}

#[tokio::test]
async fn address_availability_domain_is_optional() {
    let (server, client) = client().await;
    Mock::given(method("GET"))
        .and(path("/v0/addresses/availability"))
        .and(query_param("username", "velvet"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "available": true,
            "suggestions": []
        })))
        .expect(1)
        .mount(&server)
        .await;

    let result = client
        .org()
        .check_address_availability("velvet", None)
        .await
        .unwrap();
    assert!(result.available);
    assert!(result.suggestions.is_empty());
}
