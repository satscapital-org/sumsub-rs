use mockito::Server;
use sumsub_api::client::SumsubClient;
use sumsub_api::models::CreateApplicantRequest;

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

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let request = CreateApplicantRequest {
        external_user_id: "ext123".to_string(),
        email: Some("test@example.com".to_string()),
        phone: None,
        fixed_info: None,
        applicant_type: Some("individual".to_string()),
        info: None,
    };

    let result = client.applicants().create(request, "basic-kyc").await;
    assert!(result.is_ok());
    let applicant = result.unwrap();
    assert_eq!(applicant.id, "app123");
    assert_eq!(applicant.external_user_id, "ext123");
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

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let request = CreateApplicantRequest {
        external_user_id: "ext123".to_string(),
        email: None,
        phone: None,
        fixed_info: None,
        applicant_type: None,
        info: None,
    };

    let result = client.applicants().create(request, "invalid-level").await;
    assert!(result.is_err());

    // Verify it's an ApiError
    let err = result.unwrap_err();
    assert!(matches!(
        err,
        sumsub_api::error::SumsubError::ApiError { .. }
    ));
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

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let result = client.applicants().get_data("app123").await;
    assert!(result.is_ok());
    let applicant = result.unwrap();
    assert_eq!(applicant.id, "app123");
    assert_eq!(applicant.external_user_id, "ext123");
    assert_eq!(applicant.review.review_status, "completed");
}

#[tokio::test]
async fn test_get_applicant_data_with_error() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("GET", "/resources/applicants/app123/one")
        .with_status(500)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "code": 500,
            "description": "Internal server error",
            "correlationId": "test123"
        }"#,
        )
        .create();

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let result = client.applicants().get_data("app123").await;
    assert!(result.is_err());

    let err = result.unwrap_err();
    assert!(matches!(
        err,
        sumsub_api::error::SumsubError::ApiError { .. }
    ));
}

#[test]
fn test_applicants_constructor() {
    let client = SumsubClient::new("token".to_string(), "secret".to_string());
    let applicants = client.applicants();

    // Verify the applicants module is properly constructed
    // (Integration test would verify actual functionality)
}
