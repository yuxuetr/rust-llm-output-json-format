use crate::schema::DataPipelineConfig;
use std::error::Error;

pub fn parse_config(content: &str) -> Result<DataPipelineConfig, Box<dyn Error + Send + Sync>> {
  let json_content = if content.contains("```json") {
    let start = content
      .find("```json")
      .ok_or("Could not find JSON code block start")?;
    let json_start = content[start..]
      .find('\n')
      .ok_or("Malformed JSON code block")?
      + start
      + 1;
    let json_end = content[json_start..]
      .find("```")
      .ok_or("Could not find JSON code block end")?
      + json_start;
    &content[json_start..json_end]
  } else {
    content
  };

  let config = serde_json::from_str::<DataPipelineConfig>(json_content)?;
  Ok(config)
}
