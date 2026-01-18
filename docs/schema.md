# Schema 模块
该模块定义用于 JSON 校验与解析的结构化输出 Schema。

职责：
- 提供表示目标 JSON 输出的 Rust 结构体。
- 生成用于模型结构化输出的 JSON Schema。

关键函数：
- `build_schema()`：返回 `DataPipelineConfig` 的 JSON Schema。
