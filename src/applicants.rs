use crate::client::SumsubClient;
use crate::error::SumsubError;
use crate::models::{Applicant, ApplicantList, CreateApplicantRequest};
use reqwest::Method;
use reqwest::multipart;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use hex;

type HmacSha256 = Hmac<Sha256>;

pub struct Applicants<'a> {
    client: &'a SumsubClient,
}

impl<'a> Applicants<'a> {
    #[must_use]
    pub const fn new(client: &'a SumsubClient) -> Self {
        Self { client }
    }

    /// Creates a new applicant.
    ///
    /// [Sumsub API reference](https://docs.sumsub.com/reference/create-applicant)
    ///
    /// # Arguments
    ///
    /// * `request` - The request to create an applicant.
    /// * `level_name` - The name of the verification level to assign to the applicant.
    ///
    /// # Errors
    ///
    /// Returns an error if the API request fails or the response cannot be parsed.
    pub async fn create(
        &self,
        request: CreateApplicantRequest,
        level_name: &str,
    ) -> Result<Applicant, SumsubError> {
        let path = format!("/resources/applicants?levelName={level_name}");
        let response = self
            .client
            .send_request(Method::POST, &path, Some(request))
            .await?;
        response.json().await.map_err(SumsubError::from)
    }

    /// Gets applicant data.
    ///
    /// [Sumsub API reference](https://docs.sumsub.com/reference/get-applicant-data)
    ///
    /// # Arguments
    ///
    /// * `applicant_id` - The ID of the applicant to get.
    ///
    /// # Errors
    ///
    /// Returns an error if the API request fails or the response cannot be parsed.
    pub async fn get_data(&self, applicant_id: &str) -> Result<Applicant, SumsubError> {
        let path = format!("/resources/applicants/{applicant_id}/one");
        let response = self
            .client
            .send_request(Method::GET, &path, None::<()>)
            .await?;
        response.json().await.map_err(SumsubError::from)
    }

