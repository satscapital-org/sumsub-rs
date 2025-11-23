use mockito::Server;
use sumsub_api::client::SumsubClient;
use sumsub_api::transactions::{
    BulkTransactionImportRequest, SetTransactionBlockRequest, SubmitTransactionRequest,
    TransactionApplicant, TransactionInfo,
};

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

    let request = SubmitTransactionRequest {
        txn_id: "txn123".to_string(),
        txn_date: "2024-01-01T00:00:00Z".to_string(),
        txn_type: "crypto".to_string(),
        applicant: TransactionApplicant {
            applicant_type: "individual".to_string(),
            external_user_id: "user123".to_string(),
            full_name: "John Doe".to_string(),
            place_of_birth: None,
            dob: None,
            address: None,
            device: None,
            institution_info: None,
            payment_method: None,
        },
        user_platform_event_info: None,
        info: None,
        counterparty: None,
        props: None,
    };

    let result = client.transactions().submit("app123", request).await;
    assert!(result.is_ok());
    let response = result.unwrap();
    assert_eq!(response.txn_id, "txn123");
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

    let request = SubmitTransactionRequest {
        txn_id: "txn123".to_string(),
        txn_date: "2024-01-01T00:00:00Z".to_string(),
        txn_type: "crypto".to_string(),
        applicant: TransactionApplicant {
            applicant_type: "individual".to_string(),
            external_user_id: "user123".to_string(),
            full_name: "John Doe".to_string(),
            place_of_birth: None,
            dob: None,
            address: None,
            device: None,
            institution_info: None,
            payment_method: None,
        },
        user_platform_event_info: None,
        info: None,
        counterparty: None,
        props: None,
    };

    let result = client
        .transactions()
        .submit_for_non_existing_applicant(request)
        .await;
    assert!(result.is_ok());
    let response = result.unwrap();
    assert_eq!(response.txn_id, "txn123");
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
            "deleted": 1
        }"#,
        )
        .create();

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let result = client.transactions().delete("txn123").await;
    assert!(result.is_ok());
    let response = result.unwrap();
    assert_eq!(response.deleted, 1);
}

#[tokio::test]
async fn test_bulk_import_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("POST", "/resources/kyt/misc/txns/import")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "createdCnt": 2
        }"#,
        )
        .create();

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let requests = vec![BulkTransactionImportRequest {
        applicant_id: Some("app123".to_string()),
        data: SubmitTransactionRequest {
            txn_id: "txn1".to_string(),
            txn_date: "2024-01-01T00:00:00Z".to_string(),
            txn_type: "crypto".to_string(),
            applicant: TransactionApplicant {
                applicant_type: "individual".to_string(),
                external_user_id: "user123".to_string(),
                full_name: "John Doe".to_string(),
                place_of_birth: None,
                dob: None,
                address: None,
                device: None,
                institution_info: None,
                payment_method: None,
            },
            user_platform_event_info: None,
            info: None,
            counterparty: None,
            props: None,
        },
    }];

    let result = client.transactions().bulk_import(requests).await;
    assert!(result.is_ok());
    let response = result.unwrap();
    assert_eq!(response.created_cnt, 2);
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
                "reviewStatus": "completed"
            }
        }"#,
        )
        .create();

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let result = client.transactions().get_data("txn123").await;
    assert!(result.is_ok());
    let response = result.unwrap();
    assert_eq!(response.txn_id, "txn123");
    assert_eq!(response.review.review_status, "completed");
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
                }
            ]
        }"#,
        )
        .create();

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let result = client.transactions().get_all_for_applicant("app123").await;
    assert!(result.is_ok());
    let transactions = result.unwrap();
    assert_eq!(transactions.len(), 1);
    assert_eq!(transactions[0].txn_id, "txn123");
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

    let request = SetTransactionBlockRequest {
        reason: "Suspicious activity".to_string(),
        control: "block".to_string(),
    };

    let result = client.transactions().set_block("txn123", request).await;
    assert!(result.is_ok());
    let response = result.unwrap();
    assert_eq!(response.txn_id, "txn123");
}

#[test]
fn test_transactions_constructor() {
    let client = SumsubClient::new("token".to_string(), "secret".to_string());
    let _transactions = client.transactions();
}
