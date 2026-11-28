use airsdk_openrouter::chat::ChatRequest;
use airsdk_openrouter::types::ModelId;

fn main() {
    // model set, messages missing — build() must not exist.
    let _ = ChatRequest::builder()
        .model(ModelId::custom("openai/gpt-4o").unwrap())
        .build();
}
