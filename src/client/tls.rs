extern crate alloc;
use std::sync::OnceLock;

use alloc::sync::Arc;
use rustls_platform_verifier::BuilderVerifierExt as _;
use tokio_rustls::{
    TlsConnector, rustls::{client::ClientConfig, crypto::aws_lc_rs, version},
};

static TLS_CONNECTOR: OnceLock<TlsConnector> = OnceLock::new();

pub fn tls_connector() -> &'static TlsConnector {
    TLS_CONNECTOR.get_or_init(|| {
        #[expect(clippy::expect_used, reason = "Statically generated config")]
        let mut config = ClientConfig::builder_with_provider(aws_lc_rs::default_provider().into())
            .with_protocol_versions(&[&version::TLS13])
            .expect("Default protocol versions should be built in")
            .with_platform_verifier()
            .expect("Platform verifier or fallback should be available")
            .with_no_client_auth();

        config.enable_early_data = true;

        config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];

        TlsConnector::from(Arc::new(config))
    })
}
