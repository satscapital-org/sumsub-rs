use mockito::Server;
use sumsub_api::client::SumsubClient;

#[tokio::test]
async fn test_submit_transaction_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock(
            "POST",
            mockito::Matcher::Regex(r"/resources/applicants/.*/kyt/txns/-/data".to_string()),
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "txnId": "txn123",
            "status": "pending"
        }"#,
        )
        .create();

    // Test would verify transaction submission
}

#[tokio::test]
async fn test_submit_for_non_existing_applicant_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("POST", "/resources/applicants/-/kyt/txns/-/data")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "txnId": "txn123",
            "applicantId": "app123"
        }"#,
        )
        .create();

    // Test would verify transaction submission for new applicant
}

#[tokio::test]
async fn test_delete_transaction_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("DELETE", "/resources/kyt/txns/txn123")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "txnId": "txn123",
            "deleted": true
        }"#,
        )
        .create();

    // Test would verify transaction deletion
}

#[tokio::test]
async fn test_bulk_import_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("POST", "/resources/kyt/txns/bulk")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"[]"#)
        .create();

    // Test would verify bulk transaction import
}

#[tokio::test]
async fn test_get_transaction_data_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("GET", "/resources/kyt/txns/txn123")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "txnId": "txn123",
            "status": "completed"
        }"#,
        )
        .create();

    // Test would verify transaction data retrieval
}

#[tokio::test]
async fn test_get_all_for_applicant_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock(
            "GET",
            mockito::Matcher::Regex(r"/resources/kyt/txns\?applicantId=.*".to_string()),
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "list": [
                {
                    "txnId": "txn123"
                }
            ]
        }"#,
        )
        .create();

    // Test would verify applicant transactions retrieval
}

#[tokio::test]
async fn test_set_block_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("POST", "/resources/kyt/txns/txn123/block")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "txnId": "txn123",
            "blocked": true
        }"#,
        )
        .create();

    // Test would verify block status setting
}

#[test]
fn test_transactions_constructor() {
    let client = SumsubClient::new("token".to_string(), "secret".to_string());
    let _transactions = client.transactions();
}
