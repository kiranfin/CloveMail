//! One test for each kind.

use super::{Kind, kind_of};
use crate::mail::{Envelope, Mailbox};

fn kind(from: &str, subject: &str, list: bool, bulk: bool) -> Kind {
    let envelope = Envelope {
        from: Mailbox::new("", from),
        subject: subject.to_owned(),
        list: list.then(|| "list.example".to_owned()),
        ..Envelope::default()
    };
    kind_of(&envelope, bulk)
}

#[test]
fn notices_of_shared_work_are_collaboration_even_through_a_list() {
    for from in [
        "notifications@github.com",
        "jira@firma.atlassian.net",
        "drive-shares-noreply@google.com",
    ] {
        assert_eq!(kind(from, "Update", true, false), Kind::Collaboration);
    }
    let lookalike = kind("x@notgithub.com", "Update", false, false);
    assert_eq!(lookalike, Kind::Personal);
}

#[test]
fn a_person_is_personal() {
    let found = kind("anna.keller@example.net", "Route", false, false);

    assert_eq!(found, Kind::Personal);
}

#[test]
fn orders_deliveries_and_invoices_are_orders() {
    for subject in [
        "Deine Bestellung ist da",
        "Versandbestätigung",
        "Stromabrechnung 2026",
        "Your order has shipped",
        "Invoice 42",
    ] {
        let found = kind("noreply@shop.example", subject, false, true);

        assert_eq!(found, Kind::Orders, "{subject}");
    }
}

#[test]
fn lists_and_newsletters_are_newsletters() {
    let listed = kind("a@example.com", "Bestellungen im Verein", true, false);
    let bulk = kind("news@shop.example", "Angebote", false, true);

    assert_eq!((listed, bulk), (Kind::Newsletters, Kind::Newsletters));
}

#[test]
fn the_rest_is_other() {
    for from in ["noreply@portal.example", "service@bank.example"] {
        assert_eq!(kind(from, "Berechnung", false, false), Kind::Other);
    }
}
