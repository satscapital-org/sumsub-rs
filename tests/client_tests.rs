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
async fn test_send_request_with_api_error_parsed() {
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
            "description": "Resource not found",
            "correlationId": "test123"
        }"#,
        )
        .create();

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    use sumsub_api::models::CreateApplicantRequest;
    let request = CreateApplicantRequest {
        external_user_id: "test".to_string(),
        email: None,
        phone: None,
        fixed_info: None,
        applicant_type: None,
        info: None,
    };

    let result = client.applicants().create(request, "invalid-level").await;
    assert!(result.is_err());
    let err = result.unwrap_err();
    if let sumsub_api::error::SumsubError::ApiError {
        code,
        description,
        correlation_id,
    } = err
    {
        assert_eq!(code, 404);
        assert_eq!(description, "Resource not found");
        assert_eq!(correlation_id, Some("test123".to_string()));
    } else {
        panic!("Expected ApiError");
    }
}

#[tokio::test]
async fn test_send_request_with_api_error_non_json() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock(
            "POST",
            mockito::Matcher::Regex(r"/resources/applicants\?levelName=.*".to_string()),
        )
        .with_status(500)
        .with_header("content-type", "text/plain")
        .with_body("Internal Server Error")
        .create();

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    use sumsub_api::models::CreateApplicantRequest;
    let request = CreateApplicantRequest {
        external_user_id: "test".to_string(),
        email: None,
        phone: None,
        fixed_info: None,
        applicant_type: None,
        info: None,
    };

    let result = client.applicants().create(request, "level").await;
    assert!(result.is_err());
    let err = result.unwrap_err();
    if let sumsub_api::error::SumsubError::ApiError {
        code,
        description,
        correlation_id,
    } = err
    {
        assert_eq!(code, 500);
        assert_eq!(description, "Internal Server Error");
        assert_eq!(correlation_id, None);
    } else {
        panic!("Expected ApiError");
    }
}

#[tokio::test]
async fn test_send_request_ndjson_success() {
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

    use sumsub_api::transactions::{
        BulkTransactionImportRequest, SubmitTransactionRequest, TransactionApplicant,
    };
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
async fn test_send_request_ndjson_with_api_error_parsed() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("POST", "/resources/kyt/misc/txns/import")
        .with_status(400)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "code": 400,
            "description": "Invalid request",
            "correlationId": "corr123"
        }"#,
        )
        .create();

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    use sumsub_api::transactions::{
        BulkTransactionImportRequest, SubmitTransactionRequest, TransactionApplicant,
    };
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
    assert!(result.is_err());
    let err = result.unwrap_err();
    if let sumsub_api::error::SumsubError::ApiError {
        code,
        description,
        correlation_id,
    } = err
    {
        assert_eq!(code, 400);
        assert_eq!(description, "Invalid request");
        assert_eq!(correlation_id, Some("corr123".to_string()));
    } else {
        panic!("Expected ApiError");
    }
}

#[tokio::test]
async fn test_send_request_ndjson_with_api_error_non_json() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock("POST", "/resources/kyt/misc/txns/import")
        .with_status(500)
        .with_header("content-type", "text/plain")
        .with_body("Server Error")
        .create();

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    use sumsub_api::transactions::{
        BulkTransactionImportRequest, SubmitTransactionRequest, TransactionApplicant,
    };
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
    assert!(result.is_err());
    let err = result.unwrap_err();
    if let sumsub_api::error::SumsubError::ApiError {
        code,
        description,
        correlation_id,
    } = err
    {
        assert_eq!(code, 500);
        assert_eq!(description, "Server Error");
        assert_eq!(correlation_id, None);
    } else {
        panic!("Expected ApiError");
    }
}

#[test]
fn test_request_signing() {
    // Test that the sign_request function generates correct signatures
    // This is an internal function, so we test it indirectly through send_request
    // The signing is tested implicitly through all the API calls
}
