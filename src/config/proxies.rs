use laravel::config::Section;

/// The load balancers whose `X-Forwarded-*` headers describe the real client: IP addresses or
/// networks such as `10.0.0.0/8`. Unset or empty trusts none, so a client can't choose the address
/// that rate limits and logs see.
#[derive(Debug, Clone, Section)]
pub struct Proxies {
    #[env("TRUSTED_PROXIES", separator = ",")]
    pub trusted: Vec<String>,
}
