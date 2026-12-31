//! Notices that the PC slept or is on another network. A connection from before is dead then,
//! but the waiting on it would not find out for many minutes.

use std::{
    net::{IpAddr, UdpSocket},
    sync::Arc,
    time::{Duration, SystemTime},
};

use tokio::{sync::Notify, time};

/// How often to look.
const EVERY: Duration = Duration::from_secs(5);

/// Addresses of no one, kept free for documentation. They only make Windows name the address
/// it would send from.
const NOWHERE: [(&str, &str); 2] = [("0.0.0.0:0", "192.0.2.1:9"), ("[::]:0", "[2001:db8::1]:9")];

/// How things were at one moment.
struct Glimpse {
    time: SystemTime,
    addresses: Vec<IpAddr>,
}

impl Glimpse {
    fn now() -> Self {
        Self {
            time: SystemTime::now(),
            addresses: NOWHERE
                .iter()
                .filter_map(|&(from, to)| source(from, to))
                .collect(),
        }
    }
}

/// The address of this PC on the way to `to`. Connecting a UDP socket sends nothing.
fn source(from: &str, to: &str) -> Option<IpAddr> {
    let socket = UdpSocket::bind(from).ok()?;
    socket.connect(to).ok()?;
    Some(socket.local_addr().ok()?.ip())
}

/// Whether connections made before `now` can be trusted no more: far more time has passed than
/// was waited, or there is an address that was not there. Losing the network alone is left to
/// the connections to find out.
fn changed(before: &Glimpse, now: &Glimpse) -> bool {
    let slept = now
        .time
        .duration_since(before.time)
        .is_ok_and(|passed| passed > EVERY * 3);
    let moved = now
        .addresses
        .iter()
        .any(|address| !before.addresses.contains(address));
    slept || moved
}

/// Tells everyone waiting on `disturbed` when that happens, for as long as the sync runs.
pub(crate) async fn feel(disturbed: Arc<Notify>) {
    let mut before = Glimpse::now();
    loop {
        time::sleep(EVERY).await;
        let now = Glimpse::now();
        if changed(&before, &now) {
            tracing::info!("the PC slept or changed its network");
            disturbed.notify_waiters();
        }
        before = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glimpse(second: u64, addresses: &[&str]) -> Glimpse {
        Glimpse {
            time: SystemTime::UNIX_EPOCH + Duration::from_secs(second),
            addresses: addresses.iter().map(|a| a.parse().unwrap()).collect(),
        }
    }

    #[test]
    fn a_sleep_and_a_new_network_are_noticed_and_nothing_else() {
        let home = glimpse(100, &["10.0.0.2"]);

        assert!(!changed(&home, &glimpse(105, &["10.0.0.2"])));
        assert!(changed(&home, &glimpse(200, &["10.0.0.2"])), "slept");
        assert!(changed(&home, &glimpse(105, &["192.168.1.7"])), "moved");
        assert!(!changed(&home, &glimpse(105, &[])), "only lost");
        assert!(changed(&glimpse(100, &[]), &home), "back again");
    }
}
