// src/transactions.rs

//! This module will contain the data structures for transaction monitoring.

use crate::client::SumsubClient;
use crate::error::SumsubError;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(serde::Deserialize)]
struct TransactionList {
    list: Vec<SubmitTransactionResponse>,
}

pub struct Transactions<'a> {
    client: &'a SumsubClient,
}

impl<'a> Transactions<'a> {
    #[must_use]
    pub const fn new(client: &'a SumsubClient) -> Self {
        Self { client }
    }

    /// Submits a transaction for an existing applicant.
    ///
    /// [Sumsub API reference](https://docs.sumsub.com/reference/submit-transaction-for-existing-applicant)
    ///
    /// # Arguments
    ///
    /// * `applicant_id` - The ID of the applicant to submit the transaction for.
    /// * `request` - The transaction to submit.
    ///
    /// # Errors
    ///
    /// Returns an error if the API request fails or the response cannot be parsed.
    pub async fn submit(
        &self,
        applicant_id: &str,
        request: SubmitTransactionRequest,
    ) -> Result<SubmitTransactionResponse, SumsubError> {
        let path = format!("/resources/applicants/{applicant_id}/kyt/txns/-/data");
        let response = self
            .client
            .send_request(Method::POST, &path, Some(request))
            .await?;
        response.json().await.map_err(SumsubError::from)
    }

    /// Submits a transaction for a non-existing applicant.
    ///
    /// [Sumsub API reference](https://docs.sumsub.com/reference/submit-transaction-for-non-existing-applicant)
    ///
    /// # Arguments
    ///
    /// * `request` - The transaction to submit.
    ///
    /// # Errors
    ///
    /// Returns an error if the API request fails or the response cannot be parsed.
    pub async fn submit_for_non_existing_applicant(
        &self,
        request: SubmitTransactionRequest,
    ) -> Result<SubmitTransactionResponse, SumsubError> {
        let path = "/resources/applicants/-/kyt/txns/-/data";
        let response = self
            .client
            .send_request(Method::POST, path, Some(request))
            .await?;
        response.json().await.map_err(SumsubError::from)
    }

    /// Deletes a transaction.
    ///
    /// [Sumsub API reference](https://docs.sumsub.com/reference/delete-transaction)
    ///
    /// # Arguments
    ///
    /// * `txn_id` - The ID of the transaction to delete.
    ///
    /// # Errors
    ///
    /// Returns an error if the API request fails or the response cannot be parsed.
    pub async fn delete(&self, txn_id: &str) -> Result<DeleteTransactionResponse, SumsubError> {
        let path = format!("/resources/kyt/txns/{txn_id}");
        let response = self
            .client
            .send_request(Method::DELETE, &path, None::<()>)
            .await?;
        response.json().await.map_err(SumsubError::from)
    }

    /// Imports transactions in bulk.
    ///
    /// [Sumsub API reference](https://docs.sumsub.com/reference/bulk-transaction-import)
    ///
    /// # Arguments
    ///
    /// * `requests` - A vector of transactions to import.
    ///
    /// # Errors
    ///
    /// Returns an error if the API request fails or the response cannot be parsed.
    pub async fn bulk_import(
        &self,
        requests: Vec<BulkTransactionImportRequest>,
    ) -> Result<BulkTransactionImportResponse, SumsubError> {
        // Note: This method requires special handling for ndjson body and signing
        // We might need to expose a lower-level method in SumsubClient or duplicate logic here.
        // For now, let's assume SumsubClient can handle it or we refactor SumsubClient to be more flexible.
        // Actually, the original implementation had custom logic for this.
        // I should probably move that custom logic here, but I need access to `sign_request` and `http_client`.
        // Since `sign_request` is private in `client.rs` (I didn't make it pub), I can't use it.
        // I should update `client.rs` to make `sign_request` pub(crate) or expose a `send_request_raw` method.
        // Or I can just use `send_request` if I can format the body correctly.
        // But `send_request` assumes JSON body and sets Content-Type to application/json.
        // Bulk import uses application/x-ndjson.

        // I will implement a `send_request_ndjson` in `SumsubClient` later.
        // For now, I'll leave a TODO or try to implement it if I can access fields.
        // I can't access fields of SumsubClient.

        // I will add `send_request_ndjson` to `SumsubClient` in `client.rs` later.
        // For now, I will comment this out or return an error.
        // Actually, I'll just implement it assuming `send_request_ndjson` exists, and then add it to `client.rs`.

        let path = "/resources/kyt/misc/txns/import";
        let response = self.client.send_request_ndjson(path, requests).await?;
        response.json().await.map_err(SumsubError::from)
    }

