//! Example: Complete Sumsub's "id-only" verification level
//!
//! This example demonstrates how to:
//! 1. Create an applicant with "id-only" verification level and personal information
//! 2. Upload a passport document image with detailed metadata
//! 3. Check applicant verification status
//! 4. Display the verification status
//!
//! # Usage
//!
//! Create a `.env` file in the `sumsub-rs` directory with:
//! ```
//! SUMSUB_APP_TOKEN=your_app_token
//! SUMSUB_SECRET_KEY=your_secret_key
//! ```
//!
//! Then run:
//! ```bash
//! cargo run --example id_only_verification
//! ```
//!
//! The example will automatically load environment variables from `.env` file.

use sumsub_api::client::SumsubClient;
use sumsub_api::models::{CreateApplicantRequest, FixedInfo};
use std::env;
use std::fs;
use uuid::Uuid;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load environment variables from .env file
    // Try loading from sumsub-rs/.env first, then fall back to .env in current directory
    dotenvy::from_filename("sumsub-rs/.env")
        .or_else(|_| dotenvy::from_filename(".env"))
        .or_else(|_| dotenvy::dotenv())
        .ok();
    
    // Read environment variables
    let app_token = env::var("SUMSUB_APP_TOKEN")
        .expect("SUMSUB_APP_TOKEN environment variable not set. Please set it in .env file or as an environment variable.");
    let secret_key = env::var("SUMSUB_SECRET_KEY")
        .expect("SUMSUB_SECRET_KEY environment variable not set. Please set it in .env file or as an environment variable.");

    println!("Creating Sumsub client...");
    let client = SumsubClient::new(app_token, secret_key);

    // Generate a unique external user ID for this example
    let external_user_id = format!("example-user-{}", Uuid::new_v4());
    println!("Using external user ID: {}", external_user_id);

    // Step 1: Create an applicant with "id-only" verification level
    println!("\nStep 1: Creating applicant with 'id-only' verification level...");
    
    // Prepare applicant information
    let fixed_info = FixedInfo {
        first_name: Some("Freya".to_string()),
        last_name: Some("Krause".to_string()),
        dob: Some("1982-03-24".to_string()), // Convert DD.MM.YYYY to YYYY-MM-DD
        country: Some("DEU".to_string()), // Germany
        ..Default::default()
    };
    
    let create_request = CreateApplicantRequest {
        external_user_id: external_user_id.clone(),
        phone: Some("+12225551212".to_string()),
        fixed_info: Some(fixed_info),
        ..Default::default()
    };

    let applicant = client
        .applicants()
        .create(create_request, "id-only")
        .await?;

    println!("✓ Applicant created successfully!");
    println!("  Applicant ID: {}", applicant.id);
    println!("  External User ID: {}", applicant.external_user_id);
    println!("  Review Status: {}", applicant.review.review_status);

    // Step 2: Read the passport image file
    println!("\nStep 2: Reading passport image file...");
    let image_path = "tests/fixtures/29346237-germany-passport.jpg";
    let image_data = fs::read(image_path)
        .map_err(|e| format!("Failed to read image file '{}': {}", image_path, e))?;
    
    println!("✓ Image file read successfully!");
    println!("  File: {}", image_path);
    println!("  Size: {} bytes", image_data.len());

    // Step 3: Upload the document with additional metadata
    println!("\nStep 3: Uploading passport document with metadata...");
    
    // Prepare document metadata
    // Note: Alias name and issue date are required fields
    let document_metadata = serde_json::json!({
        "number": "FX01ADA5A", // Passport number
        "issuedDate": "2020-11-10", // Issue date - required field (converted from DD.MM.YYYY to YYYY-MM-DD)
        "validUntil": "2030-11-10", // Document expiry - Convert DD.MM.YYYY to YYYY-MM-DD
        "firstName": "Freya",
        "lastName": "Krause",
        "firstNameEn": "Freya",
        "lastNameEn": "Krause",
        "dob": "1982-03-24", // Convert DD.MM.YYYY to YYYY-MM-DD
        "aliasName": "Krause, Freya" // Alias name - required field
    });
    
    let upload_result = client
        .applicants()
        .add_id_document(
            &applicant.id,
            "PASSPORT",
            "DEU", // Germany - 3-letter ISO country code
            &image_data,
            "29346237-germany-passport.jpg",
            Some(document_metadata),
        )
        .await?;

    println!("✓ Document uploaded successfully!");
    println!("  Response: {:#}", upload_result);

    // Step 4: Check applicant status
    // Note: For "id-only" level, we don't create actions - the verification happens automatically
    println!("\nStep 4: Checking applicant verification status...");
    
    // Wait a moment for processing
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
    
    let updated_applicant = client
        .applicants()
        .get_data(&applicant.id)
        .await?;

    println!("✓ Applicant status retrieved!");
    println!("  Applicant ID: {}", updated_applicant.id);
    println!("  Review Status: {}", updated_applicant.review.review_status);

    // Step 5: Display final verification status
    println!("\n=== Verification Summary ===");
    println!("Applicant ID: {}", updated_applicant.id);
    println!("External User ID: {}", updated_applicant.external_user_id);
    println!("Review Status: {}", updated_applicant.review.review_status);
    println!("Email: {:?}", updated_applicant.email);

    println!("\n✓ id-only verification process completed!");
    println!("\nNote: The verification may take some time to process.");
    println!("The review status will change from 'init' to 'pending', 'completed', etc.");
    println!("You can check the status later by fetching the applicant data.");

    Ok(())
}

