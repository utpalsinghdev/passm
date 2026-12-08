use std::path::Path;

pub fn entry_names(root: &Path) -> Vec<String> {
    let mut names = Vec::new();
    collect(root, "", &mut names);
    names.sort();
    names
}

fn collect(dir: &Path, prefix: &str, names: &mut Vec<String>) {
    let Ok(children) = std::fs::read_dir(dir) else {
        return;
    };
    for child in children.filter_map(Result::ok) {
        let Some(file_name) = child.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if file_name.starts_with('.') {
            continue;
        }
        let Ok(file_type) = child.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            collect(&child.path(), &format!("{prefix}{file_name}/"), names);
        } else if let Some(stem) = file_name.strip_suffix(".gpg") {
            if !stem.is_empty() {
                names.push(format!("{prefix}{stem}"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_nested_entries_and_skips_hidden_paths() {
        let root = tempfile::tempdir().unwrap();
        let base = root.path();
        std::fs::create_dir_all(base.join("work/dev")).unwrap();
        std::fs::create_dir_all(base.join(".git/objects")).unwrap();
        std::fs::write(base.join(".gpg-id"), "key\n").unwrap();
        std::fs::write(base.join("bank.gpg"), "").unwrap();
        std::fs::write(base.join("work/github.gpg"), "").unwrap();
        std::fs::write(base.join("work/dev/ssh.gpg"), "").unwrap();
        std::fs::write(base.join("work/notes.txt"), "").unwrap();
        std::fs::write(base.join("work/.hidden.gpg"), "").unwrap();
        std::fs::write(base.join(".git/objects/stray.gpg"), "").unwrap();

        assert_eq!(
            entry_names(base),
            vec!["bank", "work/dev/ssh", "work/github"]
        );
    }
}
