mod providers;
mod runner;
mod schema;

use crate::providers::LlmProvider;
use crate::providers::dashscope::DashScopeClient;
use crate::runner::parse_config;
use crate::schema::build_schema;
use std::error::Error;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
  // ==========================================
  // 1. Prepare Schema
  // ==========================================
  let schema = build_schema();

  // ==========================================
  // 2. Build Request and Prompt
  // ==========================================
  let system_prompt = "You are a system architect. \
        Analyze the user requirement and output the configuration. \
        Ensure the priority logic is sound based on the urgency implied.";

  let user_input = "I need a high priority job named 'LogAnalyzer' to process logs from s3://logs/app-a. \
                      We need a beefy cluster with 10 nodes and 64GB memory each.";

  let api_key =
    std::env::var("DASHSCOPE_API_KEY").map_err(|_| "API Key not set (DASHSCOPE_API_KEY)")?;

  println!("Sending request to API...");

  let provider = DashScopeClient::new(api_key, "qwen-plus".to_string())?;
  let content = provider
    .request_json(&system_prompt, &user_input, &schema)
    .await?;

  // ==========================================
  // 3. Parse Response
  // ==========================================
  let config = parse_config(&content)?;
  println!("\n=== Successfully parsed configuration ===");
  println!("Job Name:     {}", config.job_name);
  println!("Priority:     {}", config.priority);
  println!("Sources:      {:?}", config.sources);
  println!(
    "Cluster:      {} nodes @ {} GB RAM",
    config.cluster_config.worker_count, config.cluster_config.memory_gb
  );

  Ok(())
}
