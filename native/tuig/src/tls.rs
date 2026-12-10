//! The one TLS client configuration of the native client.
//!
//! The configuration is built explicitly and handed to the HTTP client, so no
//! process-wide provider and no platform verifier is involved: the aws-lc-rs
//! provider with its post-quantum preference (`X25519MLKEM768` first, then the
//! classical groups), the bundled web PKI roots, and, when the operator names
//! one, the certificates of an operator CA file.
// spec: TUIG-RUNTIME-R001.9, TUIG-RUNTIME-R001.10

use std::path::Path;
use std::sync::Arc;

use rustls::pki_types::CertificateDer;
use rustls::pki_types::pem::PemObject;
use rustls::{ClientConfig, RootCertStore};

/// The client configuration that trusts the bundled roots and the
/// certificates of `operator_ca`, a PEM file, when one is named.
pub fn client_config(operator_ca: Option<&Path>) -> Result<ClientConfig, &'static str> {
    let pem = match operator_ca {
        Some(path) => Some(std::fs::read(path).map_err(|_| "Cannot read the operator CA file")?),
        None => None,
    };
    client_config_from_pem(pem.as_deref())
}

/// The client configuration that trusts the bundled roots and the
/// certificates of `operator_pem`, PEM text, when it is given.
pub fn client_config_from_pem(operator_pem: Option<&[u8]>) -> Result<ClientConfig, &'static str> {
    let mut roots = RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    if let Some(pem) = operator_pem {
        let mut added = 0_usize;
        for cert in CertificateDer::pem_slice_iter(pem) {
            let cert = cert.map_err(|_| "The operator CA file is not readable PEM")?;
            roots
                .add(cert)
                .map_err(|_| "The operator CA file holds an invalid certificate")?;
            added += 1;
        }
        if added == 0 {
            return Err("The operator CA file holds no certificate");
        }
    }
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    Ok(ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|_| "Cannot initialize TLS")?
        .with_root_certificates(roots)
        .with_no_client_auth())
}
