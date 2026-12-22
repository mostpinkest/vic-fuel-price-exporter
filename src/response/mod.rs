use std::convert::Infallible;

use http_body_util::Full;
use hyper::body::Bytes;
use hyper::{Method, Request, Response, StatusCode, header};

use crate::apis::GetFuelPrice;
use crate::apis::fetch_endpoint;
use crate::client::fetch_url;

fn full<T: Into<Bytes>>(chunk: T) -> http_body_util::Full<hyper::body::Bytes> {
    Full::new(chunk.into())
}

pub fn ratelimit_response_with_message<T: Into<Bytes> + std::fmt::Display>(
    message: T,
    retry_after: u32,
) -> Response<Full<Bytes>> {
    eprintln!("Ratelimited. Try again in 60 seconds. Details: {}", message);

    Response::builder()
        .status(StatusCode::TOO_MANY_REQUESTS)
        .header(header::RETRY_AFTER, retry_after)
        .body(full(message))
        .expect("Constant status won't error")
}

pub fn status_response_with_message<T: Into<Bytes> + std::fmt::Display>(
    status: StatusCode,
    message: T,
) -> Response<Full<Bytes>> {
    if status != StatusCode::OK {
        eprintln!("{}", message);
    }

    Response::builder()
        .status(status)
        .body(full(message))
        .expect("Constant status won't error")
}

pub fn status_response(status: StatusCode) -> Result<Response<Full<Bytes>>, Infallible> {
    Ok(status_response_with_message(
        status,
        status.canonical_reason().unwrap_or_default(),
    ))
}

pub fn upstream_unavailable(url: &str, err: String) -> Result<Response<Full<Bytes>>, Infallible> {
    let message = format!("Unable to connect to {url}: {err}");

    Ok(status_response_with_message(
        StatusCode::BAD_GATEWAY,
        message,
    ))
}

pub async fn route_request(
    request: Request<hyper::body::Incoming>,
) -> Result<Response<Full<Bytes>>, !> {
    if request.method() != Method::GET {
        return status_response(StatusCode::METHOD_NOT_ALLOWED);
    }

    match request.uri().path() {
        "/livez" => livez(),
        "/readyz" => readyz().await,
        "/metrics" => metrics().await,
        _ => status_response(StatusCode::NOT_FOUND),
    }
}

fn livez() -> Result<Response<Full<Bytes>>, Infallible> {
    status_response(StatusCode::OK)
}

async fn readyz() -> Result<Response<Full<Bytes>>, Infallible> {
    let ping_url = "https://example.com/";
    let response = fetch_url(hyper::Uri::from_static(ping_url)).await;

    match response {
        Ok(_) => status_response(StatusCode::OK),
        Err(err) => upstream_unavailable(ping_url, err),
    }
}

async fn metrics() -> Result<Response<Full<Bytes>>, Infallible> {
    let price_response = match fetch_endpoint(GetFuelPrice).await {
        Ok(response) => response,
        Err(err) => return Ok(err),
    };

    Ok(Response::builder()
        .status(StatusCode::OK)
        .body(full(serde_json::to_string(&price_response).unwrap()))
        .expect("Constant response won't error"))
}
