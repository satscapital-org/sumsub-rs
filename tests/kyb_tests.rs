use mockito::Server;
use sumsub_api::client::SumsubClient;

#[tokio::test]
async fn test_link_beneficiary_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock(
            "POST",
            mockito::Matcher::Regex(
                r"/resources/applicants/.*/fixedInfo/companyInfo/beneficiaries".to_string(),
            ),
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body("")
        .create();

    // Test would verify beneficiary linking
}

#[tokio::test]
async fn test_unlink_beneficiary_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock(
            "DELETE",
            mockito::Matcher::Regex(
                r"/resources/applicants/.*/fixedInfo/companyInfo/beneficiaries/.*".to_string(),
            ),
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body("")
        .create();

    // Test would verify beneficiary unlinking
}

#[tokio::test]
async fn test_change_extracted_company_data_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock(
            "PATCH",
            mockito::Matcher::Regex(r"/resources/applicants/.*/info/companyInfo".to_string()),
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "companyName": "Test Corp"
        }"#,
        )
        .create();

    // Test would verify company data update
}

#[tokio::test]
async fn test_change_provided_company_data_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock(
            "PATCH",
            mockito::Matcher::Regex(r"/resources/applicants/.*/fixedInfo".to_string()),
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body("")
        .create();

    // Test would verify provided data update
}

#[tokio::test]
async fn test_get_additional_company_check_data_success() {
    let mut server = Server::new_async().await;

    let _mock = server
        .mock(
            "GET",
            mockito::Matcher::Regex(
                r"/resources/checks/latest\?type=COMPANY&applicantId=.*".to_string(),
            ),
        )
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(
            r#"{
            "checkId": "check123"
        }"#,
        )
        .create();

    // Test would verify check data retrieval
}

#[test]
fn test_kyb_constructor() {
    let client = SumsubClient::new("token".to_string(), "secret".to_string());
    let _kyb = client.kyb();
}
