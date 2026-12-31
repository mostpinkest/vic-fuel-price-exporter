use http_body_util::{BodyExt as _, Empty};
use hyper::{
    Response, StatusCode,
    body::{Buf, Bytes},
    header,
};
use uuid::Uuid;

use crate::{
    apis::{configuration::BASE_PATH, default_api::Endpoint},
    client::fetch::{fetch, request_builder},
    server::{
        ResponseBody,
        response::{ratelimit_with_message, status_with_message},
    },
};

fn buf_to_string(mut buf: impl Buf) -> String {
    let bytes = buf.copy_to_bytes(buf.remaining());
    String::from_utf8(bytes.to_vec()).unwrap_or_default()
}

pub fn handle_endpoint_error(status: StatusCode, body: &str) -> Response<ResponseBody> {
    match status {
        StatusCode::BAD_REQUEST => status_with_message(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("API said the exporter's request was malformed: {body}"),
        ),
        // UNAUTHORIZED observed in requests
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => status_with_message(
            StatusCode::FORBIDDEN,
            format!("Could not authenticate with API: {body}"),
        ),
        StatusCode::TOO_MANY_REQUESTS => {
            ratelimit_with_message(format!("The API rate limit has been reached: {body}"), 60)
        }
        StatusCode::INTERNAL_SERVER_ERROR => status_with_message(
            StatusCode::BAD_GATEWAY,
            format!("API returned error: {body}"),
        ),
        // SERVICE_UNAVAILABLE documented as a timeout
        StatusCode::SERVICE_UNAVAILABLE | StatusCode::GATEWAY_TIMEOUT => status_with_message(
            StatusCode::GATEWAY_TIMEOUT,
            format!("API timed out: {body}"),
        ),
        _ => status_with_message(
            StatusCode::BAD_GATEWAY,
            format!("API returned undocumented response code ({status}) with body: {body}"),
        ),
    }
}

pub async fn fetch_endpoint<E>(_: E) -> Result<E::Response, Response<ResponseBody>>
where
    E: Endpoint,
{
    let url = format!("{}{}", BASE_PATH, E::PATH)
        .parse::<hyper::Uri>()
        .map_err(|err| {
            status_with_message(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Built-in URLs should be valid: {err}"),
            )
        })?;

    let request = request_builder(&url)
        .map_err(|err| {
            status_with_message(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Static url construction should be vali: {err}d)"),
            )
        })?
        .header(header::ACCEPT, "application/json")
        .header(
            "x-transactionid",
            Uuid::new_v4().as_hyphenated().to_string(),
        )
        .body(Empty::<Bytes>::new())
        .map_err(|err| {
            status_with_message(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Static request construction should be valid: {err}"),
            )
        })?;

    let response = match fetch(request).await {
        Ok(response) => response,
        Err(err) => return Err(status_with_message(StatusCode::BAD_GATEWAY, err)),
    };

    let status = response.status();
    let complete_response = response.collect().await;

    let body = match complete_response {
        Ok(complete_response_body) => complete_response_body.aggregate(),
        Err(err) => {
            return Err(status_with_message(
                StatusCode::BAD_GATEWAY,
                format!("Unable to receive response body: {err}"),
            ));
        }
    };

    if status != StatusCode::OK {
        return Err(handle_endpoint_error(status, &buf_to_string(body)));
    }

    match serde_json::from_reader(body.reader()) {
        Ok(price_response) => Ok(price_response),
        Err(err) => Err(status_with_message(
            StatusCode::BAD_GATEWAY,
            format!("Unable to parse response: {err}"),
        )),
    }
}
