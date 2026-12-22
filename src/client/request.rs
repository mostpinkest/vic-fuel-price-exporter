use std::sync::OnceLock;

static USER_AGENT: OnceLock<String> = OnceLock::new();

pub fn user_agent() -> &'static str {
    USER_AGENT
        .get_or_init(|| format!("{}/{}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION")))
}

pub fn authority(url: &hyper::Uri) -> Option<String> {
    let host = url.host()?;
    url.port().map_or_else(
        || Some(host.to_owned()),
        |port| Some(format!("{host}:{port}")),
    )
}
