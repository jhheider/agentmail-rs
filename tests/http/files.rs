use crate::common::*;

#[tokio::test]
async fn inbox_files_lifecycle_and_download() {
    let (server, client) = client().await;

    Mock::given(method("POST"))
        .and(path("/v0/inboxes/ib_1/files"))
        .and(body_json(serde_json::json!({
            "path": "/reports/q4.pdf",
            "size": 128,
            "sha256": "deadbeef",
            "content_type": "application/pdf"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "file_id": "file_1",
            "inbox_id": "ib_1",
            "email": "bot@agentmail.to",
            "path": "/reports/q4.pdf",
            "name": "q4.pdf",
            "size": 128,
            "content_type": "application/pdf",
            "sha256": "deadbeef",
            "status": "pending",
            "created_at": "2026-12-08T00:00:00Z",
            "updated_at": "2026-12-08T00:00:00Z",
            "upload": {
                "method": "PUT",
                "url": "https://upload.example/put",
                "headers": {"x-amz-checksum-sha256": "abc"},
                "expires_at": "2026-12-08T01:00:00Z"
            }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let created = client
        .inbox("ib_1")
        .create_file(agentmail::CreateInboxFile {
            path: "/reports/q4.pdf".into(),
            size: 128,
            sha256: "deadbeef".into(),
            content_type: Some("application/pdf".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(created.file.file_id, "file_1");
    assert_eq!(created.file.status, Some(agentmail::FileStatus::Pending));
    assert_eq!(created.upload.as_ref().unwrap().method, "PUT");

    Mock::given(method("POST"))
        .and(path("/v0/inboxes/ib_1/files/file_1/complete"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "file_id": "file_1",
            "path": "/reports/q4.pdf",
            "status": "ready",
            "download_url": format!("{}/s3/file_1", server.uri()),
            "download_expires_at": "2026-12-08T01:00:00Z"
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/s3/file_1"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(b"pdf-bytes".as_slice()))
        .expect(1)
        .mount(&server)
        .await;

    let completed = client.inbox("ib_1").complete_file("file_1").await.unwrap();
    assert_eq!(completed.status, Some(agentmail::FileStatus::Ready));
    let bytes = client.download_file(&completed).await.unwrap();
    assert_eq!(bytes, b"pdf-bytes");

    Mock::given(method("GET"))
        .and(path("/v0/inboxes/ib_1/files"))
        .and(query_param("path_prefix", "/reports/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "limit": 50,
            "files": [{
                "file_id": "file_1",
                "path": "/reports/q4.pdf",
                "status": "ready"
            }]
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v0/inboxes/ib_1/files/file_1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "file_id": "file_1",
            "path": "/reports/q4.pdf",
            "status": "ready"
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/v0/inboxes/ib_1/files/file_1"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;

    let listed = client
        .inbox("ib_1")
        .list_all_files(agentmail::InboxFileListFilters {
            path_prefix: Some("/reports/".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(listed.len(), 1);
    assert!(matches!(
        client.download_file(&listed[0]).await,
        Err(agentmail::Error::NoDownloadUrl)
    ));

    let fetched = client.inbox("ib_1").get_file("file_1").await.unwrap();
    assert_eq!(fetched.path, "/reports/q4.pdf");

    client.inbox("ib_1").delete_file("file_1").await.unwrap();
}
