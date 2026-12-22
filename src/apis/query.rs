use http_body_util::{BodyExt, Empty};
use hyper::{
    StatusCode, body::{Buf, Bytes},
};
use uuid::Uuid;

use crate::{
    apis::{BASE_PATH, default_api::Endpoint}, client::{fetch, request_builder},
};

pub async fn fetch_endpoint<E: Endpoint>(_: E) -> Result<E::Response, String> {
    let url = format!("{}{}", BASE_PATH, E::PATH)
        .parse::<hyper::Uri>()
        .expect("Built-in URLs should be valid");

    let request = request_builder(&url)?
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
