use reqwest::{Certificate, ClientBuilder};
use webpki_root_certs::TLS_SERVER_ROOT_CERTS;

pub(super) fn with_mozilla_roots(builder: ClientBuilder) -> Result<ClientBuilder, String> {
    let roots = TLS_SERVER_ROOT_CERTS
        .iter()
        .map(|der| Certificate::from_der(der.as_ref()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Failed to load model download certificates: {error}"))?;

    Ok(builder.tls_certs_only(roots))
}
