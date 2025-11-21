use crate::client::SumsubClient;
use crate::error::SumsubError;
use crate::models::{Applicant, CreateApplicantRequest};
use reqwest::Method;

pub struct Applicants<'a> {
    client: &'a SumsubClient,
}

impl<'a> Applicants<'a> {
    pub fn new(client: &'a SumsubClient) -> Self {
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
    pub async fn create(
        &self,
        request: CreateApplicantRequest,
        level_name: &str,
    ) -> Result<Applicant, SumsubError> {
        let path = format!("/resources/applicants?levelName={}", level_name);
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
    pub async fn get_data(&self, applicant_id: &str) -> Result<Applicant, SumsubError> {
        let path = format!("/resources/applicants/{}/one", applicant_id);
        let response = self
            .client
            .send_request(Method::GET, &path, None::<()>)
            .await?;
        response.json().await.map_err(SumsubError::from)
    }
}
