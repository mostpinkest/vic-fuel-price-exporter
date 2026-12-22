use rustls_platform_verifier::BuilderVerifierExt;
use std::sync::{Arc, OnceLock};
use tokio_rustls::rustls::client::ClientConfig;

static TLS_CONFIG: OnceLock<Arc<ClientConfig>> = OnceLock::new();

pub fn tls_config() -> Arc<ClientConfig> {
    TLS_CONFIG
        .get_or_init(|| {
            let mut config = ClientConfig::builder_with_provider(
                tokio_rustls::rustls::crypto::aws_lc_rs::default_provider().into(),
            )
            .with_safe_default_protocol_versions()
            .expect("default protocol versions should be built in")
            .with_platform_verifier()
            .expect("platform verifier or fallback should be available")
            .with_no_client_auth();

            config.enable_early_data = true;

            config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];

            Arc::new(config)
        })
        .clone()
}
