use crate::providers::LlmProvider;
use async_trait::async_trait;
use reqwest::Client;
use schemars::schema::RootSchema;
use serde_json::json;
use std::error::Error;
use std::time::Duration;

pub struct DashScopeClient {
  client: Client,
  api_key: String,
  model: String,
  endpoint: String,
}

impl DashScopeClient {
  pub fn new(api_key: String, model: String) -> Result<Self, Box<dyn Error + Send + Sync>> {
    let client = Client::builder()
      .timeout(Duration::from_secs(120))
      .connect_timeout(Duration::from_secs(30))
      .build()?;
    Ok(Self {
      client,
      api_key,
      model,
      endpoint: "https://dashscope.aliyuncs.com/compatible-mode/v1/chat/completions".to_string(),
    })
  }
}

#[async_trait]
impl LlmProvider for DashScopeClient {
  async fn request_json(
    &self,
    system_prompt: &str,
    user_input: &str,
    schema: &RootSchema,
  ) -> Result<String, Box<dyn Error + Send + Sync>> {
    let response = self
      .client
      .post(&self.endpoint)
      .header("Authorization", format!("Bearer {}", self.api_key))
      .json(&json!({
          "model": self.model,
          "messages": [
              { "role": "system", "content": system_prompt },
              { "role": "user", "content": user_input }
          ],
          "response_format": {
              "type": "json_schema",
              "json_schema": {
                  "name": "data_pipeline_config",
                  "strict": true,
                  "schema": schema
              }
          },
          "temperature": 0.1
      }))
      .send()
      .await?;

    let status = response.status();
    if !status.is_success() {
      let err = response.text().await?;
      return Err(format!("API Error: {}", err).into());
    }

    let response_body: serde_json::Value = response.json().await?;
    let content = response_body["choices"][0]["message"]["content"]
      .as_str()
      .ok_or("No content in response")?;

    Ok(content.to_string())
  }
}
