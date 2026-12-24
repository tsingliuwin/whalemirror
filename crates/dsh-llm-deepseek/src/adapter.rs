//! The [`DeepSeekAdapter`] transport and its SSE → [`StreamChunk`] mapper.

use async_stream::stream;
use async_trait::async_trait;
use bytes::Bytes;
use dsh_llm::{
    AbortSignal, BoxStream, CallId, ContentBlock, ContentBlockType, FinishReason, GenerateOptions,
    LlmAdapter, LlmError, LlmFailure, LlmProviderInfo, Role, StreamChunk, TokenUsage,
};
use dsh_llm::{ImageAttachmentRef, Message};
use futures::{Stream, StreamExt};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::pin::Pin;
use std::time::Duration;

type ByteStream = Pin<Box<dyn Stream<Item = Result<Bytes, reqwest::Error>> + Send>>;

const DEFAULT_BASE_URL: &str = "https://api.deepseek.com";

/// DeepSeek provider adapter over the OpenAI-compatible chat-completions API.
#[derive(Clone)]
pub struct DeepSeekAdapter {
    client: reqwest::Client,
    base_url: String,
    api_key: String,
    /// 图片字节反查（上游 request-files 的 durable 解析等价）：按附件引用取
    /// 原始字节；None/返回 None 时该图降级为占位文本。宿主注入（attachments 存储）。
    image_fetcher: Option<std::sync::Arc<dyn Fn(&ImageAttachmentRef) -> Option<Vec<u8>> + Send + Sync>>,
}

impl DeepSeekAdapter {
    /// Build an adapter for a fixed API key and optional base URL override.
    pub fn new(api_key: impl Into<String>) -> Self {
        Self::with_base_url(api_key, DEFAULT_BASE_URL)
    }

    /// 注入图片字节反查（vision 请求切片；不注入则 Image 块降级占位文本）。
    pub fn with_image_fetcher(
        mut self,
        fetcher: std::sync::Arc<dyn Fn(&ImageAttachmentRef) -> Option<Vec<u8>> + Send + Sync>,
    ) -> Self {
        self.image_fetcher = Some(fetcher);
        self
    }

