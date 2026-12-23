//! The one rustls crypto provider (aws-lc-rs) shared by every TLS user: reqwest (also inside
//! tracing-loki), the IRC connection and the web panel. Those crates are built without a provider
//! of their own, so a reqwest client created before one is installed panics with "No provider set".
//! Call [`provider`] before creating any of them; it is cheap and idempotent.

use std::sync::Arc;

use rustls::crypto::CryptoProvider;

/// Installs aws-lc-rs as the process-wide default provider unless one is already set, and returns it.
pub fn provider() -> Arc<CryptoProvider> {
    if let Some(p) = CryptoProvider::get_default() {
        return p.clone();
    }
    // Err only means another thread installed a default first - either way one is set afterwards.
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    CryptoProvider::get_default()
        .expect("a rustls crypto provider was just installed")
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_is_aws_lc_rs_with_post_quantum_kx_and_idempotent() {
        let a = provider();
        let b = provider();
        assert!(
            Arc::ptr_eq(&a, &b),
            "second call must return the installed default"
        );
        let groups: Vec<String> = a
            .kx_groups
            .iter()
            .map(|g| format!("{:?}", g.name()))
            .collect();
        assert!(
            groups.iter().any(|g| g.contains("MLKEM")),
            "expected a post-quantum key exchange group, got {groups:?}"
        );
    }
}
