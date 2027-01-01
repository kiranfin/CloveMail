//! UI tests of the app, built as one program to keep `target` small.

#![allow(clippy::unwrap_used, reason = "a failing step fails the test")]

mod actions;
mod common;
mod releases;
mod servers;

mod addresses;
mod answer;
mod arranging;
mod attachments;
mod compose;
mod design;
mod drafts;
mod emptying;
mod expired;
mod folders;
mod glance;
mod inbox;
mod keyboard;
mod later;
mod look;
mod mail;
mod microsoft;
mod modals;
mod motion;
mod moving;
mod notifications;
mod paging;
mod pictures;
mod providers;
mod reader;
mod recipients;
mod rules;
mod search;
mod send;
mod sender;
mod settings;
mod shell;
mod spam;
mod start;
mod sync;
mod updates;
mod why;