    pub fn with_base_url(api_key: impl Into<String>, base_url: impl Into<String>) -> Self {
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(30))
            // 只管"相邻两次读"的间隔，不封顶整条流：限流端点（如 sensenova）
            // 可能收下请求后长时间沉默，无此超时会永久挂起整个 turn。
            .read_timeout(Duration::from_secs(90))
            .user_agent(concat!("dsh-rust/", env!("CARGO_PKG_VERSION")))
            .build()
            .expect("reqwest client");
        Self {
            image_fetcher: None,
            client,
            base_url: base_url.into(),
            api_key: api_key.into(),
        }
    }

    /// Build an adapter from `DEEPSEEK_API_KEY` (optional `DEEPSEEK_BASE_URL`).
    pub fn from_env() -> Option<Self> {
        let key = std::env::var("DEEPSEEK_API_KEY").ok()?;
        let base = std::env::var("DEEPSEEK_BASE_URL").unwrap_or_else(|_| DEFAULT_BASE_URL.to_string());
        Some(Self::with_base_url(key, base))
    }

    fn endpoint(&self) -> String {
        format!("{}/chat/completions", self.base_url.trim_end_matches('/'))
    }

    fn finish_stream(failure: LlmFailure) -> BoxStream {
        Box::pin(stream! {
            yield StreamChunk::finish_error(failure);
        })
    }

    fn build_body(&self, options: &GenerateOptions) -> Value {
        let mut messages: Vec<Value> = Vec::new();
        if let Some(system) = &options.system {
            messages.push(json!({ "role": "system", "content": system }));
        }
        // offloaded 图片先投影为占位文本（4a project_offloaded_images：耐久
        // 卸载决定命中的块不再发 image_url，模型见附件名+恢复指引文本；
        // 无对象路径解析时的降级文案与上游同）——投影后的消息再进序列化
        let messages_in: Vec<dsh_llm::Message> = dsh_llm::image_offload::project_offloaded_images(
            &options.messages,
            |a| dsh_llm::image_offload::offloaded_image_text(a, None),
        );
        // tool-result 内嵌图片（read_image 等结果）：OpenAI wire 的 tool 角色
        // 不携带 image_url part——抽出来聚成紧随工具消息组的合成 user 消息
        //（上游 wire 为 anthropic-messages 形，tool 结果本身走 user 角色，
        // 图片天然可达；此为 OpenAI 形下的等价承载）
        let mut pending_image_parts: Vec<Value> = Vec::new();
        for m in &messages_in {
            let nested_image = matches!(m.role, Role::User)
                && matches!(
                    m.content.as_slice(),
                    [ContentBlock::ToolResult { content, .. }]
                        if content.iter().any(|b| matches!(b, ContentBlock::Image { .. }))
                );
            if !nested_image && !pending_image_parts.is_empty() {
                messages.push(json!({ "role": "user", "content": pending_image_parts }));
                pending_image_parts = Vec::new();
            }
            if nested_image
                && let [ContentBlock::ToolResult { content, .. }] = m.content.as_slice()
            {
                for block in content {
                    if let ContentBlock::Image { attachment, .. } = block {
                        self.push_image_part(&mut pending_image_parts, attachment);
                    }
                }
            }
            messages.push(self.map_message(m));
        }
        if !pending_image_parts.is_empty() {
            messages.push(json!({ "role": "user", "content": pending_image_parts }));
        }

        let mut body = json!({
            "model": options.model,
            "stream": true,
            "stream_options": { "include_usage": true },
            "messages": messages,
        });
        if let Some(tools) = &options.tools
            && !tools.is_empty() {
                let tools_json: Vec<Value> = tools
                    .iter()
                    .map(|t| {
                        json!({
                            "type": "function",
                            "function": {
                                "name": t.name,
                                "description": t.description,
                                "parameters": t.parameters,
                            }
                        })
                    })
                    .collect();
                body["tools"] = Value::Array(tools_json);
            }
        if let Some(temp) = options.temperature {
            body["temperature"] = Value::from(temp);
        }
        if let Some(max) = options.max_tokens {
            body["max_tokens"] = Value::from(max);
        }
        if let Some(stop) = &options.stop {
            body["stop"] = Value::Array(stop.iter().map(|s| Value::String(s.clone())).collect());
        }
        body
    }

    /// Map one provider-neutral [`Message`] onto DeepSeek's wire message.
    /// 一个图片块的 wire 投影：前置文本句柄 part + data URL（字节反查
    /// 失败降级占位文本）。user 消息顶层与 tool-result 嵌套图片共用。
    fn push_image_part(&self, parts: &mut Vec<Value>, attachment: &dsh_llm::ImageAttachmentRef) {
        parts.push(json!({
            "type": "text",
            "text": format!(
                "{}Image {}; request preview {}x{}px. It may be resized or re-encoded; source dimensions, format, and byte size may differ.",
                if parts.is_empty() { "" } else { "\n" },
                attachment.attachment_id,
                attachment.width,
                attachment.height,
            ),
        }));
        let bytes = self.image_fetcher.as_ref().and_then(|f| f(attachment));
        match bytes {
            Some(data) => {
                use base64::Engine as _;
                let b64 = base64::engine::general_purpose::STANDARD.encode(&data);
                parts.push(json!({
                    "type": "image_url",
                    "image_url": { "url": format!("data:{};base64,{}", attachment.media_type, b64) },
                }))
            }
            None => parts.push(json!({
                "type": "text",
                "text": format!("[image {} unavailable]", attachment.attachment_id),
            })),
        }
    }

    fn map_message(&self, m: &Message) -> Value {
        match m.role {
            Role::System => json!({ "role": "system", "content": Self::blocks_to_text(&m.content) }),
            Role::User => {
                if let [ContentBlock::ToolResult { tool_call_id, content, .. }] = m.content.as_slice() {
                    json!({
                        "role": "tool",
                        "tool_call_id": tool_call_id.as_str(),
                        "content": Self::blocks_to_text(content),
                    })
                } else if m.content.iter().any(|b| matches!(b, ContentBlock::Image { .. })) {
                    // vision 请求切片（上游 serialize.ts base64 路径）：content 变
                    // parts 数组，每个 Image 前有文本句柄 part，图转 data URL；
                    // 字节反查失败降级占位文本。Files API file 通道未实现（偏差）。
                    let mut parts: Vec<Value> = Vec::new();
                    for block in &m.content {
                        match block {
                            ContentBlock::Text { text: t } if !t.is_empty() => {
                                parts.push(json!({ "type": "text", "text": t }))
                            }
                            ContentBlock::Image { attachment, .. } => {
                                self.push_image_part(&mut parts, attachment);
                            }
                            _ => {}
                        }
                    }
                    json!({ "role": "user", "content": parts })
                } else {
                    json!({ "role": "user", "content": Self::blocks_to_text(&m.content) })
                }
            }
            Role::Assistant => {
                let mut text = String::new();
                let mut reasoning = String::new();
                let mut tool_calls: Vec<Value> = Vec::new();
                for block in &m.content {
                    match block {
                        ContentBlock::Text { text: t } => text.push_str(t),
                        ContentBlock::Reasoning { text: t } => reasoning.push_str(t),
                        ContentBlock::ToolCall { id, name, arguments } => tool_calls.push(json!({
                            "id": id.as_str(),
                            "type": "function",
                            "function": { "name": name, "arguments": arguments },
                        })),
                        ContentBlock::Image { .. } | ContentBlock::File { .. } | ContentBlock::ToolResult { .. } => {}
                    }
                }
                let mut obj = serde_json::Map::new();
                obj.insert("role".into(), Value::String("assistant".into()));
                obj.insert(
                    "content".into(),
                    if text.is_empty() { Value::Null } else { Value::String(text) },
                );
                if !reasoning.is_empty() {
                    obj.insert("reasoning_content".into(), Value::String(reasoning));
                }
                if !tool_calls.is_empty() {
                    obj.insert("tool_calls".into(), Value::Array(tool_calls));
                }
                Value::Object(obj)
            }
        }
    }

    /// Flatten text/reasoning blocks into one model-facing string.
    fn blocks_to_text(content: &[ContentBlock]) -> String {
        let mut out = String::new();
        for b in content {
            match b {
                ContentBlock::Text { text } | ContentBlock::Reasoning { text } => out.push_str(text),
                ContentBlock::ToolResult { content, .. } => out.push_str(&Self::blocks_to_text(content)),
                // File 块到不了适配器：请求组装已把一切 FileBlock 投影为 handle 文本
                // （project_files_to_text）；此分支只兜底。
                ContentBlock::ToolCall { .. } | ContentBlock::Image { .. } | ContentBlock::File { .. } => {}
            }
        }
        out
    }

    fn map_usage(u: &Value) -> TokenUsage {
        let n = |k: &str| u.get(k).and_then(|v| v.as_u64()).unwrap_or(0);
        let prompt = n("prompt_tokens");
        let cache_hit = n("prompt_cache_hit_tokens");
        let cache_miss = n("prompt_cache_miss_tokens");
        TokenUsage {
            input_tokens: prompt.saturating_sub(cache_hit + cache_miss),
            output_tokens: n("completion_tokens"),
            cache_read_tokens: Some(cache_hit),
            cache_write_tokens: Some(cache_miss),
            reasoning_tokens: None,
        }
    }

    /// HTTP 状态 → 失败码（上游 `transport.ts` 分类：402 或额度类详情 → QUOTA；
    /// 401/403 → 凭据；429 → RATE_LIMIT；408 → TIMEOUT；其余 4xx → INVALID_REQUEST；
    /// 5xx → SERVER）。
    fn classify_http_failure(status: u16, detail: &str) -> LlmFailure {
        let code = if dsh_llm::is_quota_exceeded(detail) || status == 402 {
            dsh_llm::QUOTA
        } else if dsh_llm::is_context_window_exceeded(detail) {
            dsh_llm::CONTEXT_WINDOW_EXCEEDED
        } else if status == 401 || status == 403 {
            dsh_llm::INVALID_CREDENTIAL
        } else if status == 429 {
            dsh_llm::RATE_LIMIT
        } else if status == 408 {
            dsh_llm::TIMEOUT
        } else if (400..500).contains(&status) {
            // 其余 4xx（400/404/413/422 等）是确定性拒绝，
            // 重试同请求必然复现，标为不可重试的 INVALID_REQUEST。
            dsh_llm::INVALID_REQUEST
        } else if status >= 500 {
            dsh_llm::SERVER
        } else {
            dsh_llm::UNKNOWN
        };
        LlmFailure {
            message: detail.to_string(),
            code: code.to_string(),
            status: Some(status),
            provider_retry_after_ms: None,
            request_id: None,
            offload_images: None,
        }
    }

    /// Fold the raw HTTP byte stream into the harness `StreamChunk` protocol.
    fn chunk_stream(bytes: ByteStream, signal: AbortSignal) -> BoxStream {
        Box::pin(stream! {
            let mut bytes = bytes;
            let mut buffer: Vec<u8> = Vec::new();
            let mut ctx = StreamCtx::default();
            loop {
                // Drain every complete SSE event buffered so far.
                while let Some(event) = take_event(&mut buffer) {
                    if signal.aborted() {
                        yield StreamChunk::stream_aborted();
                        return;
                    }
                    for chunk in ctx.handle_event(&event) {
                        let terminal = matches!(&chunk, StreamChunk::Finish { .. });
                        yield chunk;
                        if terminal {
                            return;
                        }
                    }
                }

                // Refill the buffer.
                match bytes.next().await {
                    Some(Ok(b)) => buffer.extend_from_slice(&b),
                    Some(Err(e)) => {
                        yield StreamChunk::finish_error(LlmFailure {
                            message: format!("transport failure: {e}"),
                            code: dsh_llm::TRANSPORT.to_string(),
                            status: None,
                            provider_retry_after_ms: None,
                            request_id: None,
            offload_images: None,
                        });
                        return;
                    },
                    None => {
                        // EOF: finalize a trailing event that lacked a blank line.
                        if !buffer.is_empty() {
                            let rest = std::mem::take(&mut buffer);
                            for chunk in ctx.handle_event(&String::from_utf8_lossy(&rest)) {
                                let terminal = matches!(&chunk, StreamChunk::Finish { .. });
                                yield chunk;
                                if terminal {
                                    return;
                                }
                            }
                        }
                        yield ctx.final_finish();
                        return;
                    }
                }
            }
        })
    }
}

