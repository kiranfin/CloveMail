//! The connection test of the server for sending: it logs in and out, and nothing is sent.

use clove_core::mail::{AccountSettings, Server};
use tokio::{runtime, time};

use super::smtp::connect;
use crate::{ConnectError, Connector, Proof};

impl Connector {
    /// Logs in at the server for sending and out again. Blocks until then, so it is for a
    /// thread that may wait.
    ///
    /// # Errors
    ///
    /// Says which step failed, see [`ConnectError`].
    pub fn check_sending(
        &self,
        account: &AccountSettings,
        server: &Server,
        proof: &Proof,
    ) -> Result<(), ConnectError> {
        let runtime = runtime::Builder::new_current_thread().enable_all().build();
        let runtime = runtime.map_err(|error| ConnectError::Unreachable(error.kind()))?;
        runtime.block_on(async {
            let mut line = connect(self, account, server, proof).await?;
            // The login is what was asked about; how the goodbye goes changes nothing.
            if time::timeout(self.patience(), line.quit()).await.is_err() {
                tracing::info!("no goodbye from the server");
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use std::{sync::mpsc, thread, time::Duration};

    use clove_core::mail::Tls;

    use super::*;
    use crate::{
        fake_server::{
            Mood, PASSWORD, TOKEN,
            smtp::{self, Fault},
        },
        testing::{account, connector, login},
    };

    /// Asks a fake server from a thread of its own, as the window does.
    fn asked(proof: &Proof) -> (Result<(), ConnectError>, bool) {
        let (told, port) = mpsc::channel();
        // The server runs on a thread of its own, which ends with the test program.
        thread::spawn(move || {
            let runtime = runtime::Builder::new_current_thread().enable_all().build();
            runtime.unwrap().block_on(async {
                told.send(smtp::start(Mood::Direct, Fault::Nothing).await)
                    .unwrap();
                std::future::pending::<()>().await;
            });
        });
        let (port, room) = port.recv().unwrap();
        let account = account(port, Tls::Direct);
        let connector = connector(Duration::from_secs(5));
        let answer = connector.check_sending(&account, &account.server, proof);
        let sent = room.lock().unwrap().heard("MAIL");
        (answer, sent)
    }

    #[test]
    fn the_login_is_tried_and_nothing_is_sent() {
        assert_eq!(asked(&PASSWORD.into()), (Ok(()), false));
        assert_eq!(asked(&"wrong".into()), (Err(ConnectError::Rejected), false));
    }

    #[test]
    fn a_login_token_is_tried_with_xoauth2() {
        assert_eq!(asked(&login(TOKEN)), (Ok(()), false));
        assert_eq!(asked(&login("old")), (Err(ConnectError::Rejected), false));
    }
}
