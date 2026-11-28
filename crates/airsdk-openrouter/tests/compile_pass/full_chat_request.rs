use airsdk_openrouter::chat::{ChatRequest, Message};
use airsdk_openrouter::types::ModelId;

fn main() {
    let _ = ChatRequest::builder()
        .model(ModelId::custom("openai/gpt-4o").unwrap())
        .messages(vec![Message::user("hi")])
        .build();
}
