//! IMAP writes folder names in its own form of UTF-7 (RFC 3501, section 5.1.3), so that
//! umlauts survive servers that only know ASCII.

/// The letters of the Base64 that IMAP uses, with `,` in place of `/`.
const DIGITS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+,";

/// The name as a person reads it. What is not valid stays as it is written, since a server
/// may also send names in plain UTF-8.
#[must_use]
pub fn decode_folder_name(wire: &str) -> String {
    let mut name = String::new();
    let mut rest = wire;
    while let Some((plain, shifted)) = rest.split_once('&') {
        name.push_str(plain);
        let Some((encoded, after)) = shifted.split_once('-') else {
            name.push('&');
            rest = shifted;
            continue;
        };
        if let Some(text) = decode_run(encoded) {
            name.push_str(&text);
        } else {
            name.push('&');
            name.push_str(encoded);
            name.push('-');
        }
        rest = after;
    }
    name.push_str(rest);
    name
}

/// What stands between `&` and `-`, `None` if it is broken. Nothing at all means `&`.
fn decode_run(encoded: &str) -> Option<String> {
    if encoded.is_empty() {
        return Some("&".to_owned());
    }
    let (mut bits, mut filled) = (0_u32, 0);
    let mut units = Vec::new();
    for letter in encoded.bytes() {
        let digit = DIGITS.iter().position(|&known| known == letter)?;
        bits = (bits << 6) | u32::try_from(digit).ok()?;
        filled += 6;
        if filled >= 16 {
            filled -= 16;
            units.push(u16::try_from(bits >> filled).ok()?);
            bits &= (1 << filled) - 1;
        }
    }
    // Only the padding may be left over, and it is zero.
    if filled >= 6 || bits != 0 {
        return None;
    }
    String::from_utf16(&units).ok()
}

/// The name as the server takes it.
#[must_use]
pub fn encode_folder_name(name: &str) -> String {
    let mut wire = String::new();
    let mut run = Vec::new();
    for letter in name.chars() {
        if matches!(letter, ' '..='~') {
            encode_run(&mut run, &mut wire);
            wire.push(letter);
            if letter == '&' {
                wire.push('-');
            }
        } else {
            run.extend_from_slice(letter.encode_utf16(&mut [0; 2]));
        }
    }
    encode_run(&mut run, &mut wire);
    wire
}

/// Writes the collected letters as one run, if there are any.
fn encode_run(run: &mut Vec<u16>, wire: &mut String) {
    if run.is_empty() {
        return;
    }
    let (mut bits, mut filled) = (0_u32, 0);
    let digit = |six: u32| char::from(DIGITS[(six & 63) as usize]);
    wire.push('&');
    for unit in run.drain(..) {
        bits = (bits << 16) | u32::from(unit);
        filled += 16;
        while filled >= 6 {
            filled -= 6;
            wire.push(digit(bits >> filled));
        }
        bits &= (1 << filled) - 1;
    }
    if filled > 0 {
        wire.push(digit(bits << (6 - filled)));
    }
    wire.push('-');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn umlauts_ampersands_and_other_scripts_go_both_ways() {
        for (name, wire) in [
            ("Entwürfe", "Entw&APw-rfe"),
            ("Gelöschte Objekte", "Gel&APY-schte Objekte"),
            ("R&D", "R&-D"),
            ("Ö", "&ANY-"),
            ("日本語", "&ZeVnLIqe-"),
            ("📁 neu", "&2D3cwQ- neu"),
            ("INBOX/Reisen", "INBOX/Reisen"),
        ] {
            assert_eq!(encode_folder_name(name), wire);
            assert_eq!(decode_folder_name(wire), name);
        }
    }

    #[test]
    fn broken_names_stay_as_they_are_written() {
        for wire in [
            "a&", "a&b", "&A-", "&!!!-", "&APw", "&2D0-", "&AP8AA-", "Üblich",
        ] {
            assert_eq!(decode_folder_name(wire), wire);
        }
        assert_eq!(decode_folder_name("&!-&APw-"), "&!-ü");
    }
}
