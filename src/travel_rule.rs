// src/travel_rule.rs

use crate::client::SumsubClient;
use crate::error::SumsubError;
use crate::transactions::SubmitTransactionResponse;
use reqwest::Method;
use serde::{Deserialize, Serialize};

pub struct TravelRule<'a> {
    client: &'a SumsubClient,
}

impl<'a> TravelRule<'a> {
    #[must_use]
    pub const fn new(client: &'a SumsubClient) -> Self {
        Self { client }
    }

    /// Initiates the SDK for a Travel Rule transaction.
    ///
    /// [Sumsub API reference](https://docs.sumsub.com/reference/initiate-sdk-for-travel-rule-transaction)
    ///
    /// # Arguments
    ///
    /// * `request` - The request to initiate the SDK.
    ///
    /// # Errors
    ///
    /// Returns an error if the API request fails or the response cannot be parsed.
    pub async fn initiate_sdk(
        &self,
        request: InitiateSdkRequest,
    ) -> Result<InitiateSdkResponse, SumsubError> {
        let path = "/resources/tr/sdk/init";
        let response = self
            .client
            .send_request(Method::POST, path, Some(request))
            .await?;
        response.json().await.map_err(SumsubError::from)
    }

    /// Patches a transaction with a chain transaction ID.
    ///
    /// [Sumsub API reference](https://docs.sumsub.com/reference/patch-transaction-with-chain-txid)
    ///
    /// # Arguments
    ///
    /// * `txn_id` - The ID of the transaction to patch.
    /// * `request` - The request to patch the transaction.
    ///
    /// # Errors
    ///
    /// Returns an error if the API request fails or the response cannot be parsed.
    pub async fn patch_transaction_with_chain_id(
        &self,
        txn_id: &str,
        request: PatchTransactionRequest,
    ) -> Result<SubmitTransactionResponse, SumsubError> {
        let path = format!("/resources/kyt/txns/{txn_id}/data/info");
        let response = self
            .client
            .send_request(Method::PATCH, &path, Some(request))
            .await?;
        response.json().await.map_err(SumsubError::from)
    }

    /// Confirms or rejects ownership of a transaction.
    ///
    /// [Sumsub API reference](https://docs.sumsub.com/reference/confirm-or-reject-transaction-ownership)
    ///
    /// # Arguments
    ///
    /// * `txn_id` - The ID of the transaction.
    /// * `status` - The ownership status to set.
    ///
    /// # Errors
    ///
    /// Returns an error if the API request fails or the response cannot be parsed.
    pub async fn confirm_or_reject_ownership(
        &self,
        txn_id: &str,
        status: OwnershipStatus,
    ) -> Result<SubmitTransactionResponse, SumsubError> {
        let path = format!("/resources/kyt/txns/{txn_id}/ownership/{status}");
        let response = self
            .client
            .send_request(Method::POST, &path, None::<()>)
            .await?;
        response.json().await.map_err(SumsubError::from)
    }

    /// Confirms wallet ownership.
    ///
    /// [Sumsub API reference](https://docs.sumsub.com/reference/confirm-wallet-ownership)
    ///
    /// # Arguments
    ///
    /// * `txn_id` - The ID of the transaction.
    /// * `request` - The request to confirm wallet ownership.
    ///
    /// # Errors
    ///
    /// Returns an error if the API request fails or the response cannot be parsed.
    pub async fn confirm_wallet_ownership(
        &self,
        txn_id: &str,
        request: ConfirmWalletOwnershipRequest,
    ) -> Result<SubmitTransactionResponse, SumsubError> {
        let path = format!("/resources/kyt/txns/{txn_id}/travelRuleOwnership");
        let response = self
            .client
            .send_request(Method::POST, &path, Some(request))
            .await?;
        response.json().await.map_err(SumsubError::from)
    }

    /// Imports wallet addresses in bulk.
    ///
    /// [Sumsub API reference](https://docs.sumsub.com/reference/import-wallet-addresses)
    ///
    /// # Arguments
    ///
    /// * `requests` - A vector of wallet addresses to import.
    ///
    /// # Errors
    ///
    /// Returns an error if the API request fails or the response cannot be parsed.
    pub async fn import_wallet_addresses(
        &self,
        requests: Vec<ImportWalletAddressesRequest>,
    ) -> Result<ImportWalletAddressesResponse, SumsubError> {
        let path = "/resources/kyt/txns/-/importAddress";
        let response = self.client.send_request_ndjson(path, requests).await?;
        response.json().await.map_err(SumsubError::from)
    }
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct InitiateSdkRequest {
    pub txn_id: String,
    pub user_id: String,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct InitiateSdkResponse {
    pub success: bool,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PatchTransactionRequest {
    pub txn_chain_id: String,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OwnershipStatus {
    Confirmed,
    Rejected,
}

impl std::fmt::Display for OwnershipStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Confirmed => write!(f, "confirmed"),
            Self::Rejected => write!(f, "rejected"),
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmWalletOwnershipRequest {
    pub public_key: String,
    pub signature: String,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ImportWalletAddressesRequest {
    pub address: String,
    pub currency: String,
    pub network: String,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ImportWalletAddressesResponse {
    pub imported: u32,
    #[serde(rename = "notImported")]
    pub not_imported: u32,
    pub failed: u32,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SetTransactionBlockRequest {
    pub reason: String,
    pub control: String,
}
