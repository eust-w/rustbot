//! The only place that sends anything.

use std::sync::Arc;
use std::time::Duration;

/// What is read of a page at most.
const LIMIT: u64 = 3 << 20;

/// A page could not be had. What went wrong is of no use to the reader of a chat.
#[derive(Debug, PartialEq)]
pub struct Fail;

/// Where pages come from: the network, or in tests what was kept of it.
pub trait Net {
    fn get(&self, url: &str, headers: &[(&str, &str)]) -> Result<String, Fail>;

    /// The user's own token for GitHub, if they gave one.
    fn github(&self) -> Option<String> {
        None
    }
}

pub struct Http(ureq::Agent);

impl Default for Http {
    // What replaces ring needs a C toolchain for each system that the program is packaged for.
    #[allow(deprecated)]
    fn default() -> Http {
        let tls = ureq::tls::TlsConfig::builder()
            .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .build();
        // Nothing in it says whose program this is or where it runs.
        let agent = std::env::var("RUSTBOT_USER_AGENT").unwrap_or_else(|_| "chat-client/1.0".into());
        let config = ureq::Agent::config_builder()
            .tls_config(tls)
            .timeout_global(Some(Duration::from_secs(10)))
            .max_redirects(5)
            .user_agent(agent)
            .build();
        Http(config.new_agent())
    }
}

impl Net for Http {
    fn github(&self) -> Option<String> {
        std::env::var("RUSTBOT_GITHUB_TOKEN").ok().filter(|t| !t.is_empty())
    }

    fn get(&self, url: &str, headers: &[(&str, &str)]) -> Result<String, Fail> {
        let mut request = self.0.get(url);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let mut response = request.call().map_err(|_| Fail)?;
        let kind = response.headers().get("content-type").and_then(|k| k.to_str().ok()).unwrap_or("text/html");
        if !["text/", "json", "xml"].iter().any(|k| kind.contains(k)) {
            return Err(Fail);
        }
        response.body_mut().with_config().limit(LIMIT).lossy_utf8(true).read_to_string().map_err(|_| Fail)
    }
}

/// An address with its parameters.
pub fn url(base: &str, parameters: &[(&str, &str)]) -> String {
    let pairs: Vec<String> = parameters.iter().map(|(k, v)| format!("{k}={}", encode(v))).collect();
    format!("{base}?{}", pairs.join("&"))
}

pub fn encode(text: &str) -> String {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b"-._~".contains(&b);
    text.bytes().map(|b| if plain(b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

pub fn decode(text: &str) -> String {
    let (bytes, mut out, mut i) = (text.as_bytes(), Vec::new(), 0);
    while i < bytes.len() {
        let hex = bytes.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
        match (bytes[i], hex) {
            (b'%', Some(b)) => {
                out.push(b);
                i += 2;
            }
            (b, _) => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_encoded_comes_back() {
        for text in ["a b&c=d", "量子", "100%", "%", "%zz", "%é"] {
            assert_eq!(decode(&encode(text)), text);
            decode(text);
        }
        assert_eq!(url("https://a.b/c", &[("q", "x y")]), "https://a.b/c?q=x%20y");
    }
}
