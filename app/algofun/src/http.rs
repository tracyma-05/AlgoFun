//! HTTP agents of the self-update, the only network traffic the app makes.

use std::sync::LazyLock;
use std::time::Duration;
use ureq::Agent;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

/// For small answers: the whole request has to finish in 20 seconds.
pub static API: LazyLock<Agent> = LazyLock::new(|| agent(Some(Duration::from_secs(20)), None));

/// For update packages: no overall limit, which a slow line would hit, but gives up when no byte has arrived for a
/// minute.
pub static DOWNLOAD: LazyLock<Agent> = LazyLock::new(|| agent(None, Some(Duration::from_secs(60))));

fn agent(global: Option<Duration>, per_read: Option<Duration>) -> Agent {
    // The Windows certificate store. ureq's default (bundled Mozilla roots) makes native-tls ignore it, which breaks
    // behind corporate TLS inspection and with roots that only Windows trusts.
    let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
    Agent::config_builder()
        .timeout_global(global)
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_per_read(per_read)
        .http_status_as_error(false)
        .tls_config(tls)
        .user_agent(concat!("AlgoFun/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}
