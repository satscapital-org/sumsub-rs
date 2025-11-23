use mockito::Server;
use sumsub_api::client::SumsubClient;
use sumsub_api::travel_rule::{
    ConfirmWalletOwnershipRequest, ImportWalletAddressesRequest, InitiateSdkRequest,
    OwnershipStatus, PatchTransactionRequest,
};

#[tokio::test]
async fn test_initiate_sdk_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("POST", "/resources/tr/sdk/init")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "success": true
        }"#,
        )
        .create();

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let request = InitiateSdkRequest {
        txn_id: "txn123".to_string(),
        user_id: "user123".to_string(),
    };

    let result = client.travel_rule().initiate_sdk(request).await;
    assert!(result.is_ok());
    let response = result.unwrap();
    assert!(response.success);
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
            "id": "txn123",
            "createdAt": "2024-01-01T00:00:00Z",
            "clientId": "client123",
            "applicantId": "app123",
            "txnId": "txn123",
            "type": "crypto",
            "review": {
                "reviewId": "rev123",
                "attemptId": "att123",
                "attemptCnt": 1,
                "levelName": "basic",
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

    let request = PatchTransactionRequest {
        txn_chain_id: "chain123".to_string(),
    };

    let result = client
        .travel_rule()
        .patch_transaction_with_chain_id("txn123", request)
        .await;
    assert!(result.is_ok());
    let response = result.unwrap();
    assert_eq!(response.txn_id, "txn123");
}

#[tokio::test]
async fn test_confirm_or_reject_ownership_confirmed() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("POST", "/resources/kyt/txns/txn123/ownership/confirmed")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "id": "txn123",
            "createdAt": "2024-01-01T00:00:00Z",
            "clientId": "client123",
            "applicantId": "app123",
            "txnId": "txn123",
            "type": "crypto",
            "review": {
                "reviewId": "rev123",
                "attemptId": "att123",
                "attemptCnt": 1,
                "levelName": "basic",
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

    let result = client
        .travel_rule()
        .confirm_or_reject_ownership("txn123", OwnershipStatus::Confirmed)
        .await;
    assert!(result.is_ok());
    let response = result.unwrap();
    assert_eq!(response.txn_id, "txn123");
}

#[tokio::test]
async fn test_confirm_or_reject_ownership_rejected() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("POST", "/resources/kyt/txns/txn123/ownership/rejected")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "id": "txn123",
            "createdAt": "2024-01-01T00:00:00Z",
            "clientId": "client123",
            "applicantId": "app123",
            "txnId": "txn123",
            "type": "crypto",
            "review": {
                "reviewId": "rev123",
                "attemptId": "att123",
                "attemptCnt": 1,
                "levelName": "basic",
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

    let result = client
        .travel_rule()
        .confirm_or_reject_ownership("txn123", OwnershipStatus::Rejected)
        .await;
    assert!(result.is_ok());
    let response = result.unwrap();
    assert_eq!(response.txn_id, "txn123");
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
            "id": "txn123",
            "createdAt": "2024-01-01T00:00:00Z",
            "clientId": "client123",
            "applicantId": "app123",
            "txnId": "txn123",
            "type": "crypto",
            "review": {
                "reviewId": "rev123",
                "attemptId": "att123",
                "attemptCnt": 1,
                "levelName": "basic",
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

    let request = ConfirmWalletOwnershipRequest {
        public_key: "pubkey123".to_string(),
        signature: "sig123".to_string(),
    };

    let result = client
        .travel_rule()
        .confirm_wallet_ownership("txn123", request)
        .await;
    assert!(result.is_ok());
    let response = result.unwrap();
    assert_eq!(response.txn_id, "txn123");
}

#[tokio::test]
async fn test_import_wallet_addresses_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("POST", "/resources/kyt/txns/-/importAddress")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "imported": 2,
            "notImported": 0,
            "failed": 0
        }"#,
        )
        .create();

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let requests = vec![ImportWalletAddressesRequest {
        address: "0x123".to_string(),
        currency: "ETH".to_string(),
        network: "ethereum".to_string(),
    }];

    let result = client.travel_rule().import_wallet_addresses(requests).await;
    assert!(result.is_ok());
    let response = result.unwrap();
    assert_eq!(response.imported, 2);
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
