//! How large a picture gets once it is decoded, read from its header alone. A file of a few
//! hundred bytes can ask for gigabytes, so this is asked before anything decodes it.

/// Pixels of all frames of a PNG, JPEG, GIF or WebP picture. `None` if the bytes are none of
/// these or their header cannot be read, and then the picture is not to be decoded.
#[must_use]
pub fn decoded_pixels(bytes: &[u8]) -> Option<u64> {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => png(bytes),
        [0xff, 0xd8, 0xff, ..] => jpeg(bytes),
        [b'G', b'I', b'F', b'8', ..] => gif(bytes),
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => webp(bytes),
        _ => None,
    }
}

/// Whether parts of a picture may let what is behind it through, as logos do. Told from its
/// header, so it can say yes for one that has no such part.
#[must_use]
pub fn may_be_see_through(bytes: &[u8]) -> bool {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => {
            let alpha = matches!(bytes.get(25), Some(4 | 6));
            let start = &bytes[..bytes.len().min(4096)];
            alpha || start.windows(4).any(|at| at == b"tRNS")
        }
        [b'G', b'I', b'F', b'8', ..] => bytes
            .windows(4)
            .any(|at| at[..3] == [0x21, 0xf9, 4] && at[3] & 1 == 1),
        [b'R', b'I', b'F', b'F', ..] => match bytes.get(12..16) {
            Some(b"VP8X") => bytes.get(20).is_some_and(|flags| flags & 0x10 != 0),
            chunk => chunk == Some(b"VP8L"),
        },
        _ => false,
    }
}

/// The number in `length` bytes from `at`, least significant first.
fn little(bytes: &[u8], at: usize, length: usize) -> Option<u64> {
    let part = bytes.get(at..at.checked_add(length)?)?;
    Some(part.iter().rev().fold(0, |all, &b| all << 8 | u64::from(b)))
}

/// The same with the most significant byte first.
fn big(bytes: &[u8], at: usize, length: usize) -> Option<u64> {
    let part = bytes.get(at..at.checked_add(length)?)?;
    Some(part.iter().fold(0, |all, &b| all << 8 | u64::from(b)))
}

fn png(bytes: &[u8]) -> Option<u64> {
    (bytes.get(12..16)? == b"IHDR").then_some(())?;
    Some(big(bytes, 16, 4)?.saturating_mul(big(bytes, 20, 4)?))
}

/// The size stands in the segment that starts the frame, behind the other segments.
fn jpeg(bytes: &[u8]) -> Option<u64> {
    let mut at = 2;
    loop {
        (*bytes.get(at)? == 0xff).then_some(())?;
        let marker = *bytes.get(at + 1)?;
        match marker {
            // Fill bytes before a marker.
            0xff => at += 1,
            // Markers without a length.
            0x01 | 0xd0..=0xd8 => at += 2,
            // The starts of frames, without the three markers between them that are none.
            0xc0..=0xcf if !matches!(marker, 0xc4 | 0xc8 | 0xcc) => {
                return Some(big(bytes, at + 5, 2)? * big(bytes, at + 7, 2)?);
            }
            0xd9 | 0xda => return None,
            _ => at += 2 + usize::try_from(big(bytes, at + 2, 2)?).ok()?,
        }
    }
}

/// Where the sub blocks that start at `at` end.
fn after_blocks(bytes: &[u8], mut at: usize) -> Option<usize> {
    loop {
        let length = usize::from(*bytes.get(at)?);
        at += 1 + length;
        if length == 0 {
            return Some(at);
        }
    }
}

/// How many bytes the color table takes that these flags announce.
fn table(flags: u8) -> usize {
    if flags & 0x80 == 0 {
        0
    } else {
        3 << ((flags & 7) + 1)
    }
}

/// Every frame is decoded onto the whole canvas and kept, so each one counts. A file that
/// breaks off counts with the frames before the break, as the decoder shows those.
fn gif(bytes: &[u8]) -> Option<u64> {
    let canvas = little(bytes, 6, 2)? * little(bytes, 8, 2)?;
    let mut at = 13 + table(*bytes.get(10)?);
    let mut all = 0_u64;
    let mut frame = || {
        match *bytes.get(at)? {
            // An extension: its mark, its kind and its blocks.
            b'!' => at = after_blocks(bytes, at + 2)?,
            b',' => {
                let own = little(bytes, at + 5, 2)? * little(bytes, at + 7, 2)?;
                all = all.saturating_add(own.max(canvas));
                let data = at + 10 + table(*bytes.get(at + 9)?);
                // One byte before the blocks says how they are packed.
                at = after_blocks(bytes, data + 1)?;
            }
            _ => return None,
        }
        Some(())
    };
    while frame().is_some() {}
    Some(all.max(canvas))
}

