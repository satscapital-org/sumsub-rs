// src/client.rs

//! This module contains the main `Client` struct, which is used to interact
//! with the Sumsub API. It handles request signing and sending requests to the
//! API endpoints.

use crate::error::SumsubError;
use hmac::{Hmac, Mac};
use reqwest::Method;
use serde::Serialize;
use sha2::Sha256;
use std::time::{SystemTime, UNIX_EPOCH};

type HmacSha256 = Hmac<Sha256>;

const BASE_URL: &str = "https://api.sumsub.com";

/// Signs a request to the Sumsub API.
///
/// This is a private function that generates the `X-App-Access-Sig` header
/// value.
///
/// # Arguments
///
/// * `secret_key` - The secret key for the app token.
/// * `ts` - The timestamp of the request.
/// * `method` - The HTTP method of the request (e.g., "POST").
/// * `path` - The path of the request, including the query string.
/// * `body` - The body of the request.
///
/// # Returns
///
/// A hex-encoded signature.
fn sign_request(
    secret_key: &str,
    ts: u64,
    method: &str,
    path: &str,
    body: Option<&String>,
) -> String {
    let mut mac =
        HmacSha256::new_from_slice(secret_key.as_bytes()).expect("HMAC can take key of any size");
    mac.update(ts.to_string().as_bytes());
    mac.update(method.as_bytes());
    mac.update(path.as_bytes());
    if let Some(body) = body {
        mac.update(body.as_bytes());
    }

    let result = mac.finalize();
    let code_bytes = result.into_bytes();
    hex::encode(code_bytes)
}

/// A client for the Sumsub API.
#[derive(Debug, Clone)]
pub struct SumsubClient {
    app_token: String,
    secret_key: String,
    base_url: String,
    http_client: reqwest::Client,
}

impl SumsubClient {
    /// Creates a new `SumsubClient`.
    ///
    /// # Arguments
    ///
    /// * `app_token` - The app token for your Sumsub application.
    /// * `secret_key` - The secret key for your Sumsub application.
    ///
    /// # Example
    ///
    /// ```
    /// use sumsub_api::client::SumsubClient;
    ///
    /// let client = SumsubClient::new("YOUR_APP_TOKEN".to_string(), "YOUR_SECRET_KEY".to_string());
    /// ```
    #[must_use]
    pub fn new(app_token: String, secret_key: String) -> Self {
        Self {
            app_token,
            secret_key,
            base_url: BASE_URL.to_string(),
            http_client: reqwest::Client::new(),
        }
    }

    /// Creates a new `SumsubClient` with a custom base URL (for testing).
    ///
    /// # Arguments
    ///
    /// * `app_token` - The app token for your Sumsub application.
    /// * `secret_key` - The secret key for your Sumsub application.
    /// * `base_url` - The base URL for the API (e.g., mock server URL for testing).
    #[doc(hidden)]
    #[must_use]
    pub fn new_with_base_url(app_token: String, secret_key: String, base_url: String) -> Self {
        Self {
            app_token,
            secret_key,
            base_url,
            http_client: reqwest::Client::new(),
        }
    }

