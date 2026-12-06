//! Remote TLS negotiation prefers the post-quantum hybrid group and keeps
//! certificate verification unchanged. The offline assertion checks the
//! process provider the production transport installs; the handshake fixtures
//! run rustls against rustls over an in-memory duplex, building the client
//! config exactly as the HTTP client does: process provider first, then
//! protocol versions, then roots.

use std::sync::Arc;
use std::time::Duration;

use rustls::crypto::aws_lc_rs::cipher_suite::{
    TLS13_AES_128_GCM_SHA256, TLS13_AES_256_GCM_SHA384, TLS13_CHACHA20_POLY1305_SHA256,
};
use rustls::crypto::aws_lc_rs::kx_group::{SECP256R1, X25519, X25519MLKEM768};
use rustls::crypto::{CryptoProvider, SupportedKxGroup};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName};
use rustls::{ClientConfig, NamedGroup, ProtocolVersion, RootCertStore, ServerConfig};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tuig_native::ArboraClient;

const ENDPOINT: &str = "https://example.com";
const TOKEN: &str = "fixture-token";

/// Build a client through the production entry point; this also installs the
/// process TLS provider the handshake fixtures below read.
fn fixture_client() -> ArboraClient {
    ArboraClient::new(ENDPOINT, Some(TOKEN)).expect("fixture client")
}

// spec: TUIG-RUNTIME-R001.9
#[test]
fn transport_prefers_the_hybrid_group_and_keeps_classical_fallback() {
    let _client = fixture_client();
    let provider = CryptoProvider::get_default().expect("transport installs the process provider");
    assert_eq!(
        provider.kx_groups.first().map(|group| group.name()),
        Some(NamedGroup::X25519MLKEM768)
    );
    for group in [
        NamedGroup::X25519,
        NamedGroup::secp256r1,
        NamedGroup::secp384r1,
    ] {
        assert!(
            provider
                .kx_groups
                .iter()
                .any(|candidate| candidate.name() == group),
            "classical fallback group {group:?} is missing"
        );
    }
    assert!(
        !provider.signature_verification_algorithms.all.is_empty(),
        "certificate verification algorithms are missing"
    );
}

// spec: TUIG-RUNTIME-R001.9
#[tokio::test]
async fn hybrid_and_classical_servers_complete_and_an_untrusted_root_still_fails() {
    let _client = fixture_client();
    let fixture = CertificateFixture::generate();

    let hybrid = negotiate(
        fixture.server_config(vec![X25519MLKEM768], true),
        fixture.roots.clone(),
    )
    .await
    .expect("hybrid-only server completes");
    assert_eq!(hybrid.0, NamedGroup::X25519MLKEM768);
    assert_eq!(hybrid.1, Some(ProtocolVersion::TLSv1_3));

    let classical = negotiate(
        fixture.server_config(vec![X25519, SECP256R1], false),
        fixture.roots.clone(),
    )
    .await
    .expect("classical-only server completes");
    assert_eq!(classical.0, NamedGroup::X25519);

    let untrusted = negotiate(
        fixture.server_config(vec![X25519MLKEM768], true),
        RootCertStore::empty(),
    )
    .await;
    assert!(
        untrusted.is_err(),
        "a client that does not trust the fixture root must fail"
    );
}

/// A private CA and a leaf certificate for `localhost`, generated at runtime.
struct CertificateFixture {
    roots: RootCertStore,
    server_chain: Vec<CertificateDer<'static>>,
    server_key_der: Vec<u8>,
}

impl CertificateFixture {
    fn generate() -> Self {
        let ca_key = rcgen::KeyPair::generate().expect("CA key");
        let mut ca_params = rcgen::CertificateParams::new(Vec::<String>::new()).expect("CA params");
        ca_params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
        ca_params.key_usages = vec![rcgen::KeyUsagePurpose::KeyCertSign];
        let ca = ca_params.self_signed(&ca_key).expect("CA certificate");

        let mut leaf_params =
            rcgen::CertificateParams::new(vec!["localhost".to_string()]).expect("leaf params");
        leaf_params.key_usages = vec![rcgen::KeyUsagePurpose::DigitalSignature];
        leaf_params.extended_key_usages = vec![rcgen::ExtendedKeyUsagePurpose::ServerAuth];
        let leaf_key = rcgen::KeyPair::generate().expect("leaf key");
        let leaf = leaf_params
            .signed_by(&leaf_key, &ca, &ca_key)
            .expect("leaf certificate");

        let mut roots = RootCertStore::empty();
        roots.add(ca.der().clone()).expect("test root");
        Self {
            roots,
            server_chain: vec![leaf.der().clone()],
            server_key_der: leaf_key.serialize_der(),
        }
    }

    /// A server config whose provider offers only `kx_groups`, optionally
    /// restricted to the TLS 1.3 suites.
    fn server_config(
        &self,
        kx_groups: Vec<&'static dyn SupportedKxGroup>,
        tls13_only: bool,
    ) -> ServerConfig {
        let mut provider = rustls::crypto::aws_lc_rs::default_provider();
        provider.kx_groups = kx_groups;
        if tls13_only {
            provider.cipher_suites = vec![
                TLS13_AES_128_GCM_SHA256,
                TLS13_AES_256_GCM_SHA384,
                TLS13_CHACHA20_POLY1305_SHA256,
            ];
        }
        ServerConfig::builder_with_provider(Arc::new(provider))
            .with_safe_default_protocol_versions()
            .expect("server protocol versions")
            .with_no_client_auth()
            .with_single_cert(
                self.server_chain.clone(),
                PrivateKeyDer::try_from(self.server_key_der.clone()).expect("leaf key DER"),
            )
            .expect("server certificate")
    }
}

/// Complete one rustls handshake over an in-memory duplex and return the
/// negotiated key exchange group and protocol version.
async fn negotiate(
    server: ServerConfig,
    roots: RootCertStore,
) -> std::io::Result<(NamedGroup, Option<ProtocolVersion>)> {
    let (client_io, server_io) = tokio::io::duplex(64 * 1024);
    let server = tokio::spawn(async move {
        let mut stream = tokio_rustls::TlsAcceptor::from(Arc::new(server))
            .accept(server_io)
            .await?;
        let mut probe = [0u8; 4];
        stream.read_exact(&mut probe).await?;
        assert_eq!(probe, *b"ping");
        stream.write_all(b"pong").await?;
        stream.flush().await?;
        let (_, state) = stream.get_ref();
        Ok((
            state
                .negotiated_key_exchange_group()
                .expect("negotiated group")
                .name(),
            state.protocol_version(),
        ))
    });

    let client_config = ClientConfig::builder_with_provider(
        CryptoProvider::get_default()
            .cloned()
            .expect("process provider"),
    )
    .with_safe_default_protocol_versions()
    .expect("client protocol versions")
    .with_root_certificates(roots)
    .with_no_client_auth();
    let mut stream = tokio_rustls::TlsConnector::from(Arc::new(client_config))
        .connect(
            ServerName::try_from("localhost").expect("server name"),
            client_io,
        )
        .await?;
    stream.write_all(b"ping").await?;
    stream.flush().await?;
    let mut probe = [0u8; 4];
    stream.read_exact(&mut probe).await?;
    assert_eq!(probe, *b"pong");

    let server = tokio::time::timeout(Duration::from_secs(20), server)
        .await
        .map_err(|_| std::io::Error::other("server handshake timed out"))?;
    server.map_err(std::io::Error::other)?
}
