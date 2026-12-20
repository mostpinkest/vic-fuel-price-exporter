use http_body_util::Empty;
use hyper::body::{Bytes, Incoming};
use hyper::{Request, Response};
use hyper_util::rt::{TokioExecutor, TokioIo};
use tokio::net::TcpStream;
use tokio_rustls::rustls::pki_types::ServerName;

mod tls;

pub async fn fetch_url(url: hyper::Uri) -> Result<Response<Incoming>, String> {
    match url.scheme_str() {
        Some("http") => fetch_http(url).await,
        Some("https") => fetch_https(url).await,
        _ => Err(format!(
            "Unsupported url scheme: {}",
            url.scheme_str().unwrap_or_default()
        )),
    }
}

async fn fetch_http(url: hyper::Uri) -> Result<Response<Incoming>, String> {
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
            println!("Connection failed: {:?}", err);
        }
    });

    let authority = url.authority().unwrap().clone();

    let req = Request::builder()
        .uri(url)
        .header(hyper::header::HOST, authority.as_str())
        .body(Empty::<Bytes>::new())
        .expect("Static request construction should be valid");

    sender
        .send_request(req)
        .await
        .map_err(|err| format!("Could not send request to {}: {}", address, err))
}

async fn fetch_https(url: hyper::Uri) -> Result<Response<Incoming>, String> {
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
            println!("Connection failed: {:?}", err);
        }
    });

    // Create an HTTP request with an empty body and a HOST header
    let req = Request::builder()
        .uri(url)
        .body(Empty::<Bytes>::new())
        .expect("Static request construction should be valid");

    sender
        .send_request(req)
        .await
        .map_err(|err| format!("Could not send request to {}: {}", address, err))
}
