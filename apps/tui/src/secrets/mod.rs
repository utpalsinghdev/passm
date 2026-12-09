use rand::Rng;

pub fn generate(length: usize) -> Result<String, String> {
    if !(1..=4096).contains(&length) {
        return Err("Choose a password length from 1 to 4096.".into());
    }
    let alphabet = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!#$%&*+-=?@^_~";
    let mut rng = rand::rng();
    Ok((0..length)
        .map(|_| char::from(alphabet[rng.random_range(0..alphabet.len())]))
        .collect())
}

pub fn totp(contents: &str) -> Result<String, String> {
    let uri = contents
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("otpauth://totp/"))
        .ok_or("This entry has no TOTP setup URI.")?;
    let totp = totp_rs::Totp::from_url_unchecked(uri)
        .map_err(|_| "Invalid TOTP setup URI.".to_string())?;
    if totp.step() == 0 || !(6..=8).contains(&totp.digits()) {
        return Err("TOTP requires a positive period and 6 to 8 digits.".into());
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| "The system clock is before the Unix epoch.".to_string())?;
    Ok(totp.generate(now.as_secs()).to_string())
}
