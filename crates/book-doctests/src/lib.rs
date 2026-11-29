//! Test-only harness compiling every Rust block fenced in the book chapters.
//!
//! The book teaches the SDK through prose; this crate keeps the prose honest.
//! Each fenced Rust block from the chapters is transcribed below as a doctest,
//! with its fence mark preserved: blocks fenced `no_run` compile but never
//! execute, while plain blocks compile and run. The plain blocks need no
//! credentials and no network, so the suite passes on a keyless machine with
//! no network access.
//!
//! This crate lives outside `book/` so the site build never copies it, and it
//! stays unpublished so it may depend on the SDK crate for tests.
//!
//! Export-only module: this file holds module docs only and declares no items,
//! so there is nothing for an inline test module to cover. The doctests below
//! are the crate's test surface. A failing doctest is fixed in the chapter or
//! in the SDK code the block shows, never by editing the transcription or the
//! fence mark here.
//!
//! ## First call (`ch02-01-first-call.md`)
//!
//! ```rust,no_run
//! use airsdk_claude::prelude::*;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let api_key = ApiKey::new(std::env::var("ANTHROPIC_API_KEY")?)?;
//!     let client = Client::builder()?.api_key(api_key).build()?;
//!
//!     println!("client ready");
//!     Ok(())
//! }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_claude::prelude::*;
//! use airsdk_claude::messages::ContentBlock;
//!
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("ANTHROPIC_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! let req = MessageRequest::builder()
//!     .model(ModelId::claude_sonnet_5())
//!     .max_tokens(MaxTokens::new(1024))
//!     .add_user_text("Say hi.")
//!     .build();
//!
//! let msg = client.messages().create(req).await?;
//!
//! for block in &msg.content {
//!     if let ContentBlock::Text(t) = block {
//!         println!("{}", t.text);
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_claude::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("ANTHROPIC_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let req = MessageRequest::builder()
//! #     .model(ModelId::claude_sonnet_5())
//! #     .max_tokens(MaxTokens::new(1024))
//! #     .add_user_text("Say hi.")
//! #     .build();
//! # let msg = client.messages().create(req).await?;
//! println!("stop_reason: {:?}", msg.stop_reason);
//! println!(
//!     "usage: input={} output={}",
//!     msg.usage.input_tokens, msg.usage.output_tokens
//! );
//! # Ok(())
//! # }
//! ```
//!
//! ## Streaming (`ch02-02-streaming.md`)
//!
//! ```rust,no_run
//! use std::pin::Pin;
//!
//! use airsdk_claude::messages::{ContentDelta, StreamEvent};
//! use airsdk_claude::prelude::*;
//! use futures_core::Stream as _;
//!
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("ANTHROPIC_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! let req = MessageRequest::builder()
//!     .model(ModelId::claude_sonnet_5())
//!     .max_tokens(MaxTokens::new(1024))
//!     .add_user_text("Count from one to five.")
//!     .build();
//!
//! let mut stream = client.messages().stream(req).await?;
//!
//! loop {
//!     let next = std::future::poll_fn(|cx| Pin::new(&mut stream).poll_next(cx)).await;
//!     match next {
//!         None => break,
//!         Some(Ok(StreamEvent::ContentBlockDelta {
//!             delta: ContentDelta::TextDelta { text },
//!             ..
//!         })) => {
//!             use std::io::Write as _;
//!             print!("{text}");
//!             std::io::stdout().flush()?;
//!         }
//!         Some(Ok(_)) => {}
//!         Some(Err(e)) => return Err(e.into()),
//!     }
//! }
//!
//! println!();
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_claude::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("ANTHROPIC_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let req = MessageRequest::builder()
//! #     .model(ModelId::claude_sonnet_5())
//! #     .max_tokens(MaxTokens::new(1024))
//! #     .add_user_text("Count from one to five.")
//! #     .build();
//! let msg = client.messages().stream(req).await?.collect().await?;
//! println!("stop_reason: {:?}", msg.stop_reason);
//! # Ok(())
//! # }
//! ```
//!
//! ## Tools (`ch02-03-tools.md`)
//!
//! ```rust,no_run
//! use airsdk_claude::messages::tools::{Tool, ToolChoice};
//! use airsdk_claude::messages::ContentBlock;
//! use airsdk_claude::prelude::*;
//! use airsdk_claude::types::ToolName;
//!
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("ANTHROPIC_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! let tool = Tool {
//!     name: ToolName::new("get_weather")?,
//!     description: "Look up the current weather for a city.".into(),
//!     input_schema: serde_json::json!({
//!         "type": "object",
//!         "properties": { "city": { "type": "string" } },
//!         "required": ["city"]
//!     }),
//!     cache_control: None,
//!     strict: None,
//!     eager_input_streaming: None,
//! };
//!
//! let req = MessageRequest::builder()
//!     .model(ModelId::claude_sonnet_5())
//!     .max_tokens(MaxTokens::new(1024))
//!     .add_user_text("What is the weather in Paris?")
//!     .tools([tool])
//!     .tool_choice(ToolChoice::Auto)
//!     .build();
//!
//! let assistant_msg = client.messages().create(req).await?;
//!
//! let Some(tu) = assistant_msg.content.iter().find_map(|b| match b {
//!     ContentBlock::ToolUse(tu) => Some(tu.clone()),
//!     _ => None,
//! }) else {
//!     println!("Claude did not call the tool.");
//!     return Ok(());
//! };
//!
//! println!("Tool called: {} with input: {}", tu.name.as_str(), tu.input);
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! use airsdk_claude::messages::tools::{Tool, ToolChoice, ToolResultBlock};
//! use airsdk_claude::messages::{ContentBlock, ContentBlockParam, MessageContent, Role};
//! use airsdk_claude::prelude::*;
//! use airsdk_claude::types::ToolName;
//!
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("ANTHROPIC_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let max_tokens = MaxTokens::new(1024);
//! # let tool = Tool {
//! #     name: ToolName::new("get_weather")?,
//! #     description: "Look up the current weather for a city.".into(),
//! #     input_schema: serde_json::json!({
//! #         "type": "object",
//! #         "properties": { "city": { "type": "string" } },
//! #         "required": ["city"]
//! #     }),
//! #     cache_control: None,
//! #     strict: None,
//! #     eager_input_streaming: None,
//! # };
//! # let req = MessageRequest::builder()
//! #     .model(ModelId::claude_sonnet_5())
//! #     .max_tokens(max_tokens)
//! #     .add_user_text("What is the weather in Paris?")
//! #     .tools([tool.clone()])
//! #     .tool_choice(ToolChoice::Auto)
//! #     .build();
//! # let assistant_msg = client.messages().create(req).await?;
//! # let Some(tu) = assistant_msg.content.iter().find_map(|b| match b {
//! #     ContentBlock::ToolUse(tu) => Some(tu.clone()),
//! #     _ => None,
//! # }) else {
//! #     return Ok(());
//! # };
//! // Your code would look the weather up here.
//! let result_body =
//!     serde_json::json!({"temperature": "18°C", "condition": "partly cloudy"}).to_string();
//! let tool_result = ToolResultBlock::text(tu.id.clone(), result_body);
//!
//! let follow_up = MessageRequest::builder()
//!     .model(ModelId::claude_sonnet_5())
//!     .max_tokens(max_tokens)
//!     .add_message(
//!         Role::User,
//!         MessageContent::Text("What is the weather in Paris?".into()),
//!     )
//!     .add_message(
//!         Role::Assistant,
//!         MessageContent::Blocks(vec![ContentBlockParam::ToolUse(tu)]),
//!     )
//!     .add_message(
//!         Role::User,
//!         MessageContent::Blocks(vec![ContentBlockParam::ToolResult(tool_result)]),
//!     )
//!     .tools([tool])
//!     .build();
//!
//! let final_msg = client.messages().create(follow_up).await?;
//! for block in &final_msg.content {
//!     if let ContentBlock::Text(t) = block {
//!         println!("{}", t.text);
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ## Cost and latency (`ch02-04-cost-and-latency.md`)
//!
//! ```rust,no_run
//! # use airsdk_claude::prelude::*;
//! use airsdk_claude::types::{CacheControl, SystemPrompt, SystemSegment};
//!
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("ANTHROPIC_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! let long_prompt = "Reference material that stays the same on every call. ".repeat(500);
//!
//! let segment = SystemSegment::text(long_prompt).with_cache(CacheControl::ephemeral());
//! let req = MessageRequest::builder()
//!     .model(ModelId::claude_sonnet_4_5())
//!     .max_tokens(MaxTokens::new(64))
//!     .system(SystemPrompt::segments(vec![segment]))
//!     .add_user_text("Reply with the single word: ok.")
//!     .build();
//!
//! let msg = client.messages().create(req).await?;
//! println!("written to cache: {:?}", msg.usage.cache_creation_input_tokens);
//! println!("read from cache:  {:?}", msg.usage.cache_read_input_tokens);
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_claude::prelude::*;
//! use airsdk_claude::messages::ThinkingConfig;
//!
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("ANTHROPIC_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! let req = MessageRequest::builder()
//!     .model(ModelId::claude_sonnet_4_5())
//!     .max_tokens(MaxTokens::new(4096))
//!     .thinking(ThinkingConfig::enabled(1024))
//!     .add_user_text("A farmer has 17 sheep. All but 9 run away. How many are left?")
//!     .build();
//!
//! let msg = client.messages().create(req).await?;
//! for block in &msg.content {
//!     match block {
//!         ContentBlock::Thinking(t) => println!("thinking: {}", t.thinking),
//!         ContentBlock::Text(t) => println!("answer: {}", t.text),
//!         _ => {}
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_claude::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("ANTHROPIC_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! let req = MessageRequest::builder()
//!     .model(ModelId::claude_sonnet_4_5())
//!     .max_tokens(MaxTokens::new(256))
//!     .add_user_text("How many tokens is this?")
//!     .build();
//!
//! let count = client.messages().count_tokens(req).await?;
//! println!("{} input tokens", count.input_tokens);
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_claude::prelude::*;
//! use airsdk_claude::messages::{BatchRequest, BatchStatus};
//! use airsdk_claude::types::CustomRequestId;
//!
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("ANTHROPIC_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! let one = |prompt: &str| {
//!     MessageRequest::builder()
//!         .model(ModelId::claude_sonnet_4_5())
//!         .max_tokens(MaxTokens::new(64))
//!         .add_user_text(prompt)
//!         .build()
//! };
//!
//! let batch_req = BatchRequest::builder()
//!     .add(CustomRequestId::new("greeting")?, one("Say hello in French."))
//!     .add(CustomRequestId::new("math")?, one("What is 6 times 7?"))
//!     .build();
//!
//! let batch = client.messages().batches().create(batch_req).await?;
//! let current = client.messages().batches().get(&batch.id).await?;
//! if current.processing_status == BatchStatus::Ended {
//!     println!("done: {} succeeded", current.request_counts.succeeded);
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ## Richer input (`ch02-05-richer-input.md`)
//!
//! ```rust,no_run
//! # use airsdk_claude::prelude::*;
//! use airsdk_claude::messages::{ImageBlock, ImageMediaType, ImageSource, MessageContent, TextBlock};
//!
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("ANTHROPIC_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let encoded = String::new();
//! // `encoded` is the image file's bytes as a base64 string.
//! let image = ImageBlock {
//!     source: ImageSource::Base64 {
//!         media_type: ImageMediaType::Jpeg,
//!         data: encoded,
//!     },
//!     cache_control: None,
//! };
//!
//! let req = MessageRequest::builder()
//!     .model(ModelId::claude_sonnet_4_5())
//!     .max_tokens(MaxTokens::new(1024))
//!     .add_message(
//!         Role::User,
//!         MessageContent::Blocks(vec![
//!             ContentBlockParam::Image(image),
//!             ContentBlockParam::Text(TextBlock::new("Describe this image in one sentence.")),
//!         ]),
//!     )
//!     .build();
//!
//! let msg = client.messages().create(req).await?;
//! for block in &msg.content {
//!     if let ContentBlock::Text(t) = block {
//!         println!("{}", t.text);
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_claude::prelude::*;
//! use airsdk_claude::messages::{
//!     CitationsConfig, DocumentBlock, DocumentSource, MessageContent, PlainTextMediaType, TextBlock,
//!     TextCitation,
//! };
//!
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("ANTHROPIC_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! let document = DocumentBlock {
//!     source: DocumentSource::Text {
//!         media_type: PlainTextMediaType::TextPlain,
//!         data: "Acme Corp was founded in 1997 in Portland, Oregon.".into(),
//!     },
//!     cache_control: None,
//!     citations: Some(CitationsConfig { enabled: true }),
//!     context: None,
//!     title: Some("acme-facts.txt".into()),
//! };
//!
//! let req = MessageRequest::builder()
//!     .model(ModelId::claude_sonnet_4_5())
//!     .max_tokens(MaxTokens::new(1024))
//!     .add_message(
//!         Role::User,
//!         MessageContent::Blocks(vec![
//!             ContentBlockParam::Document(document),
//!             ContentBlockParam::Text(TextBlock::new("When was Acme Corp founded? Cite the document.")),
//!         ]),
//!     )
//!     .build();
//!
//! let msg = client.messages().create(req).await?;
//! for block in &msg.content {
//!     if let ContentBlock::Text(t) = block {
//!         println!("{}", t.text);
//!         for citation in t.citations.iter().flatten() {
//!             if let TextCitation::CharLocation {
//!                 cited_text,
//!                 start_char_index,
//!                 end_char_index,
//!                 ..
//!             } = citation
//!             {
//!                 println!("cited [{start_char_index}..{end_char_index}]: {cited_text:?}");
//!             }
//!         }
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ## Structured results (`ch02-06-structured-results.md`)
//!
//! ```rust,no_run
//! # use airsdk_claude::prelude::*;
//! use airsdk_claude::messages::structured_outputs::OutputConfig;
//!
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let api_key = ApiKey::new(std::env::var("ANTHROPIC_API_KEY")?)?;
//! let client = Client::builder()?
//!     .api_key(api_key)
//!     .add_anthropic_beta(BetaHeader::new("structured-outputs-2025-11-13")?)
//!     .build()?;
//!
//! let schema = serde_json::json!({
//!     "type": "object",
//!     "properties": {
//!         "city":       { "type": "string" },
//!         "country":    { "type": "string" },
//!         "population": { "type": "integer" }
//!     },
//!     "required": ["city", "country", "population"],
//!     "additionalProperties": false
//! });
//!
//! let req = MessageRequest::builder()
//!     .model(ModelId::claude_sonnet_5())
//!     .max_tokens(MaxTokens::new(1024))
//!     .add_user_text("Give the capital of France as structured data.")
//!     .output_config(OutputConfig::json_schema(schema))
//!     .build();
//!
//! let msg = client.messages().create(req).await?;
//! for block in &msg.content {
//!     if let ContentBlock::Text(t) = block {
//!         let parsed: serde_json::Value = serde_json::from_str(&t.text)?;
//!         println!("{}", serde_json::to_string_pretty(&parsed)?);
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ## Models (`ch02-07-models.md`)
//!
//! ```rust,no_run
//! # use airsdk_claude::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("ANTHROPIC_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! let list = client.models().list().await?;
//! println!("{} models on this page", list.data.len());
//!
//! let info = client.models().get(&ModelId::claude_sonnet_4_5()).await?;
//! println!("{}", info.display_name);
//! println!("max input tokens: {:?}", info.max_input_tokens);
//! println!("max output tokens: {:?}", info.max_tokens);
//!
//! if let Some(caps) = &info.capabilities {
//!     println!("image input: {}", caps.image_input.supported);
//!     println!("pdf input:   {}", caps.pdf_input.supported);
//!     println!("thinking:    {}", caps.thinking.supported);
//!     println!("adaptive:    {}", caps.thinking.types.adaptive.supported);
//!     println!("effort:      {}", caps.effort.supported);
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ## Building larger (`ch02-08-building-larger.md`)
//!
//! ```rust,no_run
//! # use airsdk_claude::prelude::*;
//! use airsdk_claude::transport::ReqwestTransport;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let transport = ReqwestTransport::try_new()?;
//! let api_key = ApiKey::new(std::env::var("ANTHROPIC_API_KEY")?)?;
//!
//! let client = Client::builder_with_transport(transport)
//!     .api_key(api_key)
//!     .build()?;
//! # let _ = client;
//! # Ok(())
//! # }
//! ```
//!
//! ## First session (`ch03-01-first-session.md`)
//!
//! ```rust,no_run
//! use airsdk_claude::agent::{Message, Options, query};
//! use futures_util::StreamExt;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let mut stream = query("Say hi in one short sentence.", Options::default()).await?;
//!
//!     while let Some(frame) = stream.next().await {
//!         println!("{:?}", frame?);
//!     }
//!
//!     Ok(())
//! }
//! ```
//!
//! ```rust,no_run
//! use airsdk_claude::agent::{ContentBlock, Message, Options, query};
//! use futures_util::StreamExt;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let mut stream = query("Say hi in one short sentence.", Options::default()).await?;
//!
//!     while let Some(frame) = stream.next().await {
//!         match frame? {
//!             Message::Assistant(assistant) => {
//!                 for block in &assistant.content {
//!                     if let ContentBlock::Text { text } = block {
//!                         println!("{text}");
//!                     }
//!                 }
//!             }
//!             Message::Result(result) => {
//!                 println!("---");
//!                 println!("session:  {}", result.session_id.as_str());
//!                 println!("turns:    {}", result.num_turns);
//!                 if let Some(cost) = result.total_cost_usd {
//!                     println!("cost:     ${cost:.6}");
//!                 }
//!             }
//!             Message::User(_) | Message::System(_) | Message::StreamEvent(_) => {}
//!             Message::Other(raw) => println!("(unmodelled frame: {raw})"),
//!         }
//!     }
//!
//!     Ok(())
//! }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_claude::agent::{Options, PermissionMode, query};
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let options = Options::builder()
//!     .system_prompt("Answer in one short sentence. Never use a tool.")
//!     .permission_mode(PermissionMode::Plan)
//!     .max_turns(2)
//!     .build();
//!
//! let mut stream = query("What is 2 + 2?", options).await?;
//! # let _ = &mut stream;
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_claude::agent::{Message, Options, query};
//! # use futures_util::StreamExt;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let options = Options::builder().include_partial_messages(true).build();
//! let mut stream = query("Explain what a Rust lifetime is.", options).await?;
//!
//! while let Some(frame) = stream.next().await {
//!     if let Message::StreamEvent(event) = frame? {
//!         // `event.event` is the raw JSON payload of the partial message.
//!         println!("{}", event.event);
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! use airsdk_claude::agent::types::BudgetUsd;
//! use airsdk_claude::agent::{Message, Options, PermissionMode, query};
//! use futures_util::StreamExt;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let schema = serde_json::json!({
//!         "type": "object",
//!         "properties": {
//!             "language": { "type": "string" },
//!             "first_released": { "type": "integer" }
//!         },
//!         "required": ["language", "first_released"],
//!         "additionalProperties": false
//!     });
//!
//!     let options = Options::builder()
//!         .system_prompt("Answer only through the required output schema.")
//!         .permission_mode(PermissionMode::Plan)
//!         .output_schema(schema)
//!         .max_budget_usd(BudgetUsd::new(0.50)?)
//!         .max_turns(3)
//!         .build();
//!
//!     let mut stream = query("Describe the Rust programming language.", options).await?;
//!
//!     while let Some(frame) = stream.next().await {
//!         if let Message::Result(result) = frame? {
//!             match &result.structured_output {
//!                 Some(value) => println!("{}", serde_json::to_string_pretty(value)?),
//!                 None => println!("no structured output; errors: {:?}", result.errors),
//!             }
//!         }
//!     }
//!
//!     Ok(())
//! }
//! ```
//!
//! ## Conversations (`ch03-02-conversations.md`)
//!
//! ```rust,no_run
//! use airsdk_claude::agent::{Client, ContentBlock, Message, Options, PermissionMode};
//! use futures_util::StreamExt;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let options = Options::builder()
//!         .system_prompt("Answer in one short sentence. Never use a tool.")
//!         .permission_mode(PermissionMode::Plan)
//!         .max_turns(2)
//!         .build();
//!
//!     let client = Client::connect(options).await?;
//!
//!     for prompt in [
//!         "Pick a number between 1 and 10 and tell me what it is.",
//!         "Double the number you just picked.",
//!     ] {
//!         println!("> {prompt}");
//!         let mut stream = client.query(prompt).await?;
//!         while let Some(frame) = stream.next().await {
//!             if let Message::Assistant(assistant) = frame? {
//!                 for block in &assistant.content {
//!                     if let ContentBlock::Text { text } = block {
//!                         println!("{text}");
//!                     }
//!                 }
//!             }
//!         }
//!     }
//!
//!     Ok(())
//! }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_claude::agent::{Client, Options};
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::connect(Options::default()).await?;
//! println!("advertised models: {}", client.supported_models().len());
//! println!("slash commands:    {}", client.supported_commands().len());
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_claude::agent::{Client, Options};
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::connect(Options::default()).await?;
//! let context = client.get_context_usage().await?;
//! println!(
//!     "context: {} / {} tokens ({}%) on {}",
//!     context.total_tokens, context.max_tokens, context.percentage, context.model
//! );
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! use std::time::Duration;
//!
//! use airsdk_claude::agent::{Client, Message, Options};
//! use futures_util::StreamExt;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = Client::connect(Options::default()).await?;
//!     let mut stream = client.query("Count slowly from 1 to 500.").await?;
//!
//!     tokio::time::sleep(Duration::from_secs(2)).await;
//!     let receipt = client.interrupt().await?;
//!     println!("interrupted; receipt: {receipt:?}");
//!
//!     while let Some(frame) = stream.next().await {
//!         if let Message::Result(result) = frame? {
//!             println!("stopped after {} turns", result.num_turns);
//!         }
//!     }
//!
//!     Ok(())
//! }
//! ```
//!
//! ## Controlling the agent (`ch03-03-controlling-the-agent.md`)
//!
//! ```rust,no_run
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! use airsdk_claude::agent::{Message, Options, PermissionMode, query};
//! use airsdk_claude::types::ModelId;
//! use futures_util::StreamExt;
//!
//! let options = Options::builder()
//!     .system_prompt("You are a terse code reader. Answer in at most three lines.")
//!     .model(ModelId::claude_sonnet_4_5())
//!     .permission_mode(PermissionMode::Plan)
//!     .allowed_tools(vec!["Read".to_owned(), "Grep".to_owned(), "Glob".to_owned()])
//!     .disallowed_tools(vec!["Bash".to_owned()])
//!     .cwd(std::env::current_dir()?)
//!     .max_turns(4)
//!     .build();
//!
//! let mut stream = query("Which files are in src/agent?", options).await?;
//! while let Some(frame) = stream.next().await {
//!     if let Message::Result(result) = frame? {
//!         println!("finished after {} turn(s)", result.num_turns);
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! use airsdk_claude::agent::types::{
//!     SandboxConfig, SettingSource, Skills, ThinkingConfig, ThinkingDisplay, ThinkingMode,
//! };
//! use airsdk_claude::agent::{Options, PermissionMode, query};
//! use airsdk_claude::types::EffortLevel;
//! use futures_util::StreamExt;
//!
//! let options = Options::builder()
//!     .permission_mode(PermissionMode::Plan)
//!     .thinking(ThinkingConfig {
//!         mode: ThinkingMode::Enabled { budget_tokens: Some(2048) },
//!         display: Some(ThinkingDisplay::Summarized),
//!     })
//!     .effort(EffortLevel::Low)
//!     .setting_sources([SettingSource::User, SettingSource::Project])
//!     .settings_inline(serde_json::json!({ "includeCoAuthoredBy": false }))
//!     .sandbox(SandboxConfig {
//!         enabled: Some(true),
//!         fail_if_unavailable: Some(false),
//!         ..SandboxConfig::default()
//!     })
//!     .skills(Skills::All)
//!     .max_turns(2)
//!     .build();
//!
//! let mut stream = query("Why does Rust have both String and &str?", options).await?;
//! while let Some(frame) = stream.next().await {
//!     frame?;
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ```rust
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use airsdk_claude::agent::{AgentDefinition, Options, PermissionMode};
//! use airsdk_claude::types::ModelId;
//!
//! let summarizer = AgentDefinition::new(
//!     "Summarizes a file in three bullet points.",
//!     "You summarize source files. Reply with exactly three bullet points.",
//! )?
//! .with_tools(vec!["Read".to_owned(), "Glob".to_owned()])
//! .with_model(ModelId::claude_haiku_4_5())
//! .with_max_turns(3);
//!
//! // A definition with no description or prompt is refused when it is built.
//! assert!(AgentDefinition::new("", "You summarize source files.").is_err());
//!
//! let options = Options::builder()
//!     .permission_mode(PermissionMode::Plan)
//!     .agent("summarizer", summarizer)
//!     .build();
//! # let _ = options;
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! use airsdk_claude::agent::{Client, Options, PermissionMode};
//! use airsdk_claude::types::ModelId;
//!
//! let client = Client::connect(Options::builder().permission_mode(PermissionMode::Plan).build()).await?;
//!
//! client.set_model(ModelId::claude_haiku_4_5()).await?;
//! client.set_permission_mode(PermissionMode::AcceptEdits).await?;
//!
//! let status = client.mcp_status().await?;
//! println!("{} MCP server(s)", status.servers.len());
//!
//! if let Some(receipt) = client.interrupt().await? {
//!     println!("{} item(s) still queued", receipt.still_queued.len());
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ## Your code in the loop (`ch03-04-your-code-in-the-loop.md`)
//!
//! ```rust
//! use std::sync::Arc;
//!
//! use airsdk_claude::agent::cancel::CancelSignal;
//! use airsdk_claude::agent::error::AgentError;
//! use airsdk_claude::agent::{
//!     Options, PermissionContext, PermissionDecision, PermissionMode, PermissionPolicy,
//! };
//!
//! /// Lets `ls` through as `ls -la` and refuses every other command.
//! struct ReadOnlyShell;
//!
//! #[async_trait::async_trait]
//! impl PermissionPolicy for ReadOnlyShell {
//!     async fn can_use_tool(
//!         &self,
//!         tool: &str,
//!         input: &serde_json::Value,
//!         _ctx: PermissionContext,
//!         _cancel: CancelSignal,
//!     ) -> Result<PermissionDecision, AgentError> {
//!         let command = input.get("command").and_then(serde_json::Value::as_str);
//!         if tool == "Bash" && command == Some("ls") {
//!             let mut rewritten = input.clone();
//!             rewritten["command"] = "ls -la".into();
//!             return Ok(PermissionDecision::allow_with(rewritten));
//!         }
//!         Ok(PermissionDecision::deny(format!("{tool} is not allowed here")))
//!     }
//! }
//!
//! let options = Options::builder()
//!     // `Default` asks; `BypassPermissions` skips the policy entirely.
//!     .permission_mode(PermissionMode::Default)
//!     .permission_policy(Arc::new(ReadOnlyShell))
//!     .build();
//! # let _ = options;
//! ```
//!
//! ```rust
//! use std::sync::Arc;
//!
//! use airsdk_claude::agent::cancel::CancelSignal;
//! use airsdk_claude::agent::error::AgentError;
//! use airsdk_claude::agent::{Hook, HookDecision, HookEvent, HookInput, HookOutput, Options};
//!
//! /// Blocks any `Bash` command that deletes files.
//! struct BlockDeletes;
//!
//! #[async_trait::async_trait]
//! impl Hook for BlockDeletes {
//!     async fn call(&self, input: HookInput, _cancel: CancelSignal) -> Result<HookOutput, AgentError> {
//!         let command = input
//!             .data
//!             .get("tool_input")
//!             .and_then(|tool_input| tool_input.get("command"))
//!             .and_then(serde_json::Value::as_str)
//!             .unwrap_or_default();
//!
//!         if command.contains("rm ") {
//!             return Ok(HookOutput {
//!                 decision: Some(HookDecision::Block),
//!                 reason: Some(format!("`{command}` deletes files")),
//!                 ..HookOutput::default()
//!             });
//!         }
//!         Ok(HookOutput::default())
//!     }
//! }
//!
//! let options = Options::builder()
//!     // The matcher narrows this hook to the `Bash` tool.
//!     .hook(HookEvent::PreToolUse, Some("Bash".to_owned()), Arc::new(BlockDeletes))
//!     .build();
//! # let _ = options;
//! ```
//!
//! ```rust
//! use airsdk_claude::agent::{Options, PermissionMode, SdkMcpServer, ToolResult, tool};
//!
//! let word_count = tool(
//!     "word_count",
//!     "Count the words in a piece of text.",
//!     serde_json::json!({
//!         "type": "object",
//!         "properties": { "text": { "type": "string" } },
//!         "required": ["text"]
//!     }),
//!     |args| async move {
//!         let text = args.get("text").and_then(serde_json::Value::as_str).unwrap_or_default();
//!         Ok(ToolResult::text(text.split_whitespace().count().to_string()))
//!     },
//! );
//!
//! let server = SdkMcpServer::builder("calc").version("1.0.0").tool(word_count).build();
//!
//! let options = Options::builder()
//!     .permission_mode(PermissionMode::Default)
//!     // Tools from an in-process server are named `mcp__<server>__<tool>`.
//!     // Naming one here approves it without asking. Other tools are not approved by this line.
//!     .allowed_tools(vec!["mcp__calc__word_count".to_owned()])
//!     .sdk_mcp_server(server)
//!     .build();
//! # let _ = options;
//! ```
//!
//! ```rust
//! use airsdk_claude::agent::cancel::CancelSignal;
//! use airsdk_claude::agent::error::AgentError;
//!
//! async fn wait_for_answer(cancel: CancelSignal) -> Result<bool, AgentError> {
//!     tokio::select! {
//!         // Stand-in for a slow wait, such as a person at a prompt.
//!         () = tokio::time::sleep(std::time::Duration::from_secs(60)) => Ok(true),
//!         () = cancel.cancelled() => Err(AgentError::Interrupted),
//!     }
//! }
//! # let _ = wait_for_answer;
//! ```
//!
//! ## Sessions (`ch03-05-sessions.md`)
//!
//! ```rust,no_run
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! use airsdk_claude::agent::types::SessionControl;
//! use airsdk_claude::agent::{Message, Options, query};
//! use futures_util::StreamExt;
//!
//! // The first run starts a session. Its id arrives on the result frame.
//! let mut stream = query("Remember this word: pangolin.", Options::default()).await?;
//! let mut session = None;
//! while let Some(frame) = stream.next().await {
//!     if let Message::Result(result) = frame? {
//!         session = Some(result.session_id);
//!     }
//! }
//! let session = session.ok_or("the turn ended without a result frame")?;
//!
//! // Resume it in place: the agent sees the earlier turn.
//! let resumed = Options::builder()
//!     .session(SessionControl::Resume { id: session.clone(), fork: false, resume_at: None })
//!     .build();
//! let mut stream = query("What word did I ask you to remember?", resumed).await?;
//! while let Some(frame) = stream.next().await {
//!     frame?;
//! }
//!
//! // Or fork it: same history, a new session id.
//! let forked = Options::builder()
//!     .session(SessionControl::Resume { id: session, fork: true, resume_at: None })
//!     .build();
//! let mut stream = query("Same question, with an exclamation mark.", forked).await?;
//! while let Some(frame) = stream.next().await {
//!     frame?;
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ```rust
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use airsdk_claude::agent::{ListOptions, MessagesOptions, SessionArchive};
//!
//! let config_root = tempfile::tempdir()?;
//! let archive = SessionArchive::with_base(config_root.path());
//!
//! // An empty store lists nothing.
//! assert!(archive.list(ListOptions::default()).await?.is_empty());
//!
//! // A session that is not on disk is `None` or empty, not an error.
//! let id = "00000000-0000-0000-0000-000000000000";
//! assert!(archive.info(id, None).await?.is_none());
//! assert!(archive.messages(id, MessagesOptions::default()).await?.is_empty());
//!
//! // Renaming and tagging need the session file to exist, so these are errors.
//! assert!(archive.rename(id, "my session", None).await.is_err());
//! assert!(archive.tag(id, Some("keep"), None).await.is_err());
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use airsdk_claude::agent::{ListOptions, SessionArchive};
//!
//! let archive = SessionArchive::new()?;
//! let recent = archive
//!     .list(ListOptions {
//!         dir: Some(std::env::current_dir()?),
//!         limit: Some(5),
//!         ..ListOptions::default()
//!     })
//!     .await?;
//! for info in &recent {
//!     println!("{}  {}", info.session_id.as_str(), info.summary);
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! use airsdk_claude::agent::{Client, Message, Options};
//! use futures_util::StreamExt;
//!
//! let warm = Client::startup(Options::default()).await?;
//!
//! // ... wait for the user's input here; the process is already running ...
//!
//! let mut session = warm.query("Name one Rust crate for async I/O.").await?;
//! while let Some(frame) = session.stream().next().await {
//!     if let Message::Result(_) = frame? {
//!         break;
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! use airsdk_claude::agent::types::Prompt;
//! use airsdk_claude::agent::{Client, Message, Options};
//! use futures_util::StreamExt;
//!
//! let client = Client::connect(Options::default()).await?;
//!
//! let turns = futures_util::stream::iter([
//!     "Remember the number 7.".to_owned(),
//!     "Add 5 to it.".to_owned(),
//!     "What is the running total?".to_owned(),
//! ]);
//!
//! let mut stream = client.query(Prompt::stream(turns)).await?;
//! // This stream ends at the first `Result` frame.
//! while let Some(frame) = stream.next().await {
//!     if let Message::Result(result) = frame? {
//!         println!("{} turn(s): {}", result.num_turns, result.result);
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ## Interactive sessions (`ch03-06-interactive.md`)
//!
//! ```rust
//! use airsdk_claude::types::ModelId;
//!
//! /// What the UI asks the agent task to do.
//! enum Command {
//!     Prompt(String),
//!     Interrupt,
//!     SetModel(ModelId),
//!     Quit,
//! }
//!
//! /// What the agent task tells the UI to show.
//! enum UiEvent {
//!     Line(String),
//!     TurnDone,
//! }
//! # let _ = (Command::Interrupt, UiEvent::TurnDone);
//! ```
//!
//! ```rust,no_run
//! # async fn run() -> Result<(), Box<dyn std::error::Error>> {
//! use airsdk_claude::agent::{AgentError, Client, ContentBlock, Message, Options};
//! use airsdk_claude::types::ModelId;
//! use futures_util::StreamExt;
//! use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
//!
//! enum Command {
//!     Prompt(String),
//!     Interrupt,
//!     SetModel(ModelId),
//!     Quit,
//! }
//!
//! enum UiEvent {
//!     Line(String),
//!     TurnDone,
//! }
//!
//! /// Stream one turn, listening for commands while it runs.
//! /// Returns `true` if the person asked to quit during the turn.
//! async fn run_turn(
//!     client: &Client,
//!     prompt: &str,
//!     commands: &mut UnboundedReceiver<Command>,
//!     events: &UnboundedSender<UiEvent>,
//! ) -> Result<bool, AgentError> {
//!     let mut quit = false;
//!     let mut stream = client.query(prompt).await?;
//!     loop {
//!         tokio::select! {
//!             Some(command) = commands.recv() => match command {
//!                 Command::Interrupt => {
//!                     client.interrupt().await?;
//!                 }
//!                 Command::Quit => {
//!                     quit = true;
//!                     break;
//!                 }
//!                 // A prompt or model change typed mid-turn is dropped.
//!                 Command::Prompt(_) | Command::SetModel(_) => {}
//!             },
//!             frame = stream.next() => match frame {
//!                 None => break,
//!                 Some(frame) => match frame? {
//!                     Message::Assistant(assistant) => {
//!                         for block in &assistant.content {
//!                             if let ContentBlock::Text { text } = block {
//!                                 let _ = events.send(UiEvent::Line(text.clone()));
//!                             }
//!                         }
//!                     }
//!                     // The result frame ends the turn.
//!                     Message::Result(_) => break,
//!                     _ => {}
//!                 },
//!             },
//!         }
//!     }
//!     let _ = events.send(UiEvent::TurnDone);
//!     Ok(quit)
//! }
//!
//! /// Own the session and service commands until told to quit.
//! async fn run_agent(
//!     mut commands: UnboundedReceiver<Command>,
//!     events: UnboundedSender<UiEvent>,
//! ) -> Result<(), AgentError> {
//!     let client = Client::connect(Options::default()).await?;
//!     while let Some(command) = commands.recv().await {
//!         match command {
//!             Command::Prompt(text) => {
//!                 if run_turn(&client, &text, &mut commands, &events).await? {
//!                     break;
//!                 }
//!             }
//!             Command::SetModel(model) => client.set_model(model).await?,
//!             // Nothing is running, so there is nothing to interrupt.
//!             Command::Interrupt => {}
//!             Command::Quit => break,
//!         }
//!     }
//!     Ok(())
//! }
//!
//! let (command_tx, command_rx) = unbounded_channel();
//! let (event_tx, _event_rx) = unbounded_channel();
//! tokio::spawn(run_agent(command_rx, event_tx));
//! command_tx.send(Command::Prompt("Say hello.".to_owned()))?;
//! # Ok(())
//! # }
//! ```
//!
//! ```rust
//! use airsdk_claude::agent::cancel::CancelSignal;
//! use airsdk_claude::agent::error::AgentError;
//! use airsdk_claude::agent::{PermissionContext, PermissionDecision, PermissionPolicy};
//! use tokio::sync::{mpsc, oneshot};
//!
//! /// A question for the UI, with the channel to answer it on.
//! struct Question {
//!     tool: String,
//!     reply: oneshot::Sender<bool>,
//! }
//!
//! struct AskTheUser {
//!     to_ui: mpsc::UnboundedSender<Question>,
//! }
//!
//! #[async_trait::async_trait]
//! impl PermissionPolicy for AskTheUser {
//!     async fn can_use_tool(
//!         &self,
//!         tool: &str,
//!         _input: &serde_json::Value,
//!         _ctx: PermissionContext,
//!         cancel: CancelSignal,
//!     ) -> Result<PermissionDecision, AgentError> {
//!         let (reply, answer) = oneshot::channel();
//!         let question = Question { tool: tool.to_owned(), reply };
//!         if self.to_ui.send(question).is_err() {
//!             return Ok(PermissionDecision::deny("the UI is closed"));
//!         }
//!
//!         tokio::select! {
//!             answer = answer => match answer {
//!                 Ok(true) => Ok(PermissionDecision::allow()),
//!                 Ok(false) => Ok(PermissionDecision::deny("denied by the user")),
//!                 Err(_) => Ok(PermissionDecision::deny("the UI is closed")),
//!             },
//!             () = cancel.cancelled() => Err(AgentError::Interrupted),
//!         }
//!     }
//! }
//! # let _ = |q: Question| q.tool;
//! ```
//!
//! ## Three pillars (`ch04-01-three-pillars.md`)
//!
//! ```rust
//! use airsdk_claude::agent::{self, EffortLevel};
//! use airsdk_claude::messages::MessageRequest;
//! use airsdk_claude::types::{MaxTokens, ModelId};
//!
//! // One value, two pillars.
//! let session = agent::Options::builder().effort(EffortLevel::High).build();
//! let request = MessageRequest::builder()
//!     .model(ModelId::claude_sonnet_5())
//!     .max_tokens(MaxTokens::new(64))
//!     .effort(EffortLevel::High)
//!     .build();
//!
//! assert_eq!(session.effort, Some(EffortLevel::High));
//! assert_eq!(
//!     serde_json::to_value(&request).unwrap()["output_config"]["effort"],
//!     "high"
//! );
//! ```
//!
//! ## Messages design (`ch04-02-messages-design.md`)
//!
//! ```rust
//! use airsdk_claude::prelude::*;
//!
//! let key = ApiKey::new("sk-ant-example")?;
//! let client = Client::builder()?.api_key(key).build()?;
//!
//! // A clone shares the same state.
//! let other = client.clone();
//! assert_eq!(client.ref_count(), 2);
//! drop(other);
//! assert_eq!(client.ref_count(), 1);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ```rust
//! use airsdk_claude::messages::{ContentBlock, ContentBlockParam, TextBlock};
//!
//! // Blocks both directions share convert.
//! let reply = vec![ContentBlock::Text(TextBlock::new("hi"))];
//! let echoed = ContentBlockParam::try_from_response(reply)?;
//! assert_eq!(echoed.len(), 1);
//!
//! // A block the crate cannot send fails, and the error names it.
//! let unsendable = ContentBlock::Unknown(serde_json::json!({"type": "server_tool_use"}));
//! let err = ContentBlockParam::try_from(unsendable).unwrap_err();
//! assert_eq!(err.block_type(), "server_tool_use");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ```rust
//! use airsdk_claude::messages::{ContentBlock, MessageAccumulator, StreamEvent};
//!
//! let events = [
//!     r#"{"type":"message_start","message":{"id":"msg_01","type":"message","role":"assistant",
//!         "model":"claude-sonnet-4-5","content":[],"stop_reason":null,"stop_sequence":null,
//!         "usage":{"input_tokens":1,"output_tokens":0}}}"#,
//!     r#"{"type":"content_block_start","index":0,
//!         "content_block":{"type":"tool_use","id":"toolu_01","name":"weather","input":{}}}"#,
//!     r#"{"type":"content_block_delta","index":0,
//!         "delta":{"type":"input_json_delta","partial_json":"{\"cit"}}"#,
//!     r#"{"type":"content_block_delta","index":0,
//!         "delta":{"type":"input_json_delta","partial_json":"y\": \"Par"}}"#,
//!     r#"{"type":"content_block_delta","index":0,
//!         "delta":{"type":"input_json_delta","partial_json":"is\"}"}}"#,
//!     r#"{"type":"content_block_stop","index":0}"#,
//! ];
//!
//! let mut accumulator = MessageAccumulator::new();
//! for raw in events {
//!     let event: StreamEvent = serde_json::from_str(raw)?;
//!     accumulator.accumulate(&event)?;
//! }
//! let message = accumulator.finish()?;
//!
//! let ContentBlock::ToolUse(call) = &message.content[0] else {
//!     panic!("expected a tool call");
//! };
//! assert_eq!(call.input, serde_json::json!({"city": "Paris"}));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ## Agent layers (`ch04-03-agent-layers.md`)
//!
//! ```rust
//! use std::sync::Arc;
//!
//! use airsdk_claude::agent::{
//!     AgentError, CancelSignal, Options, PermissionContext, PermissionDecision, PermissionPolicy,
//! };
//! use async_trait::async_trait;
//!
//! struct ReadOnly;
//!
//! #[async_trait]
//! impl PermissionPolicy for ReadOnly {
//!     async fn can_use_tool(
//!         &self,
//!         tool: &str,
//!         _input: &serde_json::Value,
//!         _ctx: PermissionContext,
//!         cancel: CancelSignal,
//!     ) -> Result<PermissionDecision, AgentError> {
//!         if cancel.is_cancelled() {
//!             return Err(AgentError::Protocol {
//!                 detail: "request withdrawn".to_string(),
//!             });
//!         }
//!         Ok(match tool {
//!             "Read" | "Grep" => PermissionDecision::allow(),
//!             _ => PermissionDecision::deny("this session is read-only"),
//!         })
//!     }
//! }
//!
//! # #[tokio::main]
//! # async fn main() {
//! // Register it on Options, as a session would.
//! let options = Options::builder().permission_policy(Arc::new(ReadOnly)).build();
//! assert!(options.permission_policy.is_some());
//!
//! // Call it directly, as a unit test of your own policy would.
//! let decision = ReadOnly
//!     .can_use_tool(
//!         "Read",
//!         &serde_json::json!({}),
//!         PermissionContext::default(),
//!         CancelSignal::new(),
//!     )
//!     .await;
//! assert!(decision.is_ok());
//! # }
//! ```
//!
//! ## Your first completion (`01-first-completion.md`)
//!
//! ```rust
//! use airsdk_openrouter::prelude::*;
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! let client = Client::builder()?.api_key(api_key).build()?;
//! # Ok(())
//! # }
//! ```
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let req = ChatRequest::builder()
//!     .model(ModelId::custom("openai/gpt-4o-mini")?)
//!     .messages(vec![Message::user("Say hi in one word.")])
//!     .build();
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let req = ChatRequest::builder()
//! #     .model(ModelId::custom("openai/gpt-4o-mini")?)
//! #     .messages(vec![Message::user("Say hi in one word.")])
//! #     .build();
//! let completion = client.chat().send(req).await?;
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let req = ChatRequest::builder()
//! #     .model(ModelId::custom("openai/gpt-4o-mini")?)
//! #     .messages(vec![Message::user("Say hi in one word.")])
//! #     .build();
//! # let completion = client.chat().send(req).await?;
//! if let Some(choice) = completion.choices.first() {
//!     if let Some(text) = &choice.message.content {
//!         println!("{text}");
//!     }
//!     println!("finish_reason: {:?}", choice.finish_reason);
//! }
//! if let Some(usage) = &completion.usage {
//!     println!(
//!         "usage: prompt={} completion={} total={}",
//!         usage.prompt_tokens, usage.completion_tokens, usage.total_tokens
//!     );
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! use airsdk_openrouter::prelude::*;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//!     let client = Client::builder()?.api_key(api_key).build()?;
//!
//!     let req = ChatRequest::builder()
//!         .model(ModelId::custom("openai/gpt-4o-mini")?)
//!         .messages(vec![Message::user("Say hi in one word.")])
//!         .build();
//!
//!     let completion = client.chat().send(req).await?;
//!
//!     if let Some(choice) = completion.choices.first() {
//!         if let Some(text) = &choice.message.content {
//!             println!("{text}");
//!         }
//!         println!("finish_reason: {:?}", choice.finish_reason);
//!     }
//!     if let Some(usage) = &completion.usage {
//!         println!(
//!             "usage: prompt={} completion={} total={}",
//!             usage.prompt_tokens, usage.completion_tokens, usage.total_tokens
//!         );
//!     }
//!
//!     Ok(())
//! }
//! ```
//!
//! ## Streaming a response (`02-streaming-responses.md`)
//!
//! ```rust
//! use futures_util::StreamExt;
//! ```
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let req = ChatRequest::builder()
//!     .model(ModelId::custom("openai/gpt-4o-mini")?)
//!     .messages(vec![Message::user("Count from one to five.")])
//!     .build();
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let req = ChatRequest::builder()
//! #     .model(ModelId::custom("openai/gpt-4o-mini")?)
//! #     .messages(vec![Message::user("Count from one to five.")])
//! #     .build();
//! let mut stream = client.chat().stream(req).await?;
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # use futures_util::StreamExt;
//! # use std::io::Write as _;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let req = ChatRequest::builder()
//! #     .model(ModelId::custom("openai/gpt-4o-mini")?)
//! #     .messages(vec![Message::user("Count from one to five.")])
//! #     .build();
//! # let mut stream = client.chat().stream(req).await?;
//! while let Some(chunk) = stream.next().await {
//!     let chunk = chunk?;
//!     if let Some(choice) = chunk.choices.first() {
//!         if let Some(text) = &choice.delta.content {
//!             print!("{text}");
//!             std::io::stdout().flush()?;
//!         }
//!     }
//! }
//! println!();
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # use futures_util::StreamExt;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let req = ChatRequest::builder()
//! #     .model(ModelId::custom("openai/gpt-4o-mini")?)
//! #     .messages(vec![Message::user("Count from one to five.")])
//! #     .build();
//! # let mut stream = client.chat().stream(req).await?;
//! let mut total = None;
//! while let Some(chunk) = stream.next().await {
//!     let chunk = chunk?;
//!     if let Some(u) = chunk.usage {
//!         total = Some(u.total_tokens);
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! use std::io::Write;
//!
//! use futures_util::StreamExt;
//! use airsdk_openrouter::prelude::*;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//!     let client = Client::builder()?.api_key(api_key).build()?;
//!
//!     let req = ChatRequest::builder()
//!         .model(ModelId::custom("openai/gpt-4o-mini")?)
//!         .messages(vec![Message::user("Count from one to five.")])
//!         .build();
//!
//!     let mut stream = client.chat().stream(req).await?;
//!
//!     while let Some(chunk) = stream.next().await {
//!         let chunk = chunk?;
//!         if let Some(choice) = chunk.choices.first() {
//!             if let Some(text) = &choice.delta.content {
//!                 print!("{text}");
//!                 std::io::stdout().flush()?;
//!             }
//!         }
//!     }
//!     println!();
//!
//!     Ok(())
//! }
//! ```
//!
//! ## Configure the client (`configure-the-client.md`)
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! let client = Client::builder()?
//!     .api_key(api_key)
//!     .http_referer("https://myapp.example")
//!     .app_title("My App")
//!     .build()?;
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! use airsdk_openrouter::types::BaseUrl;
//!
//! let base = BaseUrl::parse("http://127.0.0.1:8080/api/v1/")?;
//! let client = Client::builder()?.api_key(api_key).base_url(base).build()?;
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! use std::time::Duration;
//! use airsdk_openrouter::Client;
//! use airsdk_openrouter::transport::ReqwestTransport;
//!
//! let http = reqwest::Client::builder()
//!     .timeout(Duration::from_secs(30))
//!     .user_agent("my-app/1.0")
//!     .build()?;
//!
//! let client = Client::builder_with_transport(ReqwestTransport::from_client(http))
//!     .api_key(api_key)
//!     .build()?;
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! use airsdk_openrouter::transport::ReqwestTransport;
//!
//! let transport = ReqwestTransport::try_new_with_user_agent("my-app/1.0")?;
//! let client = Client::builder_with_transport(transport).api_key(api_key).build()?;
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! use airsdk_openrouter::transport::HttpTransport;
//!
//! async fn ask<T: HttpTransport>(client: &Client<T>, q: &str) -> Result<String, Error> {
//!     todo!()
//! }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY").expect("set OPENROUTER_API_KEY")).expect("valid API key");
//! # let client = Client::builder().expect("build client").api_key(api_key).build().expect("built client");
//! # let req = ChatRequest::builder()
//! #     .model(ModelId::custom("openai/gpt-4o-mini").expect("valid model"))
//! #     .messages(vec![Message::user("hi")])
//! #     .build();
//! let worker = client.clone();
//! tokio::spawn(async move { worker.chat().send(req).await });
//! # }
//! ```
//!
//! ## Call tools (`call-tools.md`)
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use airsdk_openrouter::prelude::*;
//! use serde_json::json;
//!
//! let weather = Tool::function(FunctionDef {
//!     name: FunctionName::new("get_weather")?,
//!     description: Some("Get the current temperature for a city.".into()),
//!     parameters: Some(json!({
//!         "type": "object",
//!         "properties": { "city": { "type": "string" } },
//!         "required": ["city"]
//!     })),
//!     strict: None,
//! });
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let model = ModelId::custom("openai/gpt-4o-mini")?;
//! # let weather = Tool::function(FunctionDef {
//! #     name: FunctionName::new("get_weather")?,
//! #     description: Some("Get the current temperature for a city.".into()),
//! #     parameters: Some(serde_json::json!({
//! #         "type": "object",
//! #         "properties": { "city": { "type": "string" } },
//! #         "required": ["city"]
//! #     })),
//! #     strict: None,
//! # });
//! let first = ChatRequest::builder()
//!     .model(model.clone())
//!     .messages(vec![Message::user("What is the weather in Paris?")])
//!     .tools(vec![weather.clone()])
//!     .tool_choice(ToolChoice::Auto)
//!     .build();
//!
//! let completion = client.chat().send(first).await?;
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let model = ModelId::custom("openai/gpt-4o-mini")?;
//! # let weather = Tool::function(FunctionDef {
//! #     name: FunctionName::new("get_weather")?,
//! #     description: Some("Get the current temperature for a city.".into()),
//! #     parameters: Some(serde_json::json!({
//! #         "type": "object",
//! #         "properties": { "city": { "type": "string" } },
//! #         "required": ["city"]
//! #     })),
//! #     strict: None,
//! # });
//! # let first = ChatRequest::builder()
//! #     .model(model.clone())
//! #     .messages(vec![Message::user("What is the weather in Paris?")])
//! #     .tools(vec![weather.clone()])
//! #     .tool_choice(ToolChoice::Auto)
//! #     .build();
//! # let completion = client.chat().send(first).await?;
//! let choice = completion.choices.first().ok_or("no choice returned")?;
//! let calls = choice
//!     .message
//!     .tool_calls
//!     .as_ref()
//!     .ok_or("model did not request a tool call")?;
//! let call = calls.first().ok_or("empty tool_calls")?;
//!
//! println!("model called: {}({})", call.function.name, call.function.arguments);
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let model = ModelId::custom("openai/gpt-4o-mini")?;
//! # let weather = Tool::function(FunctionDef {
//! #     name: FunctionName::new("get_weather")?,
//! #     description: Some("Get the current temperature for a city.".into()),
//! #     parameters: Some(serde_json::json!({
//! #         "type": "object",
//! #         "properties": { "city": { "type": "string" } },
//! #         "required": ["city"]
//! #     })),
//! #     strict: None,
//! # });
//! # let first = ChatRequest::builder()
//! #     .model(model.clone())
//! #     .messages(vec![Message::user("What is the weather in Paris?")])
//! #     .tools(vec![weather.clone()])
//! #     .tool_choice(ToolChoice::Auto)
//! #     .build();
//! # let completion = client.chat().send(first).await?;
//! # let choice = completion.choices.first().ok_or("no choice returned")?;
//! # let calls = choice.message.tool_calls.as_ref().ok_or("model did not request a tool call")?;
//! # let call = calls.first().ok_or("empty tool_calls")?;
//! #[derive(serde::Deserialize)]
//! struct WeatherArgs { city: String }
//!
//! let args: WeatherArgs = serde_json::from_str(&call.function.arguments)?;
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let model = ModelId::custom("openai/gpt-4o-mini")?;
//! # let weather = Tool::function(FunctionDef {
//! #     name: FunctionName::new("get_weather")?,
//! #     description: Some("Get the current temperature for a city.".into()),
//! #     parameters: Some(serde_json::json!({
//! #         "type": "object",
//! #         "properties": { "city": { "type": "string" } },
//! #         "required": ["city"]
//! #     })),
//! #     strict: None,
//! # });
//! # let completion = client.chat().send(ChatRequest::builder()
//! #     .model(model.clone())
//! #     .messages(vec![Message::user("What is the weather in Paris?")])
//! #     .tools(vec![weather.clone()])
//! #     .tool_choice(ToolChoice::Auto)
//! #     .build()).await?;
//! # let choice = completion.choices.first().ok_or("no choice returned")?;
//! # let calls = choice.message.tool_calls.as_ref().ok_or("model did not request a tool call")?;
//! # let call = calls.first().ok_or("empty tool_calls")?;
//! let call_id = ToolCallId::new(call.id.as_str())?;
//!
//! let second = ChatRequest::builder()
//!     .model(model)
//!     .messages(vec![
//!         Message::user("What is the weather in Paris?"),
//!         Message::assistant_tool_calls(calls.clone()),
//!         Message::tool_result(call_id, "18 degrees Celsius, clear skies."),
//!     ])
//!     .tools(vec![weather])
//!     .build();
//!
//! let final_completion = client.chat().send(second).await?;
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let model = ModelId::custom("openai/gpt-4o-mini")?;
//! # let weather = Tool::function(FunctionDef {
//! #     name: FunctionName::new("get_weather")?,
//! #     description: Some("Get the current temperature for a city.".into()),
//! #     parameters: Some(serde_json::json!({
//! #         "type": "object",
//! #         "properties": { "city": { "type": "string" } },
//! #         "required": ["city"]
//! #     })),
//! #     strict: None,
//! # });
//! # let second = ChatRequest::builder()
//! #     .model(model)
//! #     .messages(vec![
//! #         Message::user("What is the weather in Paris?"),
//! #         Message::assistant_tool_calls(vec![]),
//! #         Message::tool_result(ToolCallId::new("call_1")?, "18 degrees Celsius, clear skies."),
//! #     ])
//! #     .tools(vec![weather])
//! #     .build();
//! # let final_completion = client.chat().send(second).await?;
//! if let Some(text) = final_completion
//!     .choices
//!     .first()
//!     .and_then(|c| c.message.content.as_deref())
//! {
//!     println!("final: {text}");
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let question = "What is the weather in Paris?";
//! # let calls: Vec<ToolCall> = Vec::new();
//! # fn dispatch(_: &str, _: &str) -> Result<String, Box<dyn std::error::Error>> { Ok(String::new()) }
//! let mut messages = vec![
//!     Message::user(question),
//!     Message::assistant_tool_calls(calls.clone()),
//! ];
//! for call in calls {
//!     let output = dispatch(&call.function.name, &call.function.arguments)?;
//!     messages.push(Message::tool_result(ToolCallId::new(call.id.as_str())?, output));
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ## Request structured outputs (`request-structured-outputs.md`)
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use airsdk_openrouter::prelude::*;
//!
//! let req = ChatRequest::builder()
//!     .model(ModelId::custom("openai/gpt-4o-mini")?)
//!     .messages(vec![Message::user("List three colours as a JSON array under key `colours`.")])
//!     .response_format(ResponseFormat::JsonObject)
//!     .build();
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use airsdk_openrouter::prelude::*;
//! use serde_json::json;
//!
//! let schema = json!({
//!     "type": "object",
//!     "properties": {
//!         "city": { "type": "string" },
//!         "temperature_c": { "type": "number" }
//!     },
//!     "required": ["city", "temperature_c"]
//! });
//!
//! let mut cfg = JsonSchemaConfig::new(SchemaName::new("weather")?, schema);
//! cfg.strict = Some(SchemaStrictness::Strict);
//!
//! let req = ChatRequest::builder()
//!     .model(ModelId::custom("openai/gpt-4o-mini")?)
//!     .messages(vec![Message::user("What is the weather in Paris?")])
//!     .response_format(ResponseFormat::JsonSchema(cfg))
//!     .build();
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let schema = serde_json::json!({
//! #     "type": "object",
//! #     "properties": {
//! #         "city": { "type": "string" },
//! #         "temperature_c": { "type": "number" }
//! #     },
//! #     "required": ["city", "temperature_c"]
//! # });
//! # let mut cfg = JsonSchemaConfig::new(SchemaName::new("weather")?, schema);
//! # cfg.strict = Some(SchemaStrictness::Strict);
//! # let req = ChatRequest::builder()
//! #     .model(ModelId::custom("openai/gpt-4o-mini")?)
//! #     .messages(vec![Message::user("What is the weather in Paris?")])
//! #     .response_format(ResponseFormat::JsonSchema(cfg))
//! #     .build();
//! #[derive(serde::Deserialize)]
//! struct Weather { city: String, temperature_c: f64 }
//!
//! let completion = client.chat().send(req).await?;
//! let raw = completion.choices.first()
//!     .and_then(|c| c.message.content.as_deref())
//!     .ok_or("no content returned")?;
//! let weather: Weather = serde_json::from_str(raw)?;
//! # Ok(())
//! # }
//! ```
//!
//! ## Steer provider routing (`steer-provider-routing.md`)
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use airsdk_openrouter::prelude::*;
//!
//! let prefs = ProviderPreferences::builder()
//!     .sort(ProviderSort::Price)
//!     .allow_fallbacks(FallbackPolicy::Deny)
//!     .build();
//!
//! let req = ChatRequest::builder()
//!     .model(ModelId::custom("openai/gpt-4o-mini")?)
//!     .messages(vec![Message::user("hi")])
//!     .provider(prefs)
//!     .build();
//! # Ok(())
//! # }
//! ```
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use airsdk_openrouter::types::ProviderSlug;
//!
//! let prefs = ProviderPreferences::builder()
//!     .order(vec![ProviderSlug::new("anthropic")?, ProviderSlug::new("openai")?])
//!     .ignore(vec![ProviderSlug::new("some-provider")?])
//!     .build();
//! # Ok(())
//! # }
//! ```
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let prefs = ProviderPreferences::builder()
//!     .allow_fallbacks(FallbackPolicy::Deny)
//!     .build();
//! # Ok(())
//! # }
//! ```
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let prefs = ProviderPreferences::builder().sort(ProviderSort::Latency).build();
//! # Ok(())
//! # }
//! ```
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use airsdk_openrouter::types::Price;
//!
//! let mut mp = MaxPrice::new();
//! mp.prompt = Some(Price::new(1.0)?);
//! mp.completion = Some(Price::new(3.0)?);
//!
//! let prefs = ProviderPreferences::builder().max_price(mp).build();
//! # Ok(())
//! # }
//! ```
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let prefs = ProviderPreferences::builder()
//!     .preferred_min_throughput(ThroughputFloor::new(50.0)?)   // tokens/second
//!     .preferred_max_latency(LatencyCeiling::new(2.0)?)        // seconds to first token
//!     .build();
//! # Ok(())
//! # }
//! ```
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let prefs = ProviderPreferences::builder()
//!     .data_collection(DataCollection::Deny)
//!     .zdr(ZeroDataRetention::Enabled)
//!     .build();
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let prefs = ProviderPreferences::builder()
//!     .require_parameters(ParameterRequirement::Required)
//!     .build();
//! # Ok(())
//! # }
//! ```
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let prefs = ProviderPreferences::builder()
//!     .quantizations(vec![Quantization::Fp16, Quantization::Bf16])
//!     .build();
//! # Ok(())
//! # }
//! ```
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let req = ChatRequest::builder()
//!     .model(ModelId::custom("openai/gpt-4o")?)
//!     .models(vec![
//!         ModelId::custom("anthropic/claude-3-haiku")?,
//!         ModelId::custom("openai/gpt-4o-mini")?,
//!     ])
//!     .messages(vec![Message::user("hi")])
//!     .build();
//! # Ok(())
//! # }
//! ```
//!
//! ## Cache requests (`cache-requests.md`)
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # use airsdk_openrouter::chat::ContentPart;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let long_instructions = String::from("placeholder");
//! use airsdk_openrouter::prelude::*;
//! use airsdk_openrouter::chat::ContentPart;
//!
//! let long_instructions = std::fs::read_to_string("system_prompt.txt")?;
//!
//! let system = Message::system(vec![
//!     ContentPart::text_cached(long_instructions, CacheControl::ephemeral()),
//! ]);
//!
//! let req = ChatRequest::builder()
//!     .model(ModelId::custom("anthropic/claude-sonnet-4-5")?)
//!     .messages(vec![system, Message::user("First question.")])
//!     .build();
//! # Ok(())
//! # }
//! ```
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! CacheControl::ephemeral()                       // {"type":"ephemeral"} — provider default
//! # ;
//! CacheControl::with_ttl(CacheTtl::FiveMinutes)   // {"type":"ephemeral","ttl":"5m"}
//! # ;
//! CacheControl::with_ttl(CacheTtl::OneHour)       // {"type":"ephemeral","ttl":"1h"}
//! # ;
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let model = ModelId::custom("openai/gpt-4o-mini")?;
//! # let messages = vec![Message::user("hi")];
//! let req = ChatRequest::builder()
//!     .model(model)
//!     .messages(messages)
//!     .cache_control(CacheControl::with_ttl(CacheTtl::OneHour))
//!     .build();
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let model = ModelId::custom("openai/gpt-4o-mini")?;
//! # let messages = vec![Message::user("hi")];
//! # let req = ChatRequest::builder()
//! #     .model(model)
//! #     .messages(messages)
//! #     .cache_control(CacheControl::with_ttl(CacheTtl::OneHour))
//! #     .build();
//! # let completion = client.chat().send(req).await?;
//! if let Some(d) = completion.usage.as_ref().and_then(|u| u.prompt_tokens_details) {
//!     println!("cache reads:  {:?}", d.cached_tokens);
//!     println!("cache writes: {:?}", d.cache_write_tokens);
//! }
//! if let Some(discount) = completion.usage.as_ref().and_then(|u| u.cache_discount) {
//!     // negative on the write that established the entry, positive on reads
//!     println!("cache discount: {discount}");
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let req = ChatRequest::builder()
//! #     .model(ModelId::custom("openai/gpt-4o-mini")?)
//! #     .messages(vec![Message::user("hi")])
//! #     .build();
//! let cached = client
//!     .chat()
//!     .send_cached(req, ResponseCache::enabled())
//!     .await?;
//!
//! println!("status={:?} age={:?}s ttl={:?}s", cached.status, cached.age_secs, cached.ttl_secs);
//!
//! let completion = cached.value;   // the ChatCompletion itself
//! # Ok(())
//! # }
//! ```
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let control = ResponseCache::enabled()
//!     .ttl_secs(600)?     // 1..=86400, rejected outside that range
//!     .clear();           // force-refresh: discard any existing entry
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # use futures_util::StreamExt;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let req = ChatRequest::builder()
//! #     .model(ModelId::custom("openai/gpt-4o-mini")?)
//! #     .messages(vec![Message::user("hi")])
//! #     .build();
//! let mut cached = client
//!     .chat()
//!     .stream_cached(req, ResponseCache::enabled())
//!     .await?;
//!
//! println!("cache: {:?}", cached.status);          // known before any token arrives
//! while let Some(chunk) = cached.value.next().await { /* ... */ }
//! # Ok(())
//! # }
//! ```
//!
//! ## Handle errors (`handle-errors.md`)
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let req = ChatRequest::builder()
//! #     .model(ModelId::custom("openai/gpt-4o-mini")?)
//! #     .messages(vec![Message::user("hi")])
//! #     .build();
//! use airsdk_openrouter::error::Error;
//!
//! match client.chat().send(req).await {
//!     Ok(completion) => { /* ... */ }
//!
//!     Err(Error::RateLimit { retry_after }) => {
//!         // 429. retry_after is Some only when the server sent Retry-After.
//!     }
//!     Err(Error::Moderation { reasons, provider_name, .. }) => {
//!         // 403 with moderation metadata. Your input was flagged — do not retry.
//!         eprintln!("blocked by {provider_name}: {reasons:?}");
//!     }
//!     Err(Error::Provider { provider_name, raw }) => {
//!         // Upstream provider error passed through. `raw` is the provider's payload.
//!         eprintln!("{provider_name} said: {raw}");
//!     }
//!     Err(Error::Api { status, code, message, .. }) => {
//!         // Any other non-2xx with a decodable error envelope.
//!         eprintln!("api {status}/{code}: {message}");
//!     }
//!     Err(Error::UndecodableApiError { status, detail }) => {
//!         // Non-2xx whose body was not a recognised envelope — a proxy or an
//!         // HTML error page, usually. `detail` is the raw body text.
//!     }
//!     Err(Error::Transport(e)) => {
//!         // Network, TLS, timeout, or body-framing failure.
//!     }
//!     Err(Error::Stream(msg)) => {
//!         // SSE framing failure or a mid-stream error event.
//!     }
//!     Err(Error::Serde { context, source }) => {
//!         // The SDK could not encode the request or decode the response.
//!         // `context` names the type: "ChatRequest", "ChatCompletion", "StreamChunk", …
//!     }
//!     Err(Error::InvalidRequest(msg)) => {
//!         // Rejected before the network: bad URL join, unbuildable HTTP request.
//!     }
//!     Err(Error::Build(e)) => { /* client construction failed */ }
//! #     _ => {}
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! use std::time::Duration;
//!
//! async fn send_with_retry<T: airsdk_openrouter::transport::HttpTransport>(
//!     client: &airsdk_openrouter::Client<T>,
//!     req: airsdk_openrouter::ChatRequest,
//!     max_attempts: u32,
//! ) -> Result<airsdk_openrouter::ChatCompletion, Error> {
//!     let mut backoff = Duration::from_millis(500);
//!
//!     for attempt in 1..=max_attempts {
//!         match client.chat().send(req.clone()).await {
//!             Ok(c) => return Ok(c),
//!             Err(e) if e.is_retryable() && attempt < max_attempts => {
//!                 let delay = e.retry_after().unwrap_or(backoff);
//!                 tokio::time::sleep(delay).await;
//!                 backoff *= 2;
//!             }
//!             Err(e) => return Err(e),
//!         }
//!     }
//!     unreachable!("loop returns on the final attempt")
//! }
//! ```
//!
//! ## Browse the model catalog (`browse-the-model-catalog.md`)
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! use airsdk_openrouter::prelude::*;
//!
//! let models = client.models().list().await?;
//! println!("catalog has {} models", models.len());
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let models = client.models().list().await?;
//! for m in &models {
//!     println!(
//!         "{:<40} {:>8} ctx   prompt {}/tok",
//!         m.id.as_str(),
//!         m.context_length,
//!         m.pricing.prompt.as_str(),
//!     );
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let models = client.models().list().await?;
//! let p = &models[0].pricing;
//! p.prompt.as_str();   // "0.0000003" — exactly what the server sent
//! p.prompt.to_f64();   // 3e-7 — convenient, lossy
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let models = client.models().list().await?;
//! let cacheable: Vec<_> = models
//!     .iter()
//!     .filter(|m| m.pricing.input_cache_read.is_some())
//!     .map(|m| m.id.as_str())
//!     .collect();
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let models = client.models().list().await?;
//! let long_context: Vec<_> = models
//!     .iter()
//!     .filter(|m| m.context_length >= 200_000)
//!     .collect();
//! # Ok(())
//! # }
//! ```
//!
//! ## Test with a mock transport (`test-with-a-mock-transport.md`)
//!
//! ```rust,no_run
//! use bytes::Bytes;
//! use futures_core::Stream;
//! use http::{Request, Response, StatusCode};
//! use std::pin::Pin;
//! use std::task::{Context, Poll};
//!
//! use airsdk_openrouter::transport::{BodyStream, Transport, TransportError};
//!
//! /// Replays one canned response, whatever the request.
//! struct CannedTransport {
//!     status: StatusCode,
//!     body: &'static [u8],
//! }
//!
//! /// A BodyStream that yields its payload once, then ends.
//! fn body_from(payload: &'static [u8]) -> BodyStream {
//!     struct Once(Option<Bytes>);
//!     impl Stream for Once {
//!         type Item = Result<Bytes, TransportError>;
//!         fn poll_next(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
//!             Poll::Ready(self.0.take().map(Ok))
//!         }
//!     }
//!     Box::pin(Once(Some(Bytes::from_static(payload))))
//! }
//!
//! #[async_trait::async_trait]
//! impl Transport for CannedTransport {
//!     type Request = Request<Bytes>;
//!     type Response = Response<BodyStream>;
//!     type Error = TransportError;
//!
//!     async fn send(&self, _req: Request<Bytes>) -> Result<Response<BodyStream>, TransportError> {
//!         let mut resp = Response::new(body_from(self.body));
//!         *resp.status_mut() = self.status;
//!         Ok(resp)
//!     }
//! }
//! ```
//!
//! ```rust,no_run
//! # use bytes::Bytes;
//! # use http::{Request, Response};
//! # use airsdk_openrouter::transport::{BodyStream, Transport, TransportError};
//! # struct CannedTransport {
//! #     status: http::StatusCode,
//! #     body: &'static [u8],
//! # }
//! # fn body_from(payload: &'static [u8]) -> BodyStream {
//! #     struct Once(Option<Bytes>);
//! #     impl futures_core::Stream for Once {
//! #         type Item = Result<Bytes, TransportError>;
//! #         fn poll_next(mut self: std::pin::Pin<&mut Self>, _cx: &mut std::task::Context<'_>) -> std::task::Poll<Option<Self::Item>> {
//! #             std::task::Poll::Ready(self.0.take().map(Ok))
//! #         }
//! #     }
//! #     Box::pin(Once(Some(Bytes::from_static(payload))))
//! # }
//! #[async_trait::async_trait]
//! impl Transport for CannedTransport {
//!     type Request = Request<Bytes>;
//!     type Response = Response<BodyStream>;
//!     type Error = TransportError;
//!
//!     async fn send(&self, req: Request<Bytes>) -> Result<Response<BodyStream>, TransportError> {
//!         assert_eq!(req.method(), http::Method::POST);
//!         assert!(req.uri().to_string().ends_with("/chat/completions"));
//!
//!         let auth = req.headers().get("authorization").unwrap().to_str().unwrap();
//!         assert!(auth.starts_with("Bearer "));
//!
//!         let sent: serde_json::Value = serde_json::from_slice(req.body()).unwrap();
//!         assert_eq!(sent["model"], "openai/gpt-4o");
//!         assert!(sent.get("stream").is_none(), "non-streaming send must omit the flag");
//!
//!         let mut resp = Response::new(body_from(self.body));
//!         *resp.status_mut() = self.status;
//!         Ok(resp)
//!     }
//! }
//! ```
//!
//! ```rust,no_run
//! # use bytes::Bytes;
//! # use http::{Request, Response, StatusCode};
//! # use futures_core::Stream;
//! # use std::pin::Pin;
//! # use std::task::{Context, Poll};
//! # use airsdk_openrouter::transport::{BodyStream, Transport, TransportError};
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # struct CannedTransport {
//! #     status: StatusCode,
//! #     body: &'static [u8],
//! # }
//! # fn body_from(payload: &'static [u8]) -> BodyStream {
//! #     struct Once(Option<Bytes>);
//! #     impl Stream for Once {
//! #         type Item = Result<Bytes, TransportError>;
//! #         fn poll_next(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
//! #             Poll::Ready(self.0.take().map(Ok))
//! #         }
//! #     }
//! #     Box::pin(Once(Some(Bytes::from_static(payload))))
//! # }
//! # #[async_trait::async_trait]
//! # impl Transport for CannedTransport {
//! #     type Request = Request<Bytes>;
//! #     type Response = Response<BodyStream>;
//! #     type Error = TransportError;
//! #     async fn send(&self, _req: Request<Bytes>) -> Result<Response<BodyStream>, TransportError> {
//! #         let mut resp = Response::new(body_from(self.body));
//! #         *resp.status_mut() = self.status;
//! #         Ok(resp)
//! #     }
//! # }
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let transport = CannedTransport { status: StatusCode::OK, body: b"{}" };
//! # let client = Client::builder_with_transport(transport).api_key(api_key).build()?;
//! # let req = ChatRequest::builder()
//! #     .model(ModelId::custom("openai/gpt-4o")?)
//! #     .messages(vec![Message::user("2+2?")])
//! #     .build();
//! let transport = CannedTransport {
//!     status: StatusCode::TOO_MANY_REQUESTS,
//!     body: br#"{"error":{"code":429,"message":"slow down"}}"#,
//! };
//! // ...
//! let err = client.chat().send(req).await.unwrap_err();
//! assert!(matches!(err, Error::RateLimit { .. }));
//! # Ok(())
//! # }
//! ```
//!
//! ```rust
//! const SSE: &[u8] = concat!(
//!     "data: {\"id\":\"g\",\"object\":\"chat.completion.chunk\",\"created\":1,",
//!     "\"model\":\"x/y\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"Hel\"}}]}\n\n",
//!     "data: {\"id\":\"g\",\"object\":\"chat.completion.chunk\",\"created\":1,",
//!     "\"model\":\"x/y\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"lo\"}}]}\n\n",
//!     "data: [DONE]\n\n",
//! ).as_bytes();
//! ```
//!
//! ```rust,no_run
//! # use bytes::Bytes;
//! # use futures_core::Stream;
//! # use http::Response;
//! # use std::pin::Pin;
//! # use std::task::{Context, Poll};
//! # use airsdk_openrouter::transport::{BodyStream, TransportError};
//! # fn body_from(payload: &'static [u8]) -> BodyStream {
//! #     struct Once(Option<Bytes>);
//! #     impl Stream for Once {
//! #         type Item = Result<Bytes, TransportError>;
//! #         fn poll_next(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
//! #             Poll::Ready(self.0.take().map(Ok))
//! #         }
//! #     }
//! #     Box::pin(Once(Some(Bytes::from_static(payload))))
//! # }
//! # let mut resp: Response<BodyStream> = Response::new(body_from(b"{}"));
//! resp.headers_mut().insert("x-openrouter-cache-status", "HIT".parse().unwrap());
//! resp.headers_mut().insert("x-openrouter-cache-age", "12".parse().unwrap());
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let req = ChatRequest::builder()
//! #     .model(ModelId::custom("openai/gpt-4o-mini")?)
//! #     .messages(vec![Message::user("hi")])
//! #     .build();
//! let out = client.chat().send_cached(req, ResponseCache::enabled()).await.unwrap();
//! assert_eq!(out.status, CacheStatus::Hit);
//! assert_eq!(out.age_secs, Some(12));
//! # Ok(())
//! # }
//! ```
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! use airsdk_openrouter::transport::HttpTransport;
//!
//! async fn summarise<T: HttpTransport>(client: &Client<T>, text: &str) -> Result<String, Error> {
//!     todo!()
//! }
//! ```
//!
//! ## Client and configuration (`client-and-config.md`)
//!
//! ```rust,no_run
//! # use airsdk_openrouter::types::ApiKey;
//! pub enum Auth { Bearer(ApiKey) }
//! ```
//!
//! ## Chat requests (`chat-requests.md`)
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! ChatRequest::builder()
//!     .model(ModelId::custom("openai/gpt-4o")?)
//!     .messages(vec![Message::user("hi")])
//!     .build()
//! # ;
//! # Ok(())
//! # }
//! ```
//!
//! ## Chat responses (`chat-responses.md`)
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! pub struct ToolCall {
//!     pub id: ToolCallId,
//!     pub r#type: ToolType,       // always Function
//!     pub function: FunctionCall,
//! }
//!
//! pub struct FunctionCall {
//!     pub name: String,           // plain String, not FunctionName
//!     pub arguments: String,      // raw JSON string, NOT a parsed object
//! }
//! ```
//!
//! ## Streaming (`streaming.md`)
//!
//! ```rust,no_run
//! # use airsdk_openrouter::prelude::*;
//! # use futures_util::StreamExt;
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let api_key = ApiKey::new(std::env::var("OPENROUTER_API_KEY")?)?;
//! # let client = Client::builder()?.api_key(api_key).build()?;
//! # let req = ChatRequest::builder()
//! #     .model(ModelId::custom("openai/gpt-4o-mini")?)
//! #     .messages(vec![Message::user("hi")])
//! #     .build();
//! use futures_util::StreamExt;
//!
//! let mut text = String::new();
//! let mut finish = None;
//! let mut usage = None;
//!
//! let mut stream = client.chat().stream(req).await?;
//! while let Some(item) = stream.next().await {
//!     let chunk = item?;                       // terminal on Err — do not swallow
//!     if let Some(c) = chunk.choices.first() {
//!         if let Some(frag) = &c.delta.content {
//!             text.push_str(frag);
//!         }
//!         if c.finish_reason.is_some() {
//!             finish = c.finish_reason;
//!         }
//!     }
//!     if chunk.usage.is_some() {
//!         usage = chunk.usage;
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! ## Caching (`caching.md`)
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! pub struct CacheControl {
//!     pub kind: CacheKind,          // serialised under the key "type"
//!     pub ttl: Option<CacheTtl>,    // omitted when None
//! }
//! ```
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! pub struct Cached<T> {
//!     pub value: T,
//!     pub status: CacheStatus,
//!     pub age_secs: Option<u32>,
//!     pub ttl_secs: Option<u32>,
//! }
//! ```
//!
//! ## Tools and structured outputs (`tools-and-structured-outputs.md`)
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! pub struct Tool {
//!     pub r#type: ToolType,
//!     pub function: FunctionDef,
//! }
//! ```
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! pub struct JsonSchemaConfig {
//!     pub name: SchemaName,
//!     pub strict: Option<SchemaStrictness>,
//!     pub schema: serde_json::Value,
//! }
//! ```
//!
//! ## Models catalog (`models-catalog.md`)
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! pub struct Model {
//!     pub id: ModelId,
//!     pub name: String,
//!     pub context_length: u64,
//!     pub pricing: Pricing,
//! }
//! ```
//!
//! ```rust
//! # use airsdk_openrouter::prelude::*;
//! pub struct Pricing {
//!     pub prompt: PricePerToken,
//!     pub completion: PricePerToken,
//!     pub input_cache_read: Option<PricePerToken>,
//!     pub input_cache_write: Option<PricePerToken>,
//!     pub image: Option<PricePerToken>,
//!     pub web_search: Option<PricePerToken>,
//!     pub internal_reasoning: Option<PricePerToken>,
//!     pub audio: Option<PricePerToken>,
//! }
//! ```
//!
//! ## Errors (`errors.md`)
//!
//! ```rust
//! pub enum Error { /* #[non_exhaustive] */ }
//! ```
//!
//! ## Type-state builders (`type-state-builders.md`)
//!
//! ```rust,no_run
//! mod sealed { pub trait Sealed {} }
//! pub trait BuilderApiKeyState: sealed::Sealed {}
//! ```
//!
//! ```rust,no_run
//! # use std::{marker::PhantomData, time::Duration};
//! # use airsdk_openrouter::prelude::*;
//! # use airsdk_openrouter::types::BaseUrl;
//! struct ClientBuilderFields {
//!     api_key: Option<ApiKey>,
//!     http_referer: Option<String>,
//!     app_title: Option<String>,
//!     timeout: Option<Duration>,
//!     base_url: Option<BaseUrl>,
//! }
//!
//! pub struct ClientBuilder<Key, T> {
//!     fields: ClientBuilderFields,   // ← moved whole across the transition
//!     transport: T,
//!     _key: PhantomData<Key>,
//! }
//! ```
//!
//! ## Validated domain types (`validated-domain-types.md`)
//!
//! ```rust
//! # use airsdk_openrouter::types::{InvalidBaseUrl, InvalidFunctionName, InvalidStopSequences};
//! InvalidStopSequences::TooMany(5)     // "stop sequences must not exceed 4 (got 5)"
//! # ;
//! InvalidBaseUrl::UnsupportedScheme("ftp".into())
//! # ;
//! InvalidFunctionName::InvalidChar
//! # ;
//! ```
