# Providers 模块
该模块包含不同 LLM API 的 Provider 集成。

职责：
- 定义统一的结构化 JSON 输出 Provider 接口。
- 实现各 Provider 的请求格式与鉴权处理。

当前支持：
- DashScope（`dashscope.rs`）

Provider 约定：
- `request_json(system_prompt, user_input, schema)` 返回原始 JSON 字符串。
