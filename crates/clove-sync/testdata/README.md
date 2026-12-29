Certificates for the fake IMAP server in the tests. They protect nothing: the server only runs
inside the test program, and the key of the test CA was thrown away after signing.

- `ca.pem`: the root that only the tests trust.
- `server.pem`, `server.key`: the server, valid for `127.0.0.1` only.
