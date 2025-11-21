use mockito::Server;
use std::collections::HashMap;
use sumsub_api::actions::{CreateApplicantActionRequest, Questionnaire};
use sumsub_api::client::SumsubClient;

#[tokio::test]
async fn test_create_action_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock(
            "POST",
            mockito::Matcher::Regex(r"/resources/applicantActions/-/forApplicant/.*".to_string()),
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "id": "action123",
            "createdAt": "2024-01-01T00:00:00Z",
            "clientId": "client123",
            "externalActionId": "ext_action123",
            "applicantId": "app123",
            "type": "questionnaire",
            "review": {
                "reviewId": "rev123",
                "attemptId": "att123",
                "attemptCnt": 1,
                "levelName": "basic-kyc",
                "createDate": "2024-01-01T00:00:00Z",
                "reviewStatus": "pending"
            }
        }"#,
        )
        .create();

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let request = CreateApplicantActionRequest {
        external_action_id: "ext_action123".to_string(),
        email: Some("test@example.com".to_string()),
        phone: None,
        payment_source: None,
        questionnaires: None,
    };

    let result = client
        .actions()
        .create("app123", "basic-kyc", request)
        .await;
    assert!(result.is_ok());
    let action = result.unwrap();
    assert_eq!(action.id, "action123");
    assert_eq!(action.applicant_id, "app123");
}

#[tokio::test]
async fn test_request_check_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock(
            "POST",
            "/resources/applicantActions/action123/review/status/pending",
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "id": "action123",
            "createdAt": "2024-01-01T00:00:00Z",
            "clientId": "client123",
            "externalActionId": "ext_action123",
            "applicantId": "app123",
            "review": {
                "reviewId": "rev123",
                "attemptId": "att123",
                "attemptCnt": 1,
                "levelName": "basic-kyc",
                "createDate": "2024-01-01T00:00:00Z",
                "reviewStatus": "pending"
            }
        }"#,
        )
        .create();

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let result = client.actions().request_check("action123").await;
    assert!(result.is_ok());
    let response = result.unwrap();
    assert_eq!(response.id, "action123");
}

#[tokio::test]
async fn test_get_action_list_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock(
            "GET",
            mockito::Matcher::Regex(r"/resources/applicantActions/-;applicantId=.*".to_string()),
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "items": [
                {
                    "id": "action123",
                    "createdAt": "2024-01-01T00:00:00Z",
                    "clientId": "client123",
                    "externalActionId": "ext_action123",
                    "applicantId": "app123",
                    "type": "questionnaire",
                    "review": {
                        "reviewId": "rev123",
                        "attemptId": "att123",
                        "attemptCnt": 1,
                        "levelName": "basic-kyc",
                        "createDate": "2024-01-01T00:00:00Z",
                        "reviewStatus": "pending"
                    }
                }
            ],
            "totalItems": 1
        }"#,
        )
        .create();

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let result = client.actions().get_list("app123").await;
    assert!(result.is_ok());
    let response = result.unwrap();
    assert_eq!(response.items.len(), 1);
    assert_eq!(response.total_items, 1);
}

#[tokio::test]
async fn test_get_one_action_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("GET", "/resources/applicantActions/action123/one")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "id": "action123",
            "createdAt": "2024-01-01T00:00:00Z",
            "clientId": "client123",
            "externalActionId": "ext_action123",
            "applicantId": "app123",
            "type": "questionnaire",
            "review": {
                "reviewId": "rev123",
                "attemptId": "att123",
                "attemptCnt": 1,
                "levelName": "basic-kyc",
                "createDate": "2024-01-01T00:00:00Z",
                "reviewStatus": "pending"
            }
        }"#,
        )
        .create();

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let result = client.actions().get_one("action123").await;
    assert!(result.is_ok());
    let action = result.unwrap();
    assert_eq!(action.id, "action123");
    assert_eq!(action.applicant_id, "app123");
}

#[tokio::test]
async fn test_add_questionnaire_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock(
            "POST",
            "/resources/applicantActions/action123/questionnaires",
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "id": "q123",
            "sections": {}
        }"#,
        )
        .create();

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let questionnaire = Questionnaire {
        id: "q123".to_string(),
        sections: HashMap::new(),
    };

    let result = client
        .actions()
        .add_questionnaire("action123", questionnaire)
        .await;
    assert!(result.is_ok());
    let response = result.unwrap();
    assert_eq!(response.id, "q123");
}

#[test]
fn test_actions_constructor() {
    let client = SumsubClient::new("token".to_string(), "secret".to_string());
    let _actions = client.actions();
}
