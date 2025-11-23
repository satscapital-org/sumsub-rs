use sumsub_api::error::SumsubError;

#[test]
fn test_serde_error_conversion() {
    let err = serde_json::from_str::<serde_json::Value>("invalid json").unwrap_err();
    let sumsub_err: SumsubError = err.into();
    assert!(matches!(sumsub_err, SumsubError::Serde(_)));
}

#[test]
fn test_api_error_display() {
    let err = SumsubError::ApiError {
        code: 404,
        description: "Not found".to_string(),
        correlation_id: Some("test123".to_string()),
    };
    let display = format!("{}", err);
    assert!(display.contains("404"));
    assert!(display.contains("Not found"));
}

#[test]
fn test_api_error_debug() {
    let err = SumsubError::ApiError {
        code: 404,
        description: "Not found".to_string(),
        correlation_id: None,
    };
    let debug = format!("{:?}", err);
    assert!(debug.contains("ApiError"));
}