    /// Gets a list of applicants.
    ///
    /// [Sumsub API reference](https://docs.sumsub.com/reference/get-applicants-list)
    ///
    /// # Arguments
    ///
    /// * `limit` - Maximum number of applicants to return (optional, default is API default).
    /// * `offset` - Number of applicants to skip for pagination (optional, default is 0).
    ///
    /// # Errors
    ///
    /// Returns an error if the API request fails or the response cannot be parsed.
    pub async fn list(
        &self,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<ApplicantList, SumsubError> {
        // Sumsub API uses /resources/applicants/- for listing
        let mut path = "/resources/applicants/-".to_string();
        let mut query_params = Vec::new();
        
        if let Some(limit) = limit {
            query_params.push(format!("limit={}", limit));
        }
        if let Some(offset) = offset {
            query_params.push(format!("offset={}", offset));
        }
        
        if !query_params.is_empty() {
            path.push('?');
            path.push_str(&query_params.join("&"));
        }
        
        let response = self
            .client
            .send_request(Method::GET, &path, None::<()>)
            .await?;
        response.json().await.map_err(SumsubError::from)
    }

    /// Adds an ID document to an applicant.
    ///
    /// [Sumsub API reference](https://docs.sumsub.com/reference/add-id-document)
    ///
    /// # Arguments
    ///
    /// * `applicant_id` - The ID of the applicant.
    /// * `document_type` - The type of document (e.g., "PASSPORT", "ID_CARD", "DRIVERS").
    /// * `country` - The 3-letter ISO country code (e.g., "DEU", "USA").
    /// * `file_content` - The document file content as bytes.
    /// * `file_name` - The name of the file (e.g., "passport.jpg").
    /// * `metadata` - Optional additional metadata fields (passport number, issue date, expiry date, etc.).
    ///
    /// # Errors
    ///
    /// Returns an error if the API request fails or the response cannot be parsed.
    pub async fn add_id_document(
        &self,
        applicant_id: &str,
        document_type: &str,
        country: &str,
        file_content: &[u8],
        file_name: &str,
        metadata: Option<serde_json::Value>,
    ) -> Result<serde_json::Value, SumsubError> {
        use std::time::{SystemTime, UNIX_EPOCH};
        
        let path = format!("/resources/applicants/{applicant_id}/info/idDoc");
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        // Create multipart form parts
        let part = multipart::Part::bytes(file_content.to_vec())
            .file_name(file_name.to_string())
            .mime_str("image/jpeg")
            .map_err(SumsubError::from)?;
        
        // Build metadata JSON - required by Sumsub API
        // Must include country (3-letter ISO code) and document type
        let mut metadata_obj = serde_json::json!({
            "idDocType": document_type,
            "country": country
        });
        
        // Merge additional metadata if provided
        if let Some(additional_metadata) = metadata {
            if let (Some(base_obj), Some(additional_obj)) = (metadata_obj.as_object_mut(), additional_metadata.as_object()) {
                for (key, value) in additional_obj {
                    base_obj.insert(key.clone(), value.clone());
                }
            }
        }
        
        let metadata_str = serde_json::to_string(&metadata_obj).map_err(SumsubError::from)?;
        
        // Build form for the request
        let form = multipart::Form::new()
            .text("metadata", metadata_str.clone())
            .part("content", part);
        
        // Get boundary for constructing body for signing
        let boundary = form.boundary();
        
        // Manually construct multipart body for signing
        // This must match exactly what reqwest sends
        // Order matters: metadata first, then content
        let mut body_for_signing = Vec::new();
        
        // First part: metadata JSON
        body_for_signing.extend_from_slice(format!("--{}\r\n", boundary).as_bytes());
        body_for_signing.extend_from_slice(b"Content-Disposition: form-data; name=\"metadata\"\r\n\r\n");
        body_for_signing.extend_from_slice(metadata_str.as_bytes());
        body_for_signing.extend_from_slice(b"\r\n");
        
        // Second part: content file
        body_for_signing.extend_from_slice(format!("--{}\r\n", boundary).as_bytes());
        body_for_signing.extend_from_slice(format!("Content-Disposition: form-data; name=\"content\"; filename=\"{}\"\r\n", file_name).as_bytes());
        body_for_signing.extend_from_slice(b"Content-Type: image/jpeg\r\n\r\n");
        body_for_signing.extend_from_slice(file_content);
        body_for_signing.extend_from_slice(b"\r\n");
        
        // Closing boundary
        body_for_signing.extend_from_slice(format!("--{}--\r\n", boundary).as_bytes());
        
        // Sign the request with the body bytes
        // Note: Sumsub expects the raw bytes, not UTF-8 string
        let mut mac = HmacSha256::new_from_slice(
            self.client.secret_key().as_bytes()
        ).expect("HMAC can take key of any size");
        mac.update(ts.to_string().as_bytes());
        mac.update(b"POST");
        mac.update(path.as_bytes());
        mac.update(&body_for_signing);
        let signature = hex::encode(mac.finalize().into_bytes());
        
        // Build and send the request
        let url = format!("{}{}", self.client.base_url(), path);
        let response = self.client.http_client()
            .request(Method::POST, &url)
            .multipart(form)
            .header("X-App-Token", self.client.app_token())
            .header("X-App-Access-Sig", signature)
            .header("X-App-Access-Ts", ts.to_string())
            .send()
            .await
            .map_err(SumsubError::from)?;
        
        if !response.status().is_success() {
            let status_code = response.status().as_u16();
            let text = response.text().await.map_err(SumsubError::from)?;
            
            // Try to parse as Sumsub error response
            #[derive(serde::Deserialize)]
            struct ErrorResponse {
                code: u16,
                description: String,
                #[serde(rename = "correlationId")]
                correlation_id: Option<String>,
            }
            
            if let Ok(api_error) = serde_json::from_str::<ErrorResponse>(&text) {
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
        
        response.json().await.map_err(SumsubError::from)
    }
}
