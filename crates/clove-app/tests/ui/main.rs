//! UI tests of the app, built as one program to keep `target` small.

#![allow(clippy::unwrap_used, reason = "a failing step fails the test")]

mod common;
mod servers;

mod addresses;
mod inbox;
mod mail;
mod reader;
mod shell;
mod sync;
