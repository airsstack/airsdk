fn main() {
    let _req = airsdk_claude::messages::MessageRequest::builder()
        .model(airsdk_claude::types::ModelId::claude_sonnet_4_5())
        .build();
}
