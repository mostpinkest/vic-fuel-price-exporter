use core::fmt::Display;

use http_body_util::{BodyExt as _, Full};
use hyper::body::Bytes;
use hyper::{Response, StatusCode, header};

use crate::server::ResponseBody;

fn full<T>(chunk: T) -> http_body_util::Full<Bytes>
where
    T: Into<Bytes>,
{
    Full::new(chunk.into())
}

pub fn ratelimit_with_message<T>(message: T, retry_after: u32) -> Response<ResponseBody>
where
    T: Into<Bytes> + Display,
{
    eprintln!("Ratelimited. Try again in 60 seconds. Details: {message}");

    #[expect(
        clippy::expect_used,
        reason = "Constant status and string body should not error"
    )]
    Response::builder()
        .status(StatusCode::TOO_MANY_REQUESTS)
        .header(header::RETRY_AFTER, retry_after)
        .body(full(message).boxed())
        .expect("Constant status and string body should not error")
}

pub fn status_with_message<T>(status: StatusCode, message: T) -> Response<ResponseBody>
where
    T: Into<Bytes> + Display,
{
    if status != StatusCode::OK {
        eprintln!("{message}");
    }

    #[expect(
        clippy::expect_used,
        reason = "Constant status and string body should not error"
    )]
    Response::builder()
        .status(status)
        .body(full(message).boxed())
        .expect("Constant status and string body should not error")
}

pub fn status(status: StatusCode) -> Response<ResponseBody> {
    status_with_message(status, status.canonical_reason().unwrap_or_default())
}

pub fn upstream_unavailable(url: &str, err: &str) -> Response<ResponseBody> {
    let message = format!("Unable to connect to {url}: {err}");

    status_with_message(StatusCode::BAD_GATEWAY, message)
}
