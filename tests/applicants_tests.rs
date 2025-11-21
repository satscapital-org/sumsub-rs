use mockito::Server;
use sumsub_api::client::SumsubClient;

#[tokio::test]
async fn test_create_applicant_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock(
            "POST",
            mockito::Matcher::Regex(r"/resources/applicants\?levelName=.*".to_string()),
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "id": "app123",
            "createdAt": "2024-01-01T00:00:00Z",
            "clientId": "client123",
            "inspectionId": "insp123",
            "externalUserId": "ext123",
            "email": "test@example.com",
            "review": {
                "reviewStatus": "pending"
            },
            "type": "individual"
        }"#,
        )
        .create();

    // Note: Would need to configure client to use mock server URL
}

#[tokio::test]
async fn test_create_applicant_with_error() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock(
            "POST",
            mockito::Matcher::Regex(r"/resources/applicants\?levelName=.*".to_string()),
        )
        .with_status(404)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "code": 404,
            "description": "Level not found",
            "correlationId": "test123"
        }"#,
        )
        .create();

    // Test would verify ApiError is returned
}

#[tokio::test]
async fn test_get_applicant_data_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("GET", "/resources/applicants/app123/one")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "id": "app123",
            "createdAt": "2024-01-01T00:00:00Z",
            "clientId": "client123",
            "inspectionId": "insp123",
            "externalUserId": "ext123",
            "review": {
                "reviewStatus": "completed"
            },
            "type": "individual"
        }"#,
        )
        .create();

    // Test would verify successful retrieval
}

#[test]
fn test_applicants_constructor() {
    let client = SumsubClient::new("token".to_string(), "secret".to_string());
    let applicants = client.applicants();

    // Verify the applicants module is properly constructed
    // (Integration test would verify actual functionality)
}
