use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    #[default]
    Cloudflare,
    Ngrok,
    Pinggy,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    #[default]
    Http,
    Tcp,
    /// The app holds the certificate, and the provider does not read what goes through.
    Tls,
    Udp,
}

/// How an app goes out to the internet.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Way {
    pub provider: Provider,
    pub protocol: Protocol,
    /// An address reserved in ngrok. Without it, the provider chooses.
    #[serde(default)]
    pub address: Option<String>,
}

/// What a provider asks for a protocol, as of December 2026.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Plan {
    Free,
    /// Free, but the tunnel closes after an hour.
    Hour,
    /// A free account.
    Account,
    /// A free account with a payment card.
    Card,
    Paid,
    /// The provider does not offer it, or not in a way that LocalRun can use.
    Unavailable,
}

/// What the user has to do before using it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Missing {
    Account,
    Program,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Offer {
    pub provider: Provider,
    pub protocol: Protocol,
    pub plan: Plan,
    pub missing: Option<Missing>,
}

/// What this machine has to open tunnels.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Tools {
    pub cloudflared: bool,
    pub ssh: bool,
    pub pinggy: bool,
    pub ngrok_account: bool,
    pub pinggy_account: bool,
}

const PROVIDERS: [Provider; 3] = [Provider::Cloudflare, Provider::Ngrok, Provider::Pinggy];
const PROTOCOLS: [Protocol; 4] = [Protocol::Http, Protocol::Tcp, Protocol::Tls, Protocol::Udp];

pub(crate) fn offers(tools: Tools) -> Vec<Offer> {
    let every = PROTOCOLS
        .iter()
        .flat_map(|protocol| PROVIDERS.iter().map(move |provider| (*provider, *protocol)));
    every
        .map(|(provider, protocol)| Offer {
            provider,
            protocol,
            plan: plan(provider, protocol, tools),
            missing: missing(provider, protocol, tools),
        })
        .collect()
}

pub(crate) fn plan(provider: Provider, protocol: Protocol, tools: Tools) -> Plan {
    match (provider, protocol) {
        (Provider::Cloudflare, Protocol::Http) => Plan::Free,
        // Visitors would need cloudflared for TCP, and UDP is only for Enterprise
        (Provider::Cloudflare, _) => Plan::Unavailable,
        (Provider::Ngrok, Protocol::Http) => Plan::Account,
        (Provider::Ngrok, Protocol::Tcp) => Plan::Card,
        (Provider::Ngrok, Protocol::Tls) => Plan::Paid,
        (Provider::Ngrok, Protocol::Udp) => Plan::Unavailable,
        // Its tokens belong to the paid plan
        (Provider::Pinggy, _) if tools.pinggy_account => Plan::Paid,
        (Provider::Pinggy, _) => Plan::Hour,
    }
}

fn missing(provider: Provider, protocol: Protocol, tools: Tools) -> Option<Missing> {
    match (provider, protocol) {
        (Provider::Cloudflare, _) if !tools.cloudflared => Some(Missing::Program),
        (Provider::Ngrok, _) if !tools.ngrok_account => Some(Missing::Account),
        // SSH does not carry UDP
        (Provider::Pinggy, Protocol::Udp) if !tools.pinggy => Some(Missing::Program),
        (Provider::Pinggy, Protocol::Udp) => None,
        (Provider::Pinggy, _) if !tools.ssh => Some(Missing::Program),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_protocol_has_a_provider() {
        for protocol in PROTOCOLS {
            let offers = offers(Tools::default());
            let mut offers = offers.iter().filter(|offer| offer.protocol == protocol);
            assert!(
                offers.any(|offer| offer.plan != Plan::Unavailable),
                "{protocol:?}"
            );
        }
    }

    #[test]
    fn says_what_is_missing() {
        let tools = Tools {
            ssh: true,
            ..Tools::default()
        };
        assert_eq!(missing(Provider::Pinggy, Protocol::Tcp, tools), None);
        assert_eq!(
            missing(Provider::Pinggy, Protocol::Udp, tools),
            Some(Missing::Program)
        );
        assert_eq!(
            missing(Provider::Ngrok, Protocol::Tcp, tools),
            Some(Missing::Account)
        );
    }
}
