use crate::client::SumsubClient;
use crate::error::SumsubError;
use crate::models::{Applicant, CreateApplicantRequest};
use reqwest::Method;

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
}
