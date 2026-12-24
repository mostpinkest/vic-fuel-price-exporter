use http_body_util::combinators::BoxBody;
use http_body_util::{BodyExt as _, StreamBody};
use hyper::body::{Bytes, Frame, Incoming};
use hyper::{Method, Request, Response, StatusCode, header};
use tokio::sync::mpsc;
use tokio_stream::StreamExt as _;
use tokio_stream::wrappers::ReceiverStream;

use crate::apis::fetch_endpoint;
use crate::apis::{GetFuelPrice, GetFuelTypes};
use crate::client::fetch::fetch_url;
use crate::metrics::generate;
use crate::server::response::{status, upstream_unavailable};

pub type ResponseBody = BoxBody<Bytes, !>;

pub async fn route_request(request: Request<Incoming>) -> Result<Response<ResponseBody>, !> {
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

fn livez() -> Response<ResponseBody> {
    status(StatusCode::OK)
}

async fn readyz() -> Response<ResponseBody> {
    let ping_url = "https://example.com/";
    let response = fetch_url(hyper::Uri::from_static(ping_url)).await;

    match response {
        Ok(_) => status(StatusCode::OK),
        Err(err) => upstream_unavailable(ping_url, &err),
    }
}

async fn metrics() -> Response<ResponseBody> {
    let api_response = tokio::try_join!(fetch_endpoint(GetFuelPrice), fetch_endpoint(GetFuelTypes));

    let (price_response, types_response) = match api_response {
        Ok(response) => response,
        Err(err) => return err,
    };

    let (tx, rx) = mpsc::channel::<String>(32);

    tokio::spawn(async move {
        generate::metrics(&price_response, &types_response, tx).await
    });

    let stream = ReceiverStream::new(rx).map(|text| Ok(Frame::data(Bytes::from(text))));

    #[expect(
        clippy::expect_used,
        reason = "Constant status and string body should not error"
    )]
    Response::builder()
        .status(StatusCode::OK)
        .header(
            header::CONTENT_TYPE,
            "application/openmetrics-text; version=1.0.0; charset=utf-8",
        )
        .body(StreamBody::new(stream).boxed())
        .expect("Constant response won't error")
}
