use std::process::Command;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecretKey {
    pub fingerprint: String,
    pub user_id: String,
}

pub fn list_secret_keys() -> Result<Vec<SecretKey>, String> {
    let program = std::env::var("PASSM_GPG_BIN").unwrap_or_else(|_| "gpg".to_string());
    let output = Command::new(&program)
        .args(["--list-secret-keys", "--with-colons"])
        .output()
        .map_err(|error| format!("could not run `{program}`: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(parse_secret_keys(&String::from_utf8_lossy(&output.stdout)))
}

fn parse_secret_keys(listing: &str) -> Vec<SecretKey> {
    let mut keys: Vec<SecretKey> = Vec::new();
    let mut awaiting_primary_fingerprint = false;
    for line in listing.lines() {
        let fields: Vec<&str> = line.split(':').collect();
        match fields.first().copied() {
            Some("sec") => awaiting_primary_fingerprint = true,
            Some("fpr") if awaiting_primary_fingerprint => {
                keys.push(SecretKey {
                    fingerprint: fields.get(9).unwrap_or(&"").to_string(),
                    user_id: String::new(),
                });
                awaiting_primary_fingerprint = false;
            }
            Some("uid") => {
                if let Some(key) = keys.last_mut().filter(|key| key.user_id.is_empty()) {
                    key.user_id = fields.get(9).unwrap_or(&"").to_string();
                }
            }
            _ => {}
        }
    }
    keys
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_primary_fingerprint_and_first_user_id() {
        let listing = "\
sec:u:255:22:C1D64BD15E38D4CF:1796747958:::u:::scESC:::+::ed25519:::0:
fpr:::::::::3DF6A5489C4374EE383E6043C1D64BD15E38D4CF:
uid:u::::1796747958::D28D::passm test <test@example.invalid>::::::::::0:
ssb:u:255:18:AAAA:1796747958::::::e:::+::cv25519::
fpr:::::::::8209410C5B226286CF95FA074CB161DB967726BA:
";
        assert_eq!(
            parse_secret_keys(listing),
            vec![SecretKey {
                fingerprint: "3DF6A5489C4374EE383E6043C1D64BD15E38D4CF".into(),
                user_id: "passm test <test@example.invalid>".into(),
            }]
        );
    }
}