#[async_trait]
impl LlmAdapter for DeepSeekAdapter {
    fn provider_info(&self, _provider: &str) -> LlmProviderInfo {
        LlmProviderInfo { id: "deepseek".to_string(), name: "DeepSeek".to_string() }
    }

    async fn stream(&self, options: GenerateOptions) -> Result<BoxStream, LlmError> {
        let signal = options.signal.clone();
        // 图片预算检查（4b，上游 images.ts assertImagesFit inline 形）：
        // base64 表示（ceil(bytes/3)*4）计长；超限不自行移除而以
        // IMAGE_OFFLOAD_REQUIRED 携带需卸载数失败——恢复执行器落决定后重试
        {
            let budget = dsh_llm::image_offload::ImageRequestBudget {
                representation: dsh_llm::image_offload::ImageRepresentation::Base64,
                max_bytes: Some(20 * 1024 * 1024),
                max_images: Some(600),
                byte_quantum: Some(10 * 1024 * 1024),
                count_quantum: Some(20),
            };
            let count = dsh_llm::image_offload::required_image_offload(
                &options.messages,
                &budget,
                |a| self.image_fetcher.as_ref().and_then(|f| f(a)).map(|b| b.len() as u64).unwrap_or(a.bytes),
            );
            if count > 0 {
                let mut err = LlmError::new(
                    format!(
                        "DeepSeek Messages base64 request images exceed the route budget; {count} more oldest occurrence(s) must be offloaded."
                    ),
                    "IMAGE_OFFLOAD_REQUIRED",
                );
                err.failure.offload_images = Some(count);
                return Err(err);
            }
        }
        let body = self.build_body(&options);
        let resp = self
            .client
            .post(self.endpoint())
            .bearer_auth(&self.api_key)
            .json(&body)
            .send()
            .await
            .map_err(|e| LlmError::new(format!("request failed: {e}"), dsh_llm::TRANSPORT))?;

        let status = resp.status();
        if !status.is_success() {
            let status_code = status.as_u16();
            let detail = resp
                .text()
                .await
                .unwrap_or_else(|_| format!("HTTP {status_code}"));
            return Ok(Self::finish_stream(Self::classify_http_failure(status_code, &detail)));
        }

        let bytes = Box::pin(resp.bytes_stream()) as ByteStream;
        Ok(Self::chunk_stream(bytes, signal))
    }
}

