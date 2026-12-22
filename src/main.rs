use std::env;
use std::net::SocketAddr;

use hyper::Uri;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;

use crate::client::fetch_url;

mod apis;
mod client;
#[allow(unused, clippy::derivable_impls)]
mod models;
mod response;

async fn healthcheck() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    fetch_url(Uri::from_static("http://localhost:3000/"))
        .await
        .map(|_| ())
        .map_err(Box::from)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let subcommand = env::args().nth(1);

    if let Some(subcommand) = subcommand {
        return match subcommand.as_str() {
            "healthcheck" => healthcheck().await,
            _ => Err(Box::from(format!("Unknown command \"{subcommand}\""))),
        };
    }

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = TcpListener::bind(addr).await?;

    loop {
        let (stream, _) = listener.accept().await?;
        let io = TokioIo::new(stream);
        tokio::task::spawn(async move {
            if let Err(err) = http1::Builder::new()
                .serve_connection(io, service_fn(response::route_request))
                .await
            {
                eprintln!("Error serving connection: {:?}", err);
            }
        });
    }
}
