mod generator;
mod totp;

pub use generator::{generate_password, GeneratorOptions};
pub use totp::{current_code, find_setup_uri, TotpSetup};

pub fn first_line(contents: &str) -> &str {
    contents.lines().next().unwrap_or("")
}

pub fn replace_first_line(contents: &str, password: &str) -> String {
    match contents.split_once('\n') {
        Some((_, rest)) => format!("{password}\n{rest}"),
        None => format!("{password}\n"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_only_the_password_line() {
        assert_eq!(replace_first_line("old\nuser: me\n", "new"), "new\nuser: me\n");
        assert_eq!(replace_first_line("old", "new"), "new\n");
        assert_eq!(first_line("pw\nmeta"), "pw");
    }
}