fn webp(bytes: &[u8]) -> Option<u64> {
    let (mut at, mut canvas, mut frames) = (12, None, 0_u64);
    while let Some(kind) = bytes.get(at..at + 4) {
        let length = usize::try_from(little(bytes, at + 4, 4)?).ok()?;
        let data = at + 8;
        let size = match kind {
            b"VP8X" => Some((little(bytes, data + 4, 3)? + 1) * (little(bytes, data + 7, 3)? + 1)),
            b"VP8 " => {
                let side = |from| little(bytes, from, 2).map(|n| n & 0x3fff);
                Some(side(data + 6)? * side(data + 8)?)
            }
            b"VP8L" => {
                let packed = little(bytes, data + 1, 4)?;
                Some(((packed & 0x3fff) + 1) * ((packed >> 14 & 0x3fff) + 1))
            }
            _ => None,
        };
        canvas = canvas.max(size);
        frames += u64::from(kind == b"ANMF");
        // Chunks of an odd length are filled up to the next even one.
        at = data.checked_add(length)?.checked_add(length & 1)?;
    }
    Some(canvas?.saturating_mul(frames.max(1)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_of(wide: u32, high: u32) -> Vec<u8> {
        let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
        bytes.extend(wide.to_be_bytes());
        bytes.extend(high.to_be_bytes());
        bytes
    }

    fn gif_of(wide: u16, high: u16, frames: usize) -> Vec<u8> {
        let mut bytes = b"GIF89a".to_vec();
        bytes.extend(wide.to_le_bytes());
        bytes.extend(high.to_le_bytes());
        bytes.extend([0, 0, 0]);
        for _ in 0..frames {
            bytes.extend([b'!', 0xf9, 4, 0, 0, 0, 0, 0]);
            bytes.extend([b',', 0, 0, 0, 0, 1, 0, 1, 0, 0, 2, 2, 0x44, 1, 0]);
        }
        bytes.push(b';');
        bytes
    }

    #[test]
    fn a_tiny_file_says_how_large_it_gets() {
        assert_eq!(
            decoded_pixels(&png_of(100_000, 100_000)),
            Some(10_000_000_000)
        );
        assert_eq!(decoded_pixels(&gif_of(600, 400, 50)), Some(12_000_000));
        assert_eq!(decoded_pixels(&gif_of(600, 400, 0)), Some(240_000));
    }

    #[test]
    fn jpeg_and_webp_are_read_too() {
        let jpeg = [
            0xff, 0xd8, 0xff, 0xe0, 0, 4, 0, 0, 0xff, 0xc2, 0, 11, 8, 0x0b, 0xb8, 0x0f, 0xa0, 1,
        ];
        assert_eq!(decoded_pixels(&jpeg), Some(3000 * 4000));

        let mut webp = b"RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0\0\0\0\0".to_vec();
        webp.extend([0x57, 0x02, 0, 0x8f, 0x01, 0]);
        for _ in 0..3 {
            webp.extend(b"ANMF\0\0\0\0");
        }
        assert_eq!(decoded_pixels(&webp), Some(600 * 400 * 3));
    }

    #[test]
    fn only_pictures_with_holes_are_see_through() {
        let mut png = png_of(2, 2);
        png.resize(25, 0);
        for (kind, holes) in [(2, false), (6, true)] {
            png.push(kind);
            assert_eq!(may_be_see_through(&png), holes, "{kind}");
            png.pop();
        }
        assert!(!may_be_see_through(&gif_of(2, 2, 1)));
        assert!(!may_be_see_through(b"\xff\xd8\xff"));
    }

    #[test]
    fn what_cannot_be_read_has_no_size() {
        for bytes in [&b""[..], b"<svg/>", b"\x89PNG", b"\xff\xd8\xff", b"GIF89a"] {
            assert_eq!(decoded_pixels(bytes), None, "{bytes:?}");
        }
        assert_eq!(decoded_pixels(b"RIFF\0\0\0\0WEBP"), None);
    }
}
