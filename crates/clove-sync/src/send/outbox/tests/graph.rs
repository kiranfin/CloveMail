//! A Microsoft account whose server for sending refuses the login sends through Graph.

use clove_core::mail::{SendWay, SignIn};

use super::*;
use crate::{Provider, TokenKeeper, fake_server::graph};

/// An account that signs in at Microsoft, with the fake server for sending.
async fn desk(fault: Fault) -> (Desk, Arc<Mutex<Mailroom>>) {
    let (port, room) = smtp::start(Mood::Direct, fault).await;
    let mut desk = Desk::new(port, Tls::Direct);
    desk.account.settings.sign_in = SignIn::Microsoft;
    desk.scratch.store().update_account(&desk.account).unwrap();
    (desk, room)
}

/// A login with `token` for the mail servers and `graph` for the Graph at `api`.
fn signed_in(token: &str, graph: Option<&str>, api: &str) -> Proof {
    let mut provider = Provider::microsoft("unused");
    api.clone_into(&mut provider.graph);
    let account = account(993, Tls::Direct);
    let keeper = TokenKeeper::holding_both(token, graph, provider, account);
    Proof::Login(Arc::new(keeper))
}

async fn send(desk: &Desk, proof: Proof) {
    let around = surroundings(&desk.scratch.database(), connector(PATIENCE));
    let senders = Senders::default();
    senders.know(desk.account.clone(), proof);
    send_due(&around, &senders).await.unwrap();
}

fn way(desk: &Desk) -> SendWay {
    desk.scratch.store().send_way(desk.account.id).unwrap()
}

#[tokio::test]
async fn a_refused_login_switches_to_graph_and_the_mail_goes_once() {
    let (desk, room) = desk(Fault::Nothing).await;
    let (api, requests) = graph::start(Some("202 Accepted")).await;
    let (id, _) = desk.queue(&desk.draft("Hallo"));

    send(&desk, signed_in("not taken", Some("graph-1"), &api)).await;

    assert_eq!(desk.state(id), State::Sent);
    assert_eq!(way(&desk), SendWay::Graph);
    assert_eq!(room.lock().unwrap().mails.len(), 0);
    let requests = requests.lock().unwrap();
    let (head, body) = &requests[0];
    assert_eq!(requests.len(), 1);
    assert!(head.starts_with("POST /me/sendMail "), "{head}");
    let head = head.to_ascii_lowercase();
    assert!(head.contains("authorization: bearer graph-1"));
    assert!(head.contains("content-type: text/plain"));
    // "Bcc: " in base64: the blind copies lead the mail.
    assert!(body.starts_with("QmNjOiB"), "{body}");
}

#[tokio::test]
async fn an_account_that_switched_does_not_ask_its_server_again() {
    let (desk, room) = desk(Fault::Nothing).await;
    let mut store = desk.scratch.store();
    store.set_send_way(desk.account.id, SendWay::Graph).unwrap();
    let (api, requests) = graph::start(Some("202 Accepted")).await;
    let (id, _) = desk.queue(&desk.draft("Hallo"));

    send(&desk, signed_in("mail-1", Some("graph-1"), &api)).await;

    assert_eq!(desk.state(id), State::Sent);
    assert_eq!(requests.lock().unwrap().len(), 1);
    assert_eq!(room.lock().unwrap().heard.len(), 0);
}

#[tokio::test]
async fn a_failure_after_the_login_does_not_switch() {
    let (desk, _) = desk(Fault::RejectText).await;
    let (api, requests) = graph::start(Some("202 Accepted")).await;
    let (id, _) = desk.queue(&desk.draft("Hallo"));

    send(&desk, signed_in("access-1", Some("graph-1"), &api)).await;

    assert_ne!(way(&desk), SendWay::Graph);
    assert_ne!(desk.state(id), State::Sent);
    assert!(requests.lock().unwrap().is_empty());
}

#[tokio::test]
async fn without_the_permission_the_mail_waits_for_the_user() {
    let (desk, _) = desk(Fault::Nothing).await;
    let (api, requests) = graph::start(Some("403 Forbidden")).await;
    let (id, _) = desk.queue(&desk.draft("Hallo"));

    send(&desk, signed_in("not taken", Some("graph-1"), &api)).await;

    assert_eq!(desk.state(id), State::Failed(Failure::Permission));
    assert_eq!(requests.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn a_line_that_breaks_after_the_request_leaves_it_open() {
    let (desk, _) = desk(Fault::Nothing).await;
    let (api, _) = graph::start(None).await;
    let (id, _) = desk.queue(&desk.draft("Hallo"));

    send(&desk, signed_in("not taken", Some("graph-1"), &api)).await;

    assert_eq!(desk.state(id), State::Unknown);
}
