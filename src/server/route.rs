use http_body_util::Full;
use hyper::body::{Bytes, Incoming};
use hyper::{Method, Request, Response, StatusCode};

use crate::apis::GetFuelPrice;
use crate::apis::fetch_endpoint;
use crate::client::fetch::fetch_url;
use crate::server::response::{status, upstream_unavailable};

pub async fn route_request(request: Request<Incoming>) -> Result<Response<Full<Bytes>>, !> {
    if request.method() != Method::GET {
        return Ok(status(StatusCode::METHOD_NOT_ALLOWED));
    }

    match request.uri().path() {
        "/livez" => Ok(livez()),
        "/readyz" => Ok(readyz().await),
        "/metrics" => Ok(metrics().await),
        _ => Ok(status(StatusCode::NOT_FOUND)),
    }
}

fn livez() -> Response<Full<Bytes>> {
    status(StatusCode::OK)
}

async fn readyz() -> Response<Full<Bytes>> {
    let ping_url = "https://example.com/";
    let response = fetch_url(hyper::Uri::from_static(ping_url)).await;

    match response {
        Ok(_) => status(StatusCode::OK),
        Err(err) => upstream_unavailable(ping_url, &err),
    }
}

async fn metrics() -> Response<Full<Bytes>> {
    let price_response = match fetch_endpoint(GetFuelPrice).await {
        Ok(response) => response,
        Err(err) => return err,
    };

    #[expect(
        clippy::expect_used,
        reason = "Constant status and string body should not error"
    )]
    Response::builder()
        .status(StatusCode::OK)
        .body(Full::new(
            serde_json::to_string(&price_response)
                .expect("we just deserialised it")
                .into(),
        ))
        .expect("Constant response won't error")
}
