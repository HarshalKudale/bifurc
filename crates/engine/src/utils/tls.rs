//! The engine's one TLS crypto provider, so every TLS path (outbound clients, the interception proxy, the
//! tunnel, tests) builds on the same library.

use rustls::crypto::CryptoProvider;

/// rustls over *ring*, the library the JWT signer and gRPC use too.
///
/// rustls 0.23.48 deprecated this provider because *ring* has no post-quantum key exchange. Moving to aws-lc-rs
/// changes the crypto library under JWT signing, gRPC and every TLS path at once, and brings its own native build,
/// so it is a deliberate change of its own; until then the engine keeps *ring*, and this is the one place that
/// says so.
#[allow(deprecated)]
pub fn crypto_provider() -> CryptoProvider {
    rustls::crypto::ring::default_provider()
}

/// Makes [`crypto_provider`] the process default for clients that take the default. Calling it again is harmless.
pub fn install_crypto_provider() {
    let _ = crypto_provider().install_default();
}
