use mockito::Server;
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
            "applicantId": "app123",
            "actionType": "questionnaire"
        }"#,
        )
        .create();

    // Test would verify action creation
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
        .with_body(r#"{}"#)
        .create();

    // Test would verify check request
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
        .with_body(r#"[]"#)
        .create();

    // Test would verify action list retrieval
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
            "applicantId": "app123"
        }"#,
        )
        .create();

    // Test would verify single action retrieval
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
            "id": "q123"
        }"#,
        )
        .create();

    // Test would verify questionnaire addition
}

#[test]
fn test_actions_constructor() {
    let client = SumsubClient::new("token".to_string(), "secret".to_string());
    let _actions = client.actions();
}
