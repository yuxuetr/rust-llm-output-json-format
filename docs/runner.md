# Runner 模块
该模块负责解析模型输出并按 Rust Schema 校验。

职责：
- 若输出被 markdown code fence 包裹，则提取 JSON 内容。
- 反序列化为 `DataPipelineConfig`。

关键函数：
- `parse_config(content: &str)` 将响应解析为强类型配置。
