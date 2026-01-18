use async_trait::async_trait;
use schemars::schema::RootSchema;
use std::error::Error;

pub mod dashscope;

#[async_trait]
pub trait LlmProvider {
  async fn request_json(
    &self,
    system_prompt: &str,
    user_input: &str,
    schema: &RootSchema,
  ) -> Result<String, Box<dyn Error + Send + Sync>>;
}