    /// Access the applicant-related methods.
    #[must_use]
    pub const fn applicants(&self) -> crate::applicants::Applicants<'_> {
        crate::applicants::Applicants::new(self)
    }

    /// Access the action-related methods.
    #[must_use]
    pub const fn actions(&self) -> crate::actions::Actions<'_> {
        crate::actions::Actions::new(self)
    }

    /// Access the KYB-related methods.
    #[must_use]
    pub const fn kyb(&self) -> crate::kyb::Kyb<'_> {
        crate::kyb::Kyb::new(self)
    }

    /// Access the transaction-related methods.
    #[must_use]
    pub const fn transactions(&self) -> crate::transactions::Transactions<'_> {
        crate::transactions::Transactions::new(self)
    }

    /// Access the Travel Rule-related methods.
    #[must_use]
    pub const fn travel_rule(&self) -> crate::travel_rule::TravelRule<'_> {
        crate::travel_rule::TravelRule::new(self)
    }

    /// Access the miscellaneous methods.
    #[must_use]
    pub const fn misc(&self) -> crate::misc::Misc<'_> {
        crate::misc::Misc::new(self)
    }

    /// Sends a request to the Sumsub API.
    ///
    /// This is a private helper function that handles the common logic for
    /// sending requests to the API, including signing the request and
    /// adding the required headers.
    pub(crate) async fn send_request<T: Serialize>(
        &self,
        method: Method,
        path: &str,
        body: Option<T>,
    ) -> Result<reqwest::Response, SumsubError> {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let body_str = if let Some(body) = body {
            Some(serde_json::to_string(&body).map_err(SumsubError::from)?)
        } else {
            None
        };

        let signature = sign_request(
            &self.secret_key,
            ts,
            method.as_str(),
            path,
            body_str.as_ref(),
        );

        let url = format!("{}{}", self.base_url, path);
        let mut request_builder = self.http_client.request(method, &url);

        request_builder = request_builder
            .header("X-App-Token", &self.app_token)
            .header("X-App-Access-Sig", signature)
            .header("X-App-Access-Ts", ts.to_string());

        if let Some(body) = body_str {
            request_builder = request_builder
                .header("Content-Type", "application/json")
                .body(body);
        }

        let response = request_builder.send().await.map_err(SumsubError::from)?;

        if !response.status().is_success() {
            let status_code = response.status().as_u16();
            let text = response.text().await.map_err(SumsubError::from)?;

            #[derive(serde::Deserialize)]
            struct SumsubErrorResponse {
                code: u16,
                description: String,
                #[serde(rename = "correlationId")]
                correlation_id: Option<String>,
            }

            if let Ok(api_error) = serde_json::from_str::<SumsubErrorResponse>(&text) {
                return Err(SumsubError::ApiError {
                    code: api_error.code,
                    description: api_error.description,
                    correlation_id: api_error.correlation_id,
                });
            }

            return Err(SumsubError::ApiError {
                code: status_code,
                description: text,
                correlation_id: None,
            });
        }

        Ok(response)
    }

    /// Sends a request with NDJSON body.
    pub(crate) async fn send_request_ndjson<T: Serialize>(
        &self,
        path: &str,
        requests: Vec<T>,
    ) -> Result<reqwest::Response, SumsubError> {
        let body = requests
            .into_iter()
            .map(|r| serde_json::to_string(&r))
            .collect::<Result<Vec<String>, _>>()
            .map_err(SumsubError::from)?
            .join("\n");

        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let signature = sign_request(&self.secret_key, ts, "POST", path, Some(&body));

        let url = format!("{}{}", self.base_url, path);
        let mut request_builder = self.http_client.request(Method::POST, &url);

        request_builder = request_builder
            .header("X-App-Token", &self.app_token)
            .header("X-App-Access-Sig", signature)
            .header("X-App-Access-Ts", ts.to_string())
            .header("Content-Type", "application/x-ndjson")
            .body(body);

        let response = request_builder.send().await.map_err(SumsubError::from)?;

        if !response.status().is_success() {
            let status_code = response.status().as_u16();
            let text = response.text().await.map_err(SumsubError::from)?;

            #[derive(serde::Deserialize)]
            struct SumsubErrorResponse {
                code: u16,
                description: String,
                #[serde(rename = "correlationId")]
                correlation_id: Option<String>,
            }

            if let Ok(api_error) = serde_json::from_str::<SumsubErrorResponse>(&text) {
                return Err(SumsubError::ApiError {
                    code: api_error.code,
                    description: api_error.description,
                    correlation_id: api_error.correlation_id,
                });
            }

            return Err(SumsubError::ApiError {
                code: status_code,
                description: text,
                correlation_id: None,
            });
        }

        Ok(response)
    }
}