// --- SSE tokenizer and chunk mapper ----------------------------------------

#[derive(Default)]
struct StreamCtx {
    reasoning_started: bool,
    text_started: bool,
    tool_blocks: HashMap<usize, ToolBlock>,
    any_content: bool,
    finish_reason: Option<String>,
}

struct ToolBlock {
    id: Option<CallId>,
    name_sent: bool,
    started: bool,
}

impl StreamCtx {
    /// Parse one SSE event into the chunks it yields.
    fn handle_event(&mut self, event: &str) -> Vec<StreamChunk> {
        let mut datas: Vec<&str> = Vec::new();
        for line in event.lines() {
            let line = line.strip_prefix('\r').unwrap_or(line);
            if let Some(rest) = line.strip_prefix("data:") {
                datas.push(rest.trim_start());
            }
        }
        if datas.is_empty() {
            return Vec::new();
        }
        let data = datas.join("\n");
        if data == "[DONE]" {
            return vec![self.final_finish()];
        }
        match serde_json::from_str::<Value>(&data) {
            Ok(v) => {
                let mut out = Vec::new();
                self.handle_chunk(&v, &mut out);
                out
            }
            Err(_) => Vec::new(),
        }
    }

    fn handle_chunk(&mut self, v: &Value, out: &mut Vec<StreamChunk>) {
        if let Some(usage) = v.get("usage").filter(|u| !u.is_null()) {
            out.push(StreamChunk::Usage { usage: DeepSeekAdapter::map_usage(usage) });
        }

        let Some(choices) = v.get("choices").and_then(|c| c.as_array()) else {
            return;
        };
            for choice in choices {
                let delta = choice.get("delta").cloned().unwrap_or(Value::Null);

                // DeepSeek 官方用 reasoning_content；部分 OpenAI 兼容端点
                // （如 sensenova）用 reasoning——两者都接受
                let reasoning_delta = delta
                    .get("reasoning_content")
                    .and_then(|x| x.as_str())
                    .or_else(|| delta.get("reasoning").and_then(|x| x.as_str()))
                    .unwrap_or_default();
                if !reasoning_delta.is_empty() {
                    self.any_content = true;
                    if !self.reasoning_started {
                        out.push(StreamChunk::BlockStart {
                            index: 0,
                            block_type: ContentBlockType::Reasoning,
                        });
                        self.reasoning_started = true;
                    }
                    out.push(StreamChunk::ReasoningDelta { index: 0, text: reasoning_delta.to_string() });
                }

            if let Some(c) = delta.get("content").and_then(|x| x.as_str())
                && !c.is_empty() {
                    self.any_content = true;
                    let index = if self.reasoning_started { 1 } else { 0 };
                    if !self.text_started {
                        out.push(StreamChunk::BlockStart { index, block_type: ContentBlockType::Text });
                        self.text_started = true;
                    }
                    out.push(StreamChunk::TextDelta { index, text: c.to_string() });
                }

            if let Some(tcs) = delta.get("tool_calls").and_then(|x| x.as_array()) {
                self.any_content = true;
                let base = (self.reasoning_started as usize) + (self.text_started as usize);
                for tc in tcs {
                    let provider_index = tc.get("index").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
                    let block_index = base + provider_index;
                    let block = self.tool_blocks.entry(provider_index).or_insert(ToolBlock {
                        id: None,
                        name_sent: false,
                        started: false,
                    });
                    // id/name 只在首个 delta 出现，后续 delta 回传空串：
                    // 空串视为缺省，否则会把已收到的真实 id 覆盖掉，
                    // 回传历史时端点报 missing `messages.tool_calls.id`。
                    let id = tc
                        .get("id")
                        .and_then(|x| x.as_str())
                        .filter(|s| !s.is_empty())
                        .map(CallId::new)
                        .or_else(|| block.id.clone());
                    let name = tc
                        .get("function")
                        .and_then(|f| f.get("name"))
                        .and_then(|x| x.as_str())
                        .filter(|s| !s.is_empty());
                    let arguments = tc
                        .get("function")
                        .and_then(|f| f.get("arguments"))
                        .and_then(|x| x.as_str())
                        .unwrap_or("");

                    if !block.started {
                        out.push(StreamChunk::BlockStart {
                            index: block_index,
                            block_type: ContentBlockType::ToolCall,
                        });
                        block.started = true;
                    }
                    let name_once = if block.name_sent { None } else { name.map(|n| n.to_string()) };
                    if name_once.is_some() {
                        block.name_sent = true;
                    }
                    if let Some(i) = id {
                        block.id = Some(i.clone());
                    }
                    out.push(StreamChunk::ToolCallDelta {
                        index: block_index,
                        id: block.id.clone().unwrap_or_else(|| CallId::new(format!("call-{block_index}"))),
                        name: name_once,
                        arguments_delta: arguments.to_string(),
                    });
                }
            }

            if let Some(fr) = choice.get("finish_reason").and_then(|x| x.as_str())
                && !fr.is_empty() && self.finish_reason.is_none() {
                    self.finish_reason = Some(fr.to_string());
                }
        }
    }

