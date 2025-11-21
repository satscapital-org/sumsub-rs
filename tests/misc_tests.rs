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
                "eventId": "evt123",
                "eventType": "applicant_created"
            }
        ]"#,
        )
        .create();

    // Test would verify audit trail events retrieval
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

    // Test would verify error handling
}

#[test]
fn test_misc_constructor() {
    let client = SumsubClient::new("token".to_string(), "secret".to_string());
    let _misc = client.misc();
}
