pub const USER_AGENT: &str = concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION"));

pub fn authority(url: &hyper::Uri) -> Option<String> {
    let host = url.host()?;
    url.port().map_or_else(
        || Some(host.to_owned()),
        |port| Some(format!("{host}:{port}")),
    )
}
