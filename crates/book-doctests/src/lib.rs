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
