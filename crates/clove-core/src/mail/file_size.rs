//! How large a file is, in the words of a list of attachments.

const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];

/// `bytes` rounded to what a person wants to know, with `decimal` as the decimal sign.
#[must_use]
pub fn file_size(bytes: u64, decimal: char) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut unit = 0;
    let mut size = bytes / 102;
    // Counted in tenths, so that no rounding of fractions is involved.
    while size >= 10_240 && unit + 1 < UNITS.len() {
        size /= 1024;
        unit += 1;
    }
    let (whole, tenth) = (size / 10, size % 10);
    if unit == 0 || whole >= 100 || tenth == 0 {
        format!("{whole} {}", UNITS[unit])
    } else {
        format!("{whole}{decimal}{tenth} {}", UNITS[unit])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_said_in_the_unit_that_fits() {
        assert_eq!(file_size(5, ','), "5 B");
        assert_eq!(file_size(219_136, ','), "214 KB");
        assert_eq!(file_size(1_468_006, ','), "1,4 MB");
        assert_eq!(file_size(3 * 1024 * 1024 * 1024, '.'), "3 GB");
    }
}
