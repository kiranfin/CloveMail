//! Pictures of mails that lie on a server. Asking for one tells its sender that the mail was
//! opened, so this only ever runs after a click. Nothing but the address is sent: no cookies,
//! no referrer and no name of the program. Addresses in the own network are refused, so that
//! a mail cannot reach the router or another service at home.

use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
    thread,
    time::{Duration, Instant},
};

use ureq::{
    Agent,
    config::Config,
    http::Uri,
    tls::{RootCerts, TlsConfig},
    unversioned::{
        resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver},
        transport::{DefaultConnector, NextTimeout},
    },
};

use crate::connect::provider;

/// The largest picture that is taken.
const PICTURE: u64 = 8 * 1024 * 1024;
/// All pictures of one mail together.
const TOGETHER: usize = 32 * 1024 * 1024;
/// More pictures than this and the rest stays blocked.
const COUNT: usize = 100;
/// How long one picture may take, and all of them.
const ONE: Duration = Duration::from_secs(15);
const ALL: Duration = Duration::from_secs(45);
/// Pictures asked for at the same time.
const AT_ONCE: usize = 4;

/// A picture that arrived: its address and its bytes.
pub type WebPicture = (String, Vec<u8>);

/// Looks names up and turns away those that lead into the own network.
#[derive(Debug, Default)]
struct PublicOnly(DefaultResolver);

impl Resolver for PublicOnly {
    fn resolve(
        &self,
        uri: &Uri,
        config: &Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let found = self.0.resolve(uri, config, timeout)?;
        if found.iter().any(|address| !is_public(address.ip())) {
            return Err(ureq::Error::HostNotFound);
        }
        Ok(found)
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let [first, second, third, _] = ip.octets();
    let shared = first == 100 && (64..128).contains(&second);
    let special = first == 192 && second == 0 && third == 0;
    let benchmarking = first == 198 && (18..20).contains(&second);
    // From 240 on nothing is given out, the broadcast address included.
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_multicast()
        || first == 0
        || first >= 240
        || shared
        || special
        || benchmarking)
}

/// The IPv4 address that an IPv6 address stands for: a mapped one, or one a translator or a
/// tunnel would pass the request on to.
fn embedded_v4(ip: Ipv6Addr) -> Option<Ipv4Addr> {
    let joined = |high: u16, low: u16| Ipv4Addr::from(u32::from(high) << 16 | u32::from(low));
    match ip.segments() {
        // NAT64, which networks without IPv4 use for the whole internet, and 6to4.
        [0x64, 0xff9b, 0, 0, 0, 0, high, low] | [0x2002, high, low, ..] => Some(joined(high, low)),
        _ => ip.to_ipv4(),
    }
}

/// Whether an address belongs to the internet and not to this PC or its network.
fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_v4(ip),
        // `::` and `::1` come out as addresses that start with 0.
        IpAddr::V6(ip) => embedded_v4(ip).map_or_else(|| is_public_v6(ip), is_public_v4),
    }
}

/// The same for an IPv6 address that stands for no IPv4 one.
fn is_public_v6(ip: Ipv6Addr) -> bool {
    // The translator of a local network.
    let local_nat64 = ip.segments()[..3] == [0x64, 0xff9b, 1];
    !(ip.is_multicast() || ip.is_unique_local() || ip.is_unicast_link_local() || local_nat64)
}

fn config() -> Config {
    let tls = TlsConfig::builder()
        .root_certs(RootCerts::PlatformVerifier)
        .unversioned_rustls_crypto_provider(provider())
        .build();
    Agent::config_builder()
        .tls_config(tls)
        // A proxy would look names up itself, past the check above.
        .proxy(None)
        .max_redirects(5)
        .timeout_global(Some(ONE))
        .user_agent("Mozilla/5.0")
        .build()
}

fn one(agent: &Agent, address: &str) -> Option<Vec<u8>> {
    let response = agent.get(address).call().ok()?;
    let body = response.into_body().into_with_config().limit(PICTURE);
    body.read_to_vec().ok()
}

/// Asks for each address in turn, until the time is up.
fn some(agent: &Agent, addresses: &[String], end: Instant) -> Vec<WebPicture> {
    let in_time = addresses.iter().take_while(|_| Instant::now() < end);
    let arrived = in_time.filter_map(|a| Some((a.clone(), one(agent, a)?)));
    arrived.collect()
}

