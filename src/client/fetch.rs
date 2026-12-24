use core::error::Error;

use http_body_util::Empty;
use hyper::body::{Body, Bytes, Incoming};
use hyper::client::conn::{http1, http2};
use hyper::http::request;
use hyper::{Request, Response, Version, header};
use hyper_util::rt::{TokioExecutor, TokioIo};
use tokio::net::TcpStream;
use tokio::task::spawn;
use tokio_rustls::rustls::pki_types::ServerName;

use crate::client::request::{USER_AGENT, authority};
use crate::client::tls;

pub fn request_builder(url: &hyper::Uri) -> Result<request::Builder, String> {
    let version = match url.scheme_str() {
        Some("http") => Version::HTTP_11,
        Some("https") => Version::HTTP_2,
        _ => {
            return Err(format!(
                "Unsupported url scheme: {}",
                url.scheme_str().unwrap_or_default()
            ));
        }
    };

    let Some(authority) = authority(url) else {
        return Err(format!("URL has no host: {url}"));
    };

    Ok(Request::builder()
        .uri(url)
        .version(version)
        .header(header::USER_AGENT, USER_AGENT)
        .header(header::HOST, authority))
}

#[expect(
    clippy::module_name_repetitions,
    reason = "Name is confusing without \"fetch\""
)]
pub async fn fetch_url(url: hyper::Uri) -> Result<Response<Incoming>, String> {
    let request = request_builder(&url)?
        .body(Empty::<Bytes>::new())
        .map_err(|err| format!("Unable to fetch url {url}: {err}"))?;

    fetch(request).await
}

pub async fn fetch<B>(request: hyper::Request<B>) -> Result<Response<Incoming>, String>
where
    <B as Body>::Error: Error + Send + Sync,
    <B as Body>::Data: Send,
    B: Body + Send + Unpin + 'static,
{
    match request.uri().scheme_str() {
        Some("http") => fetch_http(request).await,
        Some("https") => fetch_https(request).await,
        _ => Err(format!(
            "Unsupported url scheme: {}",
            request.uri().scheme_str().unwrap_or_default()
        )),
    }
}

async fn fetch_http<B>(request: hyper::Request<B>) -> Result<Response<Incoming>, String>
where
    <B as Body>::Error: Error + Send + Sync,
    <B as Body>::Data: Send,
    B: Body + Send + 'static,
{
    let url = request.uri();

    let Some(host) = url.host() else {
        return Err(format!("URL has no host: {url}"));
    };
    let port = url.port_u16().unwrap_or(80);

    let address = format!("{host}:{port}");

    let stream = TcpStream::connect(address.clone())
        .await
        .map_err(|err| format!("Could not open tcp connection to {address}: {err}"))?;

    let io = TokioIo::new(stream);

    let (mut sender, conn) = http1::handshake(io)
        .await
        .map_err(|err| format!("Could not open HTTP/1 connection to {address}: {err}"))?;

    spawn(async move {
        if let Err(err) = conn.await {
            eprintln!("Connection failed: {err}");
        }
    });

    sender
        .send_request(request)
        .await
        .map_err(|err| format!("Could not send request to {address}: {err}"))
}

async fn fetch_https<B>(request: hyper::Request<B>) -> Result<Response<Incoming>, String>
where
    <B as Body>::Error: Error + Send + Sync,
    <B as Body>::Data: Send,
    B: Body + Send + Unpin + 'static,
{
    let url = request.uri();

    let Some(host) = url.host() else {
        return Err(format!("URL has no host: {url}"));
    };
    let port = url.port_u16().unwrap_or(443);

    let address = format!("{host}:{port}");

    let stream = TcpStream::connect(address.clone())
        .await
        .map_err(|err| format!("Could not open tcp connection to {address}: {err}"))?;

    let connector = tls::tls_connector();
    let server_name = ServerName::try_from(host.to_owned())
        .map_err(|err| format!("Unable to resolve {address}: {err}"))?;
    let tls = connector
        .await
        .connect(server_name, stream)
        .await
        .map_err(|err| format!("Could not open tls connection to {address}: {err}"))?;

    let io = TokioIo::new(tls);

    let (mut sender, conn) = http2::handshake(TokioExecutor::new(), io)
        .await
        .map_err(|err| format!("Could not open HTTP/2 connection to {address}: {err}"))?;

    spawn(async move {
        if let Err(err) = conn.await {
            eprintln!("Connection failed: {err}");
        }
    });

    sender
        .send_request(request)
        .await
        .map_err(|err| format!("Could not send request to {address}: {err}"))
}
