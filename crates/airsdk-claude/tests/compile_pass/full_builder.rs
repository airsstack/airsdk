fn main() -> Result<(), airsdk_claude::error::BuildError> {
    let key = airsdk_claude::types::ApiKey::new("sk-test-key").unwrap();
    let _client = airsdk_claude::Client::builder()?
        .api_key(key)
        .build()?;
    Ok(())
}
