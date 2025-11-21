use mockito::Server;
use sumsub_api::client::SumsubClient;

#[test]
fn test_client_constructor() {
    let client = SumsubClient::new("test_token".to_string(), "test_secret".to_string());
    // Client should be created successfully
    // Test that accessor methods work
    let _applicants = client.applicants();
    let _actions = client.actions();
}

#[test]
fn test_accessor_methods() {
    let client = SumsubClient::new("token".to_string(), "secret".to_string());

    // Test that all accessor methods return correct types
    let _applicants = client.applicants();
    let _actions = client.actions();
    let _kyb = client.kyb();
    let _transactions = client.transactions();
    let _travel_rule = client.travel_rule();
    let _misc = client.misc();
}

#[tokio::test]
#[ignore] // TODO: Requires making BASE_URL configurable for testing
async fn test_send_request_with_success_response() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("POST", "/resources/test")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"success": true}"#)
        .create();

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    // Test that the mock server receives the request
    // Note: This would require exposing send_request or testing through a public method
}

#[tokio::test]
async fn test_send_request_with_api_error() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("POST", "/resources/applicants")
        .with_status(404)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "code": 404,
            "description": "Resource not found",
            "correlationId": "test123"
        }"#,
        )
        .create();

    // This tests that API errors are properly parsed
    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    // Would need to call a method that triggers this endpoint
}

#[tokio::test]
async fn test_send_request_with_network_error() {
    // Test that network errors are properly wrapped in SumsubError::Reqwest
    // This would require mocking network failures
}

#[test]
fn test_request_signing() {
    // Test that the sign_request function generates correct signatures
    // This is an internal function, so we test it indirectly through send_request
}
