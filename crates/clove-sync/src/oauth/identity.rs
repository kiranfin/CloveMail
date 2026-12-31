//! Who signed in, as the id token of a login says it. Only shown to the user to explain why a
//! mailbox said no, never trusted for anything.

use serde::Deserialize;

#[derive(Deserialize)]
struct Claims {
    preferred_username: Option<String>,
    email: Option<String>,
}

/// The address in an id token, `None` if it names none or cannot be read.
pub(super) fn address_of(id_token: &str) -> Option<String> {
    let claims = decode(id_token.split('.').nth(1)?)?;
    let claims: Claims = serde_json::from_slice(&claims).ok()?;
    claims.preferred_username.or(claims.email)
}

/// Base64 in the alphabet of addresses and without padding, as tokens use it.
fn decode(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(text.len() * 3 / 4);
    let (mut held, mut bits) = (0_u32, 0);
    for sign in text.bytes() {
        let value = match sign {
            b'A'..=b'Z' => sign - b'A',
            b'a'..=b'z' => sign - b'a' + 26,
            b'0'..=b'9' => sign - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            _ => return None,
        };
        held = (held << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            // The shift leaves the next whole byte at the low end.
            bytes.push((held >> bits).to_le_bytes()[0]);
        }
    }
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sign_in_name_of_a_token_is_read() {
        // {"preferred_username":"jo@example.org","email":"other@example.org"}
        let token = "e30.eyJwcmVmZXJyZWRfdXNlcm5hbWUiOiJqb0BleGFtcGxlLm9yZyIsImVtYWlsIjoib3RoZXJAZXhhbXBsZS5vcmcifQ.sig";

        assert_eq!(address_of(token).as_deref(), Some("jo@example.org"));
    }

    #[test]
    fn a_token_that_cannot_be_read_names_nobody() {
        for token in ["", "one-part", "a.!!!.c", "a.e30.c"] {
            assert_eq!(address_of(token), None, "{token}");
        }
    }
}
