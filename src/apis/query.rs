use http_body_util::{BodyExt, Empty};
use hyper::{
    Request, StatusCode, body::{Buf, Bytes}, header,
};
use uuid::Uuid;

use crate::{
    apis::{BASE_PATH, default_api::Endpoint},
    client::{authority, fetch, user_agent},
};

pub async fn fetch_endpoint<E: Endpoint>(_: E) -> Result<E::Response, String> {
    let url = format!("{}{}", BASE_PATH, E::PATH)
        .parse::<hyper::Uri>()
        .expect("Built-in URLs should be valid");

    let request = Request::builder()
        .uri(url.clone())
        // .version(version)
        .header(header::USER_AGENT, user_agent())
        .header(header::HOST, authority(&url))
        .header("x-transactionid", Uuid::new_v4().as_hyphenated().to_string())
        .body(Empty::<Bytes>::new())
        .expect("Static request construction should be valid");

    let response = fetch(request).await?;

    match response.status() {
        StatusCode::OK => (),
        StatusCode::BAD_REQUEST => return Err("AHHHHHHHHHHHHH".to_string()),
        _ => return Err("What".to_string()),
    }

    let complete_response = response.collect().await;

    let body = match complete_response {
        Ok(response) => response.aggregate(),
        Err(err) => return Err(format!("Unable to receive response: {err}")),
    };

    match serde_json::from_reader(body.reader()) {
        Ok(price_response) => Ok(price_response),
        Err(err) => return Err(format!("Unable to parse response: {err}")),
    }
}
