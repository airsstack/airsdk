//! Canned-transport happy-path test for the `OpenRouter` book.
//!
//! Moved out of `book/src/openrouter/how-to/test-with-a-mock-transport.md`:
//! a doctest harness never name-checks nor runs `#[tokio::test]` bodies, so the
//! snippet looked green in the chapter while proving nothing. Here it compiles
//! and runs for real against the ten-line fake from that same chapter.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use bytes::Bytes;
use futures_core::Stream;
use http::{Request, Response, StatusCode};
use std::pin::Pin;
use std::task::{Context, Poll};

use airsdk_openrouter::prelude::*;
use airsdk_openrouter::transport::{BodyStream, Transport, TransportError};

/// Replays one canned response, whatever the request.
struct CannedTransport {
    status: StatusCode,
    body: &'static [u8],
}

/// A `BodyStream` that yields its payload once, then ends.
fn body_from(payload: &'static [u8]) -> BodyStream {
    struct Once(Option<Bytes>);
    impl Stream for Once {
        type Item = Result<Bytes, TransportError>;
        fn poll_next(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
            Poll::Ready(self.0.take().map(Ok))
        }
    }
    Box::pin(Once(Some(Bytes::from_static(payload))))
}

#[async_trait::async_trait]
impl Transport for CannedTransport {
    type Request = Request<Bytes>;
    type Response = Response<BodyStream>;
    type Error = TransportError;

    async fn send(&self, _req: Request<Bytes>) -> Result<Response<BodyStream>, TransportError> {
        let mut resp = Response::new(body_from(self.body));
        *resp.status_mut() = self.status;
        Ok(resp)
    }
}

const HAPPY: &[u8] = br#"{"id":"gen-1","object":"chat.completion","created":1,
    "model":"openai/gpt-4o","choices":[{"index":0,
    "message":{"role":"assistant","content":"4"},"finish_reason":"stop"}],
    "usage":{"prompt_tokens":5,"completion_tokens":1,"total_tokens":6}}"#;

#[tokio::test]
async fn decodes_a_completion() {
    let transport = CannedTransport {
        status: StatusCode::OK,
        body: HAPPY,
    };
    let client = Client::builder_with_transport(transport)
        .api_key(ApiKey::new("[REDACTED]").unwrap())
        .build()
        .unwrap();

    let req = ChatRequest::builder()
        .model(ModelId::custom("openai/gpt-4o").unwrap())
        .messages(vec![Message::user("2+2?")])
        .build();

    let completion = client.chat().send(req).await.unwrap();
    assert_eq!(completion.choices[0].message.content.as_deref(), Some("4"));
    assert_eq!(completion.usage.unwrap().total_tokens, 6);
}
