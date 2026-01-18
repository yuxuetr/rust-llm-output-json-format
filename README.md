# Rust LLM JSON格式化输出验证

用于评估大模型 JSON 结构化输出是否符合 Rust Schema 的测试工程。

该项目的职责是对接不同模型提供方，并验证其输出是否符合由 Rust 类型生成的 JSON Schema。

## 功能特性
- Rust 结构体作为唯一事实来源（Schema）
- 使用 `schemars` 生成 JSON Schema
- 统一 Provider 抽象层，便于扩展多厂商
- 严格解析与校验 Rust 类型
- 最小化 runner，直接输出解析结果

## 项目结构
```
src/
  main.rs              # 入口：组织 schema + provider + parser
  schema.rs            # Rust 结构体 + JSON Schema 生成
  runner.rs            # 解析工具（抽取 JSON、反序列化）
  providers/
    mod.rs             # provider trait
    dashscope.rs       # DashScope 实现
docs/
  schema.md            # schema 模块文档
  providers.md         # providers 模块文档
  runner.md            # runner 模块文档
Todos.md               # 后续改进计划
```

## 运行要求
- Rust（edition 2024）
- 可访问对应模型 API 的网络环境

## 环境变量
当前 provider 使用 DashScope：
- `DASHSCOPE_API_KEY`

后续可扩展更多 provider（如 OpenAI、Zhipu 等），并配置各自的 API Key。

## 运行方式
```bash
cargo run
```

示例输出：
```
Sending request to API...

=== Successfully parsed configuration ===
Job Name:     LogAnalyzer
Priority:     1
Sources:      ["s3://logs/app-a"]
Cluster:      10 nodes @ 64 GB RAM
```

## 工作流程
1. `schema.rs` 定义 `DataPipelineConfig` 并生成 JSON Schema。
2. `providers/dashscope.rs` 以 `response_format: json_schema` 发送请求。
3. `runner.rs` 解析输出（必要时处理 code-fence JSON）。
4. 输出反序列化为 `DataPipelineConfig` 并打印。

## 新增 Provider
1. 在 `src/providers/` 中新增文件，例如 `openai.rs`。
2. 实现 `LlmProvider` trait：
   - `request_json(system_prompt, user_input, schema) -> Result<String, ...>`
3. 在 `src/providers/mod.rs` 中注册。
4. 在 `main.rs` 中实例化并调用。

## 修改 Schema
直接修改 `src/schema.rs` 中的 `DataPipelineConfig`，运行时将自动根据 Rust 类型生成新的 JSON Schema。

## 后续规划
详见 `Todos.md`：
- CLI 参数选择 provider/model
- 增加更多 provider
- 输出校验报告
- 增加测试用例（golden tests）

## 备注
- 本项目关注 **JSON 格式正确性**，不评估模型质量。
- 不同 provider 对 JSON Schema 的支持程度不同，本项目会在本地做严格解析验证。
