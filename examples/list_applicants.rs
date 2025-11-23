//! Example: List applicants from Sumsub API
//!
//! This example demonstrates how to:
//! 1. Connect to the Sumsub API
//! 2. Retrieve a list of applicants with pagination
//! 3. Display applicant information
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
//! cargo run --example list_applicants
//! ```
//!
//! The example will automatically load environment variables from `.env` file.

use sumsub_api::client::SumsubClient;
use std::env;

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

    // Step 1: List applicants with pagination
    println!("\nStep 1: Fetching list of applicants...");
    println!("Fetching first 20 applicants...");
    
    let applicant_list = client
        .applicants()
        .list(Some(20), Some(0))
        .await?;

    println!("✓ Applicants retrieved successfully!");
    println!("\n=== Summary ===");
    println!("Applicants in this page: {}", applicant_list.list.items.len());

    // Step 2: Display applicant details
    if applicant_list.list.items.is_empty() {
        println!("\nNo applicants found.");
    } else {
        println!("\n=== Applicant Details ===");
        for (index, applicant) in applicant_list.list.items.iter().enumerate() {
            println!("\n{}. Applicant #{}", index + 1, index + 1);
            println!("   ID: {}", applicant.id);
            println!("   External User ID: {}", applicant.external_user_id);
            println!("   Created At: {}", applicant.created_at);
            println!("   Type: {}", applicant.applicant_type);
            println!("   Review Status: {}", applicant.review.review_status);
            if let Some(email) = &applicant.email {
                println!("   Email: {}", email);
            }
            if let Some(phone) = &applicant.phone {
                println!("   Phone: {}", phone);
            }
        }
    }

    // Step 3: Demonstrate pagination
    if applicant_list.list.items.len() >= 20 {
        println!("\n=== Pagination Example ===");
        println!("Fetching next page (offset 20, limit 10)...");
        
        let next_page = client
            .applicants()
            .list(Some(10), Some(20))
            .await?;
        
        println!("✓ Next page retrieved!");
        println!("Applicants in this page: {}", next_page.list.items.len());
        
        if !next_page.list.items.is_empty() {
            println!("\nFirst applicant from next page:");
            let applicant = &next_page.list.items[0];
            println!("  ID: {}", applicant.id);
            println!("  External User ID: {}", applicant.external_user_id);
            println!("  Review Status: {}", applicant.review.review_status);
        }
    }

    println!("\n✓ List applicants example completed successfully!");

    Ok(())
}