    /// Gets transaction data.
    ///
    /// [Sumsub API reference](https://docs.sumsub.com/reference/get-transaction-data)
    ///
    /// # Arguments
    ///
    /// * `txn_id` - The ID of the transaction to get.
    ///
    /// # Errors
    ///
    /// Returns an error if the API request fails or the response cannot be parsed.
    pub async fn get_data(&self, txn_id: &str) -> Result<SubmitTransactionResponse, SumsubError> {
        let path = format!("/resources/kyt/txns/{txn_id}");
        let response = self
            .client
            .send_request(Method::GET, &path, None::<()>)
            .await?;
        response.json().await.map_err(SumsubError::from)
    }

    /// Gets all transactions for an applicant.
    ///
    /// [Sumsub API reference](https://docs.sumsub.com/reference/get-all-transactions-for-applicant)
    ///
    /// # Arguments
    ///
    /// * `applicant_id` - The ID of the applicant.
    ///
    /// # Errors
    ///
    /// Returns an error if the API request fails or the response cannot be parsed.
    pub async fn get_all_for_applicant(
        &self,
        applicant_id: &str,
    ) -> Result<Vec<SubmitTransactionResponse>, SumsubError> {
        let path = format!("/resources/kyt/txns?applicantId={applicant_id}");
        let response = self
            .client
            .send_request(Method::GET, &path, None::<()>)
            .await?;

        let list: TransactionList = response.json().await.map_err(SumsubError::from)?;
        Ok(list.list)
    }

    /// Sets the block status for a transaction.
    ///
    /// [Sumsub API reference](https://docs.sumsub.com/reference/set-transaction-block)
    ///
    /// # Arguments
    ///
    /// * `txn_id` - The ID of the transaction.
    /// * `request` - The request to set the block status.
    ///
    /// # Errors
    ///
    /// Returns an error if the API request fails or the response cannot be parsed.
    pub async fn set_block(
        &self,
        txn_id: &str,
        request: SetTransactionBlockRequest,
    ) -> Result<SubmitTransactionResponse, SumsubError> {
        let path = format!("/resources/kyt/txns/{txn_id}/block");
        let response = self
            .client
            .send_request(Method::POST, &path, Some(request))
            .await?;
        response.json().await.map_err(SumsubError::from)
    }
}

/// Represents the request to submit a new transaction.
#[derive(Serialize, Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct SubmitTransactionRequest {
    pub txn_id: String,
    pub txn_date: String,
    #[serde(rename = "type")]
    pub txn_type: String,
    pub applicant: TransactionApplicant,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_platform_event_info: Option<UserPlatformEventInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub info: Option<TransactionInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counterparty: Option<TransactionApplicant>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub props: Option<HashMap<String, String>>,
}

/// Represents the applicant or counterparty in a transaction.
#[derive(Serialize, Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct TransactionApplicant {
    #[serde(rename = "type")]
    pub applicant_type: String,
    pub external_user_id: String,
    pub full_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place_of_birth: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dob: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<TransactionAddress>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<Device>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub institution_info: Option<InstitutionInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_method: Option<PaymentMethod>,
}

