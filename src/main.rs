#![warn(
    clippy::all,
    clippy::restriction,
    clippy::pedantic,
    clippy::nursery,
    clippy::cargo // reenable later
)]
#![allow(
    clippy::single_call_fn,
    clippy::print_stderr,
    clippy::question_mark_used,
    clippy::implicit_return,
    clippy::missing_docs_in_private_items, // reenable later
    clippy::mod_module_files,
    clippy::pub_use,
    clippy::ref_patterns
)]

mod apis;
mod client;
mod metrics;
#[expect(
    unused,
    clippy::derivable_impls,
    clippy::use_self,
    clippy::missing_const_for_fn,
    clippy::std_instead_of_core,
    clippy::pattern_type_mismatch,
    clippy::absolute_paths,
    clippy::arbitrary_source_item_ordering,
    clippy::doc_markdown,
    clippy::derive_partial_eq_without_eq,
    clippy::option_option,
    reason = "Generated code"
)]
#[rustfmt::skip]
mod models;
mod server;

use core::error::Error;
use core::net::SocketAddr;
use std::env;

use hyper::Uri;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::TokioIo;
use tokio::net::TcpListener;
use tokio::task::spawn;

use crate::client::fetch::fetch_url;

async fn healthcheck() -> Result<(), Box<dyn Error + Send + Sync>> {
    fetch_url(Uri::from_static("http://localhost:3000/"))
        .await
        .map(|_| ())
        .map_err(Box::from)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    if let Some(subcommand) = env::args().nth(1) {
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
        spawn(async move {
            if let Err(err) = http1::Builder::new()
                .serve_connection(io, service_fn(server::route_request))
                .await
            {
                eprintln!("Error serving connection: {err}");
            }
        });
    }
}
