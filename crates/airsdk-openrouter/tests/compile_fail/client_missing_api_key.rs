//! `build()` must be uncallable until `api_key` transitions Missing -> Present.
fn main() {
    let transport = airsdk_openrouter::transport::ReqwestTransport::try_new()
        .expect("transport builds");
    // No `.api_key(...)` call: the builder is still `ClientBuilder<Missing, _>`,
    // which has no `build` method. This must fail to compile.
    let _client = airsdk_openrouter::Client::builder_with_transport(transport).build();
}
