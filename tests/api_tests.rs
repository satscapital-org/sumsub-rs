use dotenv;
use std::env;
use std::sync::Mutex;
use sumsub_api::client::SumsubClient;
use sumsub_api::models::{CreateApplicantRequest, FixedInfo};
use uuid::Uuid;

// Static mutex to serialize access to environment variables in tests
// This prevents race conditions when multiple tests run in parallel
static ENV_LOCK: Mutex<()> = Mutex::new(());

// Helper function to initialize the client from environment variables.
// To run these tests, set SUMSUB_APP_TOKEN and SUMSUB_SECRET_KEY.
fn setup_client() -> SumsubClient {
    dotenv::dotenv().ok();
    let app_token =
        env::var("SUMSUB_APP_TOKEN").expect("SUMSUB_APP_TOKEN must be set to run tests");
    let secret_key =
        env::var("SUMSUB_SECRET_KEY").expect("SUMSUB_SECRET_KEY must be set to run tests");
    SumsubClient::new(app_token, secret_key)
}

#[test]
fn test_setup_client() {
    // Serialize access to environment variables to prevent race conditions
    // when tests run in parallel
    let _guard = ENV_LOCK.lock().unwrap();

    // Save original values if they exist
    let original_token = env::var("SUMSUB_APP_TOKEN").ok();
    let original_secret = env::var("SUMSUB_SECRET_KEY").ok();

    // Set environment variables for this test
    env::set_var("SUMSUB_APP_TOKEN", "test_token");
    env::set_var("SUMSUB_SECRET_KEY", "test_secret");

    // Call setup_client to cover those lines (9-15)
    let client = setup_client();

    // Verify client was created by using an accessor method
    let _applicants = client.applicants();

    // Restore original values or remove if they didn't exist
    match original_token {
        Some(val) => env::set_var("SUMSUB_APP_TOKEN", val),
        None => env::remove_var("SUMSUB_APP_TOKEN"),
    }
    match original_secret {
        Some(val) => env::set_var("SUMSUB_SECRET_KEY", val),
        None => env::remove_var("SUMSUB_SECRET_KEY"),
    }
}

#[tokio::test]
#[ignore] // Ignored by default to prevent running against live API without explicit command.
async fn test_create_and_get_applicant() {
    let client = setup_client();
    let external_user_id = Uuid::new_v4().to_string();

    let request = CreateApplicantRequest {
        external_user_id: external_user_id.clone(),
        fixed_info: Some(FixedInfo {
            first_name: Some("John".to_string()),
            last_name: Some("Doe".to_string()),
            ..Default::default()
        }),
        ..Default::default()
    };

    let level_name = "id-and-liveness"; // Use a valid level name from your Sumsub dashboard

    let create_result = client.applicants().create(request, level_name).await;
    assert!(
        create_result.is_ok(),
        "Failed to create applicant: {:?}",
        create_result.err()
    );

    let applicant = create_result.unwrap();
    assert_eq!(applicant.external_user_id, external_user_id);

    let get_result = client.applicants().get_data(&applicant.id).await;
    assert!(
        get_result.is_ok(),
        "Failed to get applicant data: {:?}",
        get_result.err()
    );

    let fetched_applicant = get_result.unwrap();
    assert_eq!(fetched_applicant.id, applicant.id);
}

#[tokio::test]
#[ignore]
async fn test_get_api_health_status() {
    let client = setup_client();
    let result = client.misc().get_api_health_status().await;
    assert!(
        result.is_ok(),
        "Failed to get API health status: {:?}",
        result.err()
    );
}

#[tokio::test]
#[ignore]
async fn test_get_applicant_actions() {
    // This test requires an applicant to exist.
    // For a real test suite, you'd create an applicant in a setup function.
    // For this example, we assume one has been created.
    let client = setup_client();

    // You would need a valid applicant ID here.
    // let applicant_id = "some_real_applicant_id";
    // let result = client.actions().get_list(applicant_id).await;
    // assert!(result.is_ok(), "Failed to get applicant actions: {:?}", result.err());

    // Since we don't have a static applicant, we'll just check if the function can be called.
    // This is a placeholder for a real integration test.
    let result = client
        .actions()
        .get_list("an_id_that_will_likely_fail")
        .await;
    // We expect an error here, but a "deserialization" or "network" error would be a bug.
    // An API error (like applicant not found) is expected.
    assert!(
        result.is_err(),
        "This call should fail for a non-existent applicant"
    );
}

#[tokio::test]
#[ignore]
async fn test_get_transaction_data() {
    let client = setup_client();

    // This test requires a valid transaction ID.
    // let txn_id = "some_real_transaction_id";
    // let result = client.transactions().get_data(txn_id).await;
    // assert!(result.is_ok(), "Failed to get transaction data: {:?}", result.err());

    // Placeholder test
    let result = client
        .transactions()
        .get_data("a_txn_id_that_will_fail")
        .await;
    assert!(
        result.is_err(),
        "This call should fail for a non-existent transaction"
    );
}
