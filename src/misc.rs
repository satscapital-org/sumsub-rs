// src/misc.rs

//! This module will contain data structures for miscellaneous endpoints.

use crate::client::SumsubClient;
use crate::error::SumsubError;
use reqwest::Method;
use serde::Deserialize;

pub struct Misc<'a> {
    client: &'a SumsubClient,
}

impl<'a> Misc<'a> {
    #[must_use]
    pub const fn new(client: &'a SumsubClient) -> Self {
        Self { client }
    }

    /// Gets audit trail events.
    ///
    /// [Sumsub API reference](https://docs.sumsub.com/reference/audit-trail-events)
    ///
    /// # Errors
    ///
    /// Returns an error if the API request fails or the response cannot be parsed.
    pub async fn get_audit_trail_events(&self) -> Result<Vec<AuditTrailEvent>, SumsubError> {
        let path = "/resources/auditTrailEvents/";
        let response = self
            .client
            .send_request(Method::GET, path, None::<()>)
            .await?;
        response.json().await.map_err(SumsubError::from)
    }

    /// Gets the API health status.
    ///
    /// [Sumsub API reference](https://docs.sumsub.com/reference/review-api-health)
    ///
    /// # Errors
    ///
    /// Returns an error if the API request fails or the response cannot be parsed.
    pub async fn get_api_health_status(&self) -> Result<ApiHealthStatus, SumsubError> {
        let path = "/resources/status/api";
        let response = self
            .client
            .send_request(Method::GET, path, None::<()>)
            .await?;
        response.json().await.map_err(SumsubError::from)
    }
}

/// Represents an audit trail event.
#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AuditTrailEvent {
    pub ts: String,
    pub client_id: String,
    pub activity: String,
    pub subject_name: String,
    pub ip: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
    #[serde(rename = "xClientId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x_client_id: Option<String>,
    pub correlation_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub applicant_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_user_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Represents the health status of the API.
#[derive(Deserialize, Debug)]
pub struct ApiHealthStatus {
    // This endpoint returns an empty body on success, so this struct is empty.
    // The success of the call is determined by the HTTP status code.
}
