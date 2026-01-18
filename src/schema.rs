use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct DataPipelineConfig {
  #[schemars(description = "The name of the data processing job")]
  pub job_name: String,

  #[schemars(description = "Priority level, 1 is highest, 10 is lowest")]
  pub priority: u8,

  #[schemars(description = "List of data sources (e.g., s3://bucket/data)")]
  pub sources: Vec<String>,

  #[schemars(description = "Cluster configuration details")]
  pub cluster_config: ClusterConfig,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct ClusterConfig {
  #[schemars(description = "Number of worker nodes required")]
  pub worker_count: u32,

  #[schemars(description = "Memory per node in GB")]
  pub memory_gb: u32,
}

pub fn build_schema() -> schemars::schema::RootSchema {
  let mut schema = schema_for!(DataPipelineConfig);
  if let Some(meta) = schema.schema.metadata.as_mut() {
    meta.id = None;
  }
  schema
}
