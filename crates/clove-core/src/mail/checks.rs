//! What the provider found when it checked who sent a mail, as the spam filter needs it.

/// The result of the provider's checks (SPF, DKIM, DMARC).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Checks {
    /// Nothing failed, or the provider said nothing.
    #[default]
    Fine,
    /// A check of the sending server or of the signature failed.
    Failed,
    /// The address in "From" is not the sender's: DMARC failed.
    Forged,
}

impl Checks {
    /// Reads an `Authentication-Results` header. The caller passes only the topmost one, which
    /// the receiving provider wrote: any below it came with the mail and can claim anything.
    #[must_use]
    pub fn read(header: &str) -> Self {
        let header = header.to_ascii_lowercase();
        let results = header.split(';').filter_map(|part| {
            let (method, rest) = part.trim_start().split_once('=')?;
            let result = rest.split(|c: char| !c.is_ascii_alphabetic()).next()?;
            Some((method.trim_end(), result))
        });
        let results: Vec<_> = results.collect();
        let has = |method, result| results.contains(&(method, result));
        if has("dmarc", "fail") {
            Self::Forged
        // A mail can carry several signatures, and one that holds is enough.
        } else if has("spf", "fail") || (has("dkim", "fail") && !has("dkim", "pass")) {
            Self::Failed
        } else {
            Self::Fine
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_dmarc_check_means_a_forged_sender() {
        let header =
            "mx.example.org; spf=pass smtp.mailfrom=a@x; dkim=pass;\r\n dmarc=FAIL (p=none)";

        assert_eq!(Checks::read(header), Checks::Forged);
    }

    #[test]
    fn a_failed_server_or_signature_check_counts_as_failed() {
        for header in ["mx; spf=fail", "mx; dkim=fail header.d=x.org"] {
            assert_eq!(Checks::read(header), Checks::Failed, "{header}");
        }
    }

    #[test]
    fn anything_else_is_fine() {
        let fine = [
            "",
            "mx.example.org; none",
            "mx; spf=softfail; dkim=none",
            "mx; dkim=fail; dkim=pass; dmarc=pass",
            "spf=;;;= =fail",
        ];

        for header in fine {
            assert_eq!(Checks::read(header), Checks::Fine, "{header}");
        }
    }
}
