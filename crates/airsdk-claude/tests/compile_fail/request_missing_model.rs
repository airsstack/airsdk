fn main() {
    let _req = airsdk_claude::messages::MessageRequest::builder()
        .max_tokens(airsdk_claude::types::MaxTokens::new(1))
        .build();
}
