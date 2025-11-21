use sumsub_api::models::{Applicant, CreateApplicantRequest, FixedInfo, Info, Review};

#[test]
fn test_create_applicant_request_serialization() {
    let request = CreateApplicantRequest {
        external_user_id: "test123".to_string(),
        email: Some("test@example.com".to_string()),
        phone: Some("+1234567890".to_string()),
        fixed_info: Some(FixedInfo {
            first_name: Some("John".to_string()),
            last_name: Some("Doe".to_string()),
            country: Some("USA".to_string()),
            dob: Some("1990-01-01".to_string()),
            place_of_birth: Some("New York".to_string()),
            company_info: None,
        }),
        applicant_type: Some("individual".to_string()),
        info: None,
    };

    let json = serde_json::to_value(&request).unwrap();
    assert_eq!(json["externalUserId"], "test123");
    assert_eq!(json["email"], "test@example.com");
    assert_eq!(json["phone"], "+1234567890");
    assert_eq!(json["type"], "individual");
    assert_eq!(json["fixedInfo"]["firstName"], "John");
    assert_eq!(json["fixedInfo"]["lastName"], "Doe");
}

#[test]
fn test_create_applicant_request_optional_fields() {
    let request = CreateApplicantRequest {
        external_user_id: "test123".to_string(),
        email: None,
        phone: None,
        fixed_info: None,
        applicant_type: None,
        info: None,
    };

    let json = serde_json::to_value(&request).unwrap();
    assert_eq!(json["externalUserId"], "test123");
    assert!(json.get("email").is_none());
    assert!(json.get("phone").is_none());
}

#[test]
fn test_applicant_deserialization() {
    let json = r#"{
        "id": "app123",
        "createdAt": "2024-01-01T00:00:00Z",
        "clientId": "client123",
        "inspectionId": "insp123",
        "externalUserId": "ext123",
        "email": "test@example.com",
        "phone": "+1234567890",
        "applicantPlatform": "web",
        "review": {
            "reviewStatus": "completed"
        },
        "type": "individual"
    }"#;

    let applicant: Applicant = serde_json::from_str(json).unwrap();
    assert_eq!(applicant.id, "app123");
    assert_eq!(applicant.external_user_id, "ext123");
    assert_eq!(applicant.email, Some("test@example.com".to_string()));
    assert_eq!(applicant.review.review_status, "completed");
}

#[test]
fn test_review_deserialization() {
    let json = r#"{"reviewStatus": "pending"}"#;
    let review: Review = serde_json::from_str(json).unwrap();
    assert_eq!(review.review_status, "pending");
}

#[test]
fn test_fixed_info_round_trip() {
    let fixed_info = FixedInfo {
        country: Some("USA".to_string()),
        first_name: Some("Jane".to_string()),
        last_name: Some("Smith".to_string()),
        dob: Some("1985-05-15".to_string()),
        place_of_birth: Some("Boston".to_string()),
        company_info: None,
    };

    let json = serde_json::to_string(&fixed_info).unwrap();
    let deserialized: FixedInfo = serde_json::from_str(&json).unwrap();

    assert_eq!(deserialized.country, fixed_info.country);
    assert_eq!(deserialized.first_name, fixed_info.first_name);
    assert_eq!(deserialized.last_name, fixed_info.last_name);
    assert_eq!(deserialized.dob, fixed_info.dob);
}

#[test]
fn test_info_with_company_info() {
    let info = Info { company_info: None };

    let json = serde_json::to_value(&info).unwrap();
    assert!(json.is_object());
}
