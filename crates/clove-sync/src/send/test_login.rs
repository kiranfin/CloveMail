//! The connection test of the server for sending: it logs in and out, and nothing is sent.

use clove_core::mail::{AccountSettings, Server};
use secrecy::SecretString;
use tokio::{runtime, time};

use super::smtp::connect;
use crate::{ConnectError, Connector};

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
        password: &SecretString,
    ) -> Result<(), ConnectError> {
        let runtime = runtime::Builder::new_current_thread().enable_all().build();
        let runtime = runtime.map_err(|error| ConnectError::Unreachable(error.kind()))?;
        runtime.block_on(async {
            let mut line = connect(self, account, server, password).await?;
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
            Mood, PASSWORD,
            smtp::{self, Fault},
        },
        testing::{account, connector},
    };

    /// Asks a fake server from a thread of its own, as the window does.
    fn asked(password: &'static str) -> (Result<(), ConnectError>, bool) {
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
        let answer = connector.check_sending(&account, &account.server, &password.into());
        let sent = room.lock().unwrap().heard("MAIL");
        (answer, sent)
    }

    #[test]
    fn the_login_is_tried_and_nothing_is_sent() {
        assert_eq!(asked(PASSWORD), (Ok(()), false));
        assert_eq!(asked("wrong"), (Err(ConnectError::Rejected), false));
    }
}
