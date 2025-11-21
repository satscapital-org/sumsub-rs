use mockito::Server;
use sumsub_api::client::SumsubClient;
use sumsub_api::kyb::{
    BeneficiaryInfo, CompanyInfo, ExistingBeneficiary, LinkBeneficiaryRequest, NewBeneficiary,
};
use sumsub_api::models::FixedInfo;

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

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let request = LinkBeneficiaryRequest::Existing(ExistingBeneficiary {
        applicant_id: "beneficiary123".to_string(),
        types: vec!["UBO".to_string()],
        share_size: Some(50.0),
    });

    let result = client.kyb().link_beneficiary("app123", request).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_link_beneficiary_new() {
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

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let request = LinkBeneficiaryRequest::New(NewBeneficiary {
        types: vec!["UBO".to_string()],
        beneficiary_info: BeneficiaryInfo {
            first_name: "John".to_string(),
            last_name: "Doe".to_string(),
            dob: Some("1990-01-01".to_string()),
            email: Some("john@example.com".to_string()),
            tax_residence_country: Some("US".to_string()),
        },
        share_size: Some(25.0),
    });

    let result = client.kyb().link_beneficiary("app123", request).await;
    assert!(result.is_ok());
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

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let result = client
        .kyb()
        .unlink_beneficiary("app123", "beneficiary123")
        .await;
    assert!(result.is_ok());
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
            "companyName": "Test Corp",
            "registrationNumber": "REG123",
            "country": "US"
        }"#,
        )
        .create();

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let company_info = CompanyInfo {
        company_name: "Test Corp".to_string(),
        registration_number: "REG123".to_string(),
        country: "US".to_string(),
        incorporated_on: None,
        company_type: None,
        email: None,
        phone: None,
        website: None,
        address: None,
    };

    let result = client
        .kyb()
        .change_extracted_company_data("app123", company_info)
        .await;
    assert!(result.is_ok());
    let response = result.unwrap();
    assert_eq!(response.company_name, "Test Corp");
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

    let client = SumsubClient::new_with_base_url(
        "test_token".to_string(),
        "test_secret".to_string(),
        server.url(),
    );

    let fixed_info = FixedInfo {
        country: Some("US".to_string()),
        first_name: None,
        last_name: None,
        dob: None,
        place_of_birth: None,
        company_info: None,
    };

    let result = client
        .kyb()
        .change_provided_company_data("app123", fixed_info)
        .await;
    assert!(result.is_ok());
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
            "checks": [
                {
                    "answer": "GREEN",
                    "createdAt": "2024-01-01T00:00:00Z",
                    "companyCheckInfo": {
                        "companyName": "Test Corp",
                        "companyNumber": "REG123",
                        "status": "ACTIVE",
                        "type": "LLC",
                        "source": "test",
                        "sourceUrl": "https://example.com"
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

    let result = client
        .kyb()
        .get_additional_company_check_data("app123")
        .await;
    assert!(result.is_ok());
    let response = result.unwrap();
    assert_eq!(response.checks.len(), 1);
    assert_eq!(response.checks[0].answer, "GREEN");
}

#[test]
fn test_kyb_constructor() {
    let client = SumsubClient::new("token".to_string(), "secret".to_string());
    let _kyb = client.kyb();
}
