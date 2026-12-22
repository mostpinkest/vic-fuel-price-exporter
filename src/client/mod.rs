use std::sync::OnceLock;

use http_body_util::Empty;
use hyper::body::{Body, Bytes, Incoming};
use hyper::{Request, Response, Version, header};
use hyper_util::rt::{TokioExecutor, TokioIo};
use tokio::net::TcpStream;
use tokio_rustls::rustls::pki_types::ServerName;

mod tls;

static USER_AGENT: OnceLock<String> = OnceLock::new();

pub fn user_agent() -> String {
    USER_AGENT
        .get_or_init(|| format!("{}/{}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION")))
        .clone()
}

pub fn authority(url: &hyper::Uri) -> String {
    let host = url.host().expect("uri has no host");
    match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host.to_string(),
    }
}

pub fn request_builder(url: &hyper::Uri) -> Result<hyper::http::request::Builder, String> {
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

    Ok(Request::builder()
        .uri(url)
        .version(version)
        .header(header::USER_AGENT, user_agent())
        .header(header::HOST, authority(url)))
}

pub async fn fetch_url(url: hyper::Uri) -> Result<Response<Incoming>, String> {
    let request = request_builder(&url)?
        .body(Empty::<Bytes>::new())
        .expect("Static request construction should be valid");

    fetch(request).await
}

pub async fn fetch<B: Body + Send + Unpin + 'static>(
    request: hyper::Request<B>,
) -> Result<Response<Incoming>, String>
where
    <B as Body>::Error: std::error::Error + Send + Sync,
    <B as Body>::Data: Send,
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

async fn fetch_http<B: Body + Send + 'static>(
    request: hyper::Request<B>,
) -> Result<Response<Incoming>, String>
where
    <B as Body>::Error: std::error::Error + Send + Sync,
    <B as Body>::Data: Send,
{
    let url = request.uri();

    let host = url.host().expect("uri has no host");
    let port = url.port_u16().unwrap_or(80);

    let address = format!("{}:{}", host, port);

    let stream = TcpStream::connect(address.clone())
        .await
        .map_err(|err| format!("Could not open tcp connection to {}: {}", address, err))?;

    let io = TokioIo::new(stream);

    let (mut sender, conn) = hyper::client::conn::http1::handshake(io)
        .await
        .map_err(|err| format!("Could not open HTTP/1 connection to {}: {}", address, err))?;

    tokio::task::spawn(async move {
        if let Err(err) = conn.await {
            eprintln!("Connection failed: {:?}", err);
        }
    });

    sender
        .send_request(request)
        .await
        .map_err(|err| format!("Could not send request to {}: {}", address, err))
}

async fn fetch_https<B: Body + Send + Unpin + 'static>(
    request: hyper::Request<B>,
) -> Result<Response<Incoming>, String>
where
    <B as Body>::Error: std::error::Error + Send + Sync,
    <B as Body>::Data: Send,
{
    let url = request.uri();

    let host = url.host().expect("uri has no host");
    let port = url.port_u16().unwrap_or(443);

    let address = format!("{}:{}", host, port);

    let stream = TcpStream::connect(address.clone())
        .await
        .map_err(|err| format!("Could not open tcp connection to {}: {}", address, err))?;

    let connector = tokio_rustls::TlsConnector::from(tls::tls_config());
    let server_name = ServerName::try_from(host.to_owned())
        .map_err(|err| format!("Unable to resolve {}: {}", host, err))?;
    let tls = connector
        .connect(server_name, stream)
        .await
        .map_err(|err| format!("Could not open tls connection to {}: {}", address, err))?;

    let io = TokioIo::new(tls);

    let (mut sender, conn) = hyper::client::conn::http2::handshake(TokioExecutor::new(), io)
        .await
        .map_err(|err| format!("Could not open HTTP/2 connection to {}: {}", address, err))?;

    tokio::task::spawn(async move {
        if let Err(err) = conn.await {
            eprintln!("Connection failed: {:?}", err);
        }
    });

    sender
        .send_request(request)
        .await
        .map_err(|err| format!("Could not send request to {}: {}", address, err))
}
