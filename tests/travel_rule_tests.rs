use mockito::Server;
use sumsub_api::client::SumsubClient;
use sumsub_api::travel_rule::OwnershipStatus;

#[tokio::test]
async fn test_initiate_sdk_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("POST", "/resources/tr/sdk/init")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "sessionId": "sess123"
        }"#,
        )
        .create();

    // Test would verify SDK initiation
}

#[tokio::test]
async fn test_patch_transaction_with_chain_id_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("PATCH", "/resources/kyt/txns/txn123/data/info")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "txnId": "txn123"
        }"#,
        )
        .create();

    // Test would verify transaction patching
}

#[tokio::test]
async fn test_confirm_or_reject_ownership_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock(
            "POST",
            mockito::Matcher::Regex(r"/resources/kyt/txns/.*/ownership/.*".to_string()),
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "txnId": "txn123",
            "ownership": "confirmed"
        }"#,
        )
        .create();

    // Test would verify ownership confirmation
}

#[tokio::test]
async fn test_confirm_wallet_ownership_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("POST", "/resources/kyt/txns/txn123/travelRuleOwnership")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "txnId": "txn123"
        }"#,
        )
        .create();

    // Test would verify wallet ownership confirmation
}

#[tokio::test]
async fn test_import_wallet_addresses_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("POST", "/resources/tr/addresses/bulk")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"[]"#)
        .create();

    // Test would verify wallet addresses import
}

#[test]
fn test_ownership_status_display() {
    assert_eq!(OwnershipStatus::Confirmed.to_string(), "confirmed");
    assert_eq!(OwnershipStatus::Rejected.to_string(), "rejected");
}

#[test]
fn test_travel_rule_constructor() {
    let client = SumsubClient::new("token".to_string(), "secret".to_string());
    let _travel_rule = client.travel_rule();
}
