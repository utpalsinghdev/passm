use std::ffi::{OsStr, OsString};
use std::path::Path;

pub fn encode(native: &OsStr) -> Option<String> {
    let mut name = String::new();
    for chunk in native_bytes(native)?.utf8_chunks() {
        for character in chunk.valid().chars() {
            if character == '\\' {
                name.push_str("\\\\");
            } else if character.is_control() {
                for byte in character.encode_utf8(&mut [0; 4]).bytes() {
                    name.push_str(&format!("\\x{byte:02x}"));
                }
            } else {
                name.push(character);
            }
        }
        for byte in chunk.invalid() {
            name.push_str(&format!("\\x{byte:02x}"));
        }
    }
    Some(name)
}

pub fn printable_path(path: &Path) -> String {
    encode(path.as_os_str())
        .or_else(|| encode(OsStr::new(path.to_string_lossy().as_ref())))
        .unwrap_or_default()
}

pub fn decode(name: &str) -> OsString {
    let mut bytes = Vec::with_capacity(name.len());
    let mut rest = name.as_bytes();
    while let Some((&byte, tail)) = rest.split_first() {
        rest = tail;
        if byte != b'\\' {
            bytes.push(byte);
        } else if let Some((b'\\', tail)) = rest.split_first() {
            bytes.push(b'\\');
            rest = tail;
        } else if let Some(value) = rest
            .get(1..3)
            .filter(|_| rest.first() == Some(&b'x'))
            .and_then(|hex| std::str::from_utf8(hex).ok())
            .and_then(|hex| u8::from_str_radix(hex, 16).ok())
        {
            bytes.push(value);
            rest = &rest[3..];
        } else {
            bytes.push(byte);
        }
    }
    native_from_bytes(bytes)
}

#[cfg(unix)]
fn native_bytes(native: &OsStr) -> Option<&[u8]> {
    use std::os::unix::ffi::OsStrExt;
    Some(native.as_bytes())
}

#[cfg(not(unix))]
fn native_bytes(native: &OsStr) -> Option<&[u8]> {
    native.to_str().map(str::as_bytes)
}

#[cfg(unix)]
fn native_from_bytes(bytes: Vec<u8>) -> OsString {
    use std::os::unix::ffi::OsStringExt;
    OsString::from_vec(bytes)
}

#[cfg(not(unix))]
fn native_from_bytes(bytes: Vec<u8>) -> OsString {
    String::from_utf8_lossy(&bytes).into_owned().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_ordinary_names_as_they_are() {
        assert_eq!(encode(OsStr::new("work/github")).unwrap(), "work/github");
        assert_eq!(encode(OsStr::new("café/日本")).unwrap(), "café/日本");
    }

    #[test]
    fn escapes_backslashes_so_every_name_decodes_back() {
        let name = encode(OsStr::new("odd\\x41\\name")).unwrap();
        assert_eq!(name, "odd\\\\x41\\\\name");
        assert_eq!(decode(&name), OsStr::new("odd\\x41\\name"));
    }

    #[test]
    fn escapes_control_characters_so_they_never_reach_the_terminal() {
        let native = OsStr::new("work/\u{1b}]0;x\u{7}\tbank\u{9b}");
        let name = encode(native).unwrap();
        assert_eq!(name, "work/\\x1b]0;x\\x07\\x09bank\\xc2\\x9b");
        assert!(!name.chars().any(char::is_control));
        assert_eq!(decode(&name), native);
    }

    #[test]
    fn prints_paths_with_the_same_escapes_as_names() {
        let path = Path::new("/tmp/store/\u{1b}[31mred\tfolder");
        assert_eq!(printable_path(path), "/tmp/store/\\x1b[31mred\\x09folder");
    }

    #[cfg(unix)]
    #[test]
    fn escapes_bytes_that_are_not_utf8() {
        use std::os::unix::ffi::OsStrExt;

        let native = OsStr::from_bytes(b"caf\xe9/\xff\xfebank");
        let name = encode(native).unwrap();
        assert_eq!(name, "caf\\xe9/\\xff\\xfebank");
        assert_eq!(decode(&name), native);
        assert_ne!(name, encode(OsStr::new("caf\\xe9/\\xff\\xfebank")).unwrap());
    }
}