fn fetch(agent: &Agent, addresses: &[String]) -> Vec<WebPicture> {
    let addresses = &addresses[..addresses.len().min(COUNT)];
    let end = Instant::now() + ALL;
    let share = addresses.len().div_ceil(AT_ONCE).max(1);
    let mut arrived: Vec<WebPicture> = thread::scope(|scope| {
        let workers: Vec<_> = addresses
            .chunks(share)
            .map(|chunk| scope.spawn(move || some(agent, chunk, end)))
            .collect();
        let done = workers.into_iter().filter_map(|worker| worker.join().ok());
        done.flatten().collect()
    });
    let mut room = TOGETHER;
    arrived.retain(|(_, data)| {
        let fits = data.len() <= room;
        room = room.saturating_sub(data.len());
        fits
    });
    arrived
}

/// Fetches the pictures behind `addresses`. Those that cannot be had are left out. Blocks
/// until then, so it is for a thread that may wait.
#[must_use]
pub fn web_pictures(addresses: &[String]) -> Vec<WebPicture> {
    let resolver = PublicOnly::default();
    let agent = Agent::with_parts(config(), DefaultConnector::default(), resolver);
    fetch(&agent, addresses)
}

#[cfg(test)]
mod tests {
    use std::{
        io::{Read as _, Write as _},
        net::TcpListener,
        sync::{Arc, Mutex},
    };

    use super::*;

    /// A web server on this PC that answers every request with `length` bytes.
    fn server(length: usize) -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let asked = Arc::new(Mutex::new(Vec::new()));
        let heard = Arc::clone(&asked);
        thread::spawn(move || {
            for mut line in listener.incoming().flatten() {
                let mut request = [0; 2048];
                let read = line.read(&mut request).unwrap_or(0);
                let text = String::from_utf8_lossy(&request[..read]).into_owned();
                heard.lock().unwrap().push(text);
                let status = format!("HTTP/1.1 200 OK\r\ncontent-length: {length}\r\n");
                let _ = line.write_all(format!("{status}connection: close\r\n\r\n").as_bytes());
                let _ = line.write_all(&vec![b'x'; length]);
            }
        });
        (address, asked)
    }

    fn local() -> Agent {
        Agent::new_with_config(config())
    }

    #[test]
    fn a_picture_is_asked_for_without_telling_anything_about_the_reader() {
        let (address, asked) = server(3);
        let wanted = format!("{address}/a.png");

        let arrived = fetch(&local(), std::slice::from_ref(&wanted));

        assert_eq!(arrived, [(wanted, b"xxx".to_vec())]);
        let request = asked.lock().unwrap()[0].to_ascii_lowercase();
        for header in ["cookie", "referer", "authorization", "clove"] {
            assert!(!request.contains(header), "{request}");
        }
    }

    #[test]
    fn a_picture_that_is_too_large_is_left_out() {
        let (address, _) = server(usize::try_from(PICTURE).unwrap() + 1);

        assert_eq!(fetch(&local(), &[address]), []);
    }

    #[test]
    fn the_own_network_is_not_reached() {
        let (address, asked) = server(3);
        let names = [address.clone(), address.replace("127.0.0.1", "localhost")];

        assert_eq!(web_pictures(&names), []);
        assert_eq!(asked.lock().unwrap().len(), 0);
        for ip in [
            "10.0.0.1",
            "192.168.1.1",
            "169.254.0.1",
            "100.64.0.1",
            "::1",
            "fe80::1",
        ] {
            assert!(!is_public(ip.parse().unwrap()), "{ip}");
        }
        assert!(!is_public("::ffff:192.168.0.1".parse().unwrap()));
        assert!(is_public("93.184.215.14".parse().unwrap()));
    }

    #[test]
    fn an_address_of_the_own_network_in_another_form_is_not_public() {
        for ip in [
            "::",
            "::192.168.0.1",
            "64:ff9b::c0a8:1",
            "64:ff9b:1::1",
            "2002:c0a8:1::1",
            "192.0.0.8",
            "198.18.0.1",
            "240.0.0.1",
            "255.255.255.255",
        ] {
            assert!(!is_public(ip.parse().unwrap()), "{ip}");
        }
        // A network without IPv4 reaches the web through these.
        for ip in ["64:ff9b::5db8:d70e", "2606:4700::1111"] {
            assert!(is_public(ip.parse().unwrap()), "{ip}");
        }
    }
}