/// Represents the address of a transaction participant.
#[derive(Serialize, Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct TransactionAddress {
    pub country: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub town: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_street: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flat_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub building_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub building_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub formatted_address: Option<String>,
}

/// Represents the device of a transaction participant.
#[derive(Serialize, Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coords: Option<Coords>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_info: Option<IpInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_age_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accept_lang: Option<String>,
}

/// Represents the coordinates of a device.
#[derive(Serialize, Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Coords {
    pub lat: f64,
    pub lon: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accuracy: Option<String>,
}

/// Represents the IP information of a device.
#[derive(Serialize, Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct IpInfo {
    pub ip: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lat: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lon: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code3: Option<String>,
}

/// Represents the information about a user platform event.
#[derive(Serialize, Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct UserPlatformEventInfo {
    #[serde(rename = "type")]
    pub event_type: String,
}

/// Represents the general information about a transaction.
#[derive(Serialize, Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct TransactionInfo {
    pub direction: String,
    pub amount: f64,
    pub currency_code: String,
    pub currency_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_details: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_txn_id: Option<String>,
    #[serde(rename = "type")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub info_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crypto_params: Option<CryptoParams>,
}

/// Represents the crypto parameters of a transaction.
#[derive(Serialize, Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct CryptoParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crypto_chain: Option<String>,
}

/// Represents the information about a financial institution.
#[derive(Serialize, Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct InstitutionInfo {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<TransactionAddress>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub internal_id: Option<String>,
}

/// Represents a payment method.
#[derive(Serialize, Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct PaymentMethod {
    #[serde(rename = "type")]
    pub payment_type: String,
    pub account_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issuing_country: Option<String>,
}

/// Represents the response from submitting a transaction.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SubmitTransactionResponse {
    pub id: String,
    pub created_at: String,
    pub client_id: String,
    pub applicant_id: String,
    pub txn_id: String,
    #[serde(rename = "type")]
    pub txn_type: String,
    pub review: TransactionReview,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<SubmitTransactionRequest>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scoring_result: Option<ScoringResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub travel_rule_info: Option<TravelRuleInfo>,
}

/// Represents the scoring result of a transaction.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ScoringResult {
    pub score: f64,
    pub dry_score: f64,
    pub matched_rules: Vec<MatchedRule>,
    pub action: String,
    pub rule_cnt: u32,
    pub dry_run_rule_cnt: u32,
}

/// Represents a matched rule.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct MatchedRule {
    pub id: String,
    pub name: String,
    pub revision: u32,
    pub title: String,
    pub score: f64,
    pub dry_run: bool,
    pub action: String,
}

/// Represents the Travel Rule information of a transaction.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TravelRuleInfo {
    pub protocol_name: String,
    pub applicant: TravelRuleParticipant,
    pub counterparty: TravelRuleParticipant,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applicant_vasp_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counterparty_vasp_id: Option<String>,
}

/// Represents a participant in a Travel Rule transaction.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TravelRuleParticipant {
    pub external_user_id: String,
    pub full_name: String,
}

/// Represents the review status of a transaction.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TransactionReview {
    pub review_id: String,
    pub attempt_id: String,
    pub attempt_cnt: u32,
    pub level_name: String,
    pub create_date: String,
    pub review_status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_result: Option<TransactionReviewResult>,
}

/// Represents the result of a transaction review.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TransactionReviewResult {
    pub review_answer: String,
}

/// Represents the response from deleting a transaction.
#[derive(Deserialize, Debug)]
pub struct DeleteTransactionResponse {
    pub deleted: u32,
}

/// Represents a single transaction in a bulk import request.
#[derive(Serialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct BulkTransactionImportRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applicant_id: Option<String>,
    pub data: SubmitTransactionRequest,
}

/// Represents the response from a bulk transaction import.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct BulkTransactionImportResponse {
    pub created_cnt: u32,
}

/// Represents a request to set the block status of a transaction.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SetTransactionBlockRequest {
    pub reason: String,
    pub control: String,
}