    fn final_finish(&self) -> StreamChunk {
        let reason = match self.finish_reason.as_deref() {
            Some("length") => FinishReason::MaxTokens,
            Some("tool_calls") => FinishReason::ToolCalls,
            _ => {
                if !self.any_content {
                    FinishReason::Error {
                        failure: LlmFailure {
                            message: "empty model response".to_string(),
                            code: dsh_llm::EMPTY_RESPONSE.to_string(),
                            status: None,
                            provider_retry_after_ms: None,
                            request_id: None,
            offload_images: None,
                        },
                    }
                } else {
                    FinishReason::Stop
                }
            }
        };
        StreamChunk::Finish { reason, replay_state: None }
    }
}

/// Extract one complete SSE event (up to and including a blank line) from the
/// front of `buf`, if present. Handles both `\n\n` and `\r\n\r\n`.
pub(crate) fn take_event(buf: &mut Vec<u8>) -> Option<String> {
    let (pos, sep_len) = if let Some(p) = buf.windows(2).position(|w| w == b"\n\n") {
        (p, 2)
    } else if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
        (p, 4)
    } else {
        return None;
    };
    let event: Vec<u8> = buf.drain(..pos + sep_len).collect();
    Some(String::from_utf8_lossy(&event).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 回归：DeepSeek 兼容端点只在首个 tool_call delta 带 id，后续 delta
    /// 回传 `"id": ""`。空串不得覆盖已收到的真实 id，否则回传历史时端点
    /// 报 missing `messages.tool_calls.id`（HTTP 400）。
    #[test]
    fn tool_call_id_survives_empty_id_deltas() {
        let mut ctx = StreamCtx::default();
        let first = ctx.handle_event(
            r#"data: {"choices":[{"index":0,"delta":{"role":"assistant","tool_calls":[{"index":0,"id":"call_abc","type":"function","function":{"name":"fs","arguments":""}}]},"finish_reason":""}]}"#,
        );
        let rest = ctx.handle_event(
            r#"data: {"choices":[{"index":0,"delta":{"tool_calls":[{"index":0,"id":"","function":{"arguments":"{\"op\": \"list\"}"}}]},"finish_reason":""}]}"#,
        );

        let ids: Vec<&str> = first
            .iter()
            .chain(&rest)
            .filter_map(|c| match c {
                StreamChunk::ToolCallDelta { id, .. } => Some(id.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(ids, ["call_abc", "call_abc"]);

        // 首个 delta 的 name 也不能被后续 delta 的空串抹掉。
        let names: Vec<Option<&str>> = first
            .iter()
            .chain(&rest)
            .filter_map(|c| match c {
                StreamChunk::ToolCallDelta { name, .. } => Some(name.as_deref()),
                _ => None,
            })
            .collect();
        assert_eq!(names, [Some("fs"), None]);
    }

    /// 确定性 4xx 归为 INVALID_REQUEST（不可重试）；408/429 保持可重试。
    #[test]
    fn http_4xx_classification() {
        let f = DeepSeekAdapter::classify_http_failure(400, r#"{"error":{"message":"missing id"}}"#);
        assert_eq!(f.code, dsh_llm::INVALID_REQUEST);
        assert_eq!(DeepSeekAdapter::classify_http_failure(404, "no route").code, dsh_llm::INVALID_REQUEST);
        assert_eq!(DeepSeekAdapter::classify_http_failure(408, "timeout").code, dsh_llm::TIMEOUT);
        let rl = DeepSeekAdapter::classify_http_failure(429, "tpm exhausted");
        assert_eq!(rl.code, "RATE_LIMIT");
        let policy = dsh_llm::ResolvedRetryPolicy::default();
        assert!(!policy.is_retryable(&f.code));
        assert!(policy.is_retryable(&rl.code));
    }

    /// 瞬时故障的编码与默认重试集（上游 `transport.ts` 分类 +
    /// `retry-policy.ts` DEFAULT_RETRYABLE_CODES）：5xx → SERVER、402 → QUOTA、
    /// 发送/流中传输失败 → TRANSPORT。此前 5xx 与传输失败都编码为 UNKNOWN，
    /// 只因 UNKNOWN 恰在可重试集里才被重试。
    #[test]
    fn transient_failures_use_upstream_codes_and_default_retry_set() {
        let server = DeepSeekAdapter::classify_http_failure(503, r#"{"error":{"type":"api_error"}}"#);
        assert_eq!(server.code, dsh_llm::SERVER);
        assert_eq!(server.status, Some(503));
        assert_eq!(DeepSeekAdapter::classify_http_failure(500, "boom").code, dsh_llm::SERVER);
        let quota = DeepSeekAdapter::classify_http_failure(402, "insufficient balance");
        assert_eq!(quota.code, dsh_llm::QUOTA);

        let policy = dsh_llm::ResolvedRetryPolicy::default();
        for code in [dsh_llm::SERVER, dsh_llm::TRANSPORT, dsh_llm::RATE_LIMIT, dsh_llm::TIMEOUT, dsh_llm::EMPTY_RESPONSE] {
            assert!(policy.is_retryable(code), "{code} is transient and retried by default");
        }
        for code in [dsh_llm::QUOTA, dsh_llm::INVALID_REQUEST, dsh_llm::INVALID_CREDENTIAL, dsh_llm::UNKNOWN] {
            assert!(!policy.is_retryable(code), "{code} must not be retried by default");
        }
        assert_eq!(
            dsh_llm::ResolvedRetryPolicy::DEFAULT_RETRYABLE_CODES,
            [
                dsh_llm::EMPTY_RESPONSE,
                dsh_llm::INVALID_TOOL_ARGUMENTS,
                dsh_llm::RATE_LIMIT,
                dsh_llm::SERVER,
                dsh_llm::TIMEOUT,
                dsh_llm::TRANSPORT,
            ]
        );
        let dsh_llm::ResolvedRetryPolicy::Normal { max_retries, initial_delay_ms, max_delay_ms, jitter_ratio, .. } =
            policy
        else {
            panic!("default policy is the normal mode");
        };
        assert_eq!((max_retries, initial_delay_ms, max_delay_ms), (5, 500, 10_000));
        assert!((jitter_ratio - 0.1).abs() < 1e-9);
    }
}