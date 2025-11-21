use mockito::Server;
use sumsub_api::client::SumsubClient;

#[tokio::test]
async fn test_get_audit_trail_events_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("GET", "/resources/auditTrailEvents/")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"[
            {
                "ts": "2024-01-01T00:00:00Z",
                "clientId": "client123",
                "activity": "applicant_created",
                "subjectName": "test",
                "ip": "127.0.0.1",
                "correlationId": "corr123"
            }
        ]"#,
        )
        .create();

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let result = client.misc().get_audit_trail_events().await;
    assert!(result.is_ok());
    let events = result.unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].activity, "applicant_created");
}

#[tokio::test]
async fn test_get_api_health_status_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("GET", "/resources/status/api")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{}"#)
        .create();

    let client =
        SumsubClient::new_with_base_url("test".to_string(), "secret".to_string(), server.url());

    let result = client.misc().get_api_health_status().await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_get_audit_trail_events_with_error() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("GET", "/resources/auditTrailEvents/")
        .with_status(500)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "code": 500,
            "description": "Internal server error"
        }"#,
        )
        .create();

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let result = client.misc().get_audit_trail_events().await;
    assert!(result.is_err());

    let err = result.unwrap_err();
    assert!(matches!(
        err,
        sumsub_api::error::SumsubError::ApiError { .. }
    ));
}

#[test]
fn test_misc_constructor() {
    let client = SumsubClient::new("token".to_string(), "secret".to_string());
    let _misc = client.misc();
}
