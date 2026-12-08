use totp_rs::Totp;

const SCHEME: &str = "otpauth://totp/";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TotpSetup {
    pub uri: String,
    pub suggested_name: String,
}

impl TotpSetup {
    pub fn parse(text: &str) -> Option<TotpSetup> {
        let uri = text.trim();
        if !uri.starts_with(SCHEME) {
            return None;
        }
        let totp = Totp::from_url_unchecked(uri).ok()?;
        Some(TotpSetup {
            uri: uri.to_string(),
            suggested_name: suggested_name(totp.issuer(), totp.account_name()),
        })
    }
}

pub fn find_setup_uri(contents: &str) -> Option<&str> {
    contents.lines().map(str::trim).find(|line| line.starts_with(SCHEME))
}

pub fn current_code(contents: &str) -> Result<String, String> {
    let uri = find_setup_uri(contents).ok_or("this entry has no otpauth:// setup URI")?;
    let totp = Totp::from_url_unchecked(uri).map_err(|error| format!("invalid TOTP setup URI: {error}"))?;
    Ok(totp.generate_current().to_string())
}

fn suggested_name(issuer: Option<&str>, account: &str) -> String {
    let clean = |part: &str| {
        part.trim()
            .chars()
            .map(|character| if character == '/' || character.is_whitespace() { '-' } else { character })
            .collect::<String>()
    };
    let account = clean(account);
    match issuer.map(clean).filter(|issuer| !issuer.is_empty()) {
        Some(issuer) if account.is_empty() => format!("totp/{issuer}"),
        Some(issuer) => format!("totp/{issuer}/{account}"),
        None if account.is_empty() => "totp/account".to_string(),
        None => format!("totp/{account}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const URI: &str = "otpauth://totp/GitHub:octo%40example.com?secret=JBSWY3DPEHPK3PXP&issuer=GitHub";

    #[test]
    fn suggests_an_entry_name_from_the_account() {
        let setup = TotpSetup::parse(&format!("  {URI}\n")).unwrap();
        assert_eq!(setup.suggested_name, "totp/GitHub/octo@example.com");
        assert!(TotpSetup::parse("hunter2").is_none());
    }

    #[test]
    fn generates_a_six_digit_code_instead_of_the_uri() {
        let code = current_code(&format!("{URI}\n")).unwrap();
        assert_eq!(code.len(), 6);
        assert!(code.chars().all(|character| character.is_ascii_digit()));
    }
}
