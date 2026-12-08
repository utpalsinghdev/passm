use std::path::{Path, PathBuf};

use super::EntryKind;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub kind: EntryKind,
}

impl Entry {
    pub fn folder(&self) -> &str {
        folder_of(&self.name)
    }

    pub fn leaf(&self) -> &str {
        leaf_of(&self.name)
    }
}

pub fn folder_of(name: &str) -> &str {
    name.rsplit_once('/').map(|(folder, _)| folder).unwrap_or("")
}

pub fn leaf_of(name: &str) -> &str {
    name.rsplit_once('/').map(|(_, leaf)| leaf).unwrap_or(name)
}

pub fn entry_file(root: &Path, name: &str) -> PathBuf {
    root.join(format!("{name}.gpg"))
}

pub fn scan(root: &Path) -> Vec<String> {
    let mut names = Vec::new();
    walk(root, root, &mut |path| {
        if path.extension().is_some_and(|ext| ext == "gpg") {
            if let Some(name) = relative_name(root, &path.with_extension("")) {
                names.push(name);
            }
        }
    });
    names.sort();
    names
}

pub fn scan_folders(root: &Path) -> Vec<String> {
    let mut folders = Vec::new();
    walk_dirs(root, root, &mut folders);
    folders.sort();
    folders
}

fn walk(root: &Path, dir: &Path, visit: &mut dyn FnMut(PathBuf)) {
    for path in visible_children(dir) {
        if path.is_dir() {
            walk(root, &path, visit);
        } else {
            visit(path);
        }
    }
}

fn walk_dirs(root: &Path, dir: &Path, folders: &mut Vec<String>) {
    for path in visible_children(dir) {
        if path.is_dir() {
            if let Some(name) = relative_name(root, &path) {
                folders.push(name);
            }
            walk_dirs(root, &path, folders);
        }
    }
}

fn visible_children(dir: &Path) -> Vec<PathBuf> {
    let Ok(read) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    read.filter_map(Result::ok)
        .filter(|item| !item.file_name().to_string_lossy().starts_with('.'))
        .map(|item| item.path())
        .collect()
}

fn relative_name(root: &Path, path: &Path) -> Option<String> {
    let relative = path.strip_prefix(root).ok()?;
    let parts: Vec<String> = relative
        .components()
        .map(|part| part.as_os_str().to_string_lossy().into_owned())
        .collect();
    Some(parts.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_nested_entries_and_skips_hidden_paths() {
        let root = tempfile::tempdir().unwrap();
        let base = root.path();
        std::fs::create_dir_all(base.join("work/dev")).unwrap();
        std::fs::create_dir_all(base.join(".git")).unwrap();
        std::fs::write(base.join(".gpg-id"), "key").unwrap();
        std::fs::write(base.join("email.gpg"), "").unwrap();
        std::fs::write(base.join("work/github.gpg"), "").unwrap();
        std::fs::write(base.join("work/dev/ssh.gpg"), "").unwrap();
        std::fs::write(base.join("work/notes.txt"), "").unwrap();
        std::fs::write(base.join(".git/hidden.gpg"), "").unwrap();

        assert_eq!(scan(base), vec!["email", "work/dev/ssh", "work/github"]);
        assert_eq!(scan_folders(base), vec!["work", "work/dev"]);
    }

    #[test]
    fn splits_folder_and_leaf() {
        assert_eq!(folder_of("work/dev/ssh"), "work/dev");
        assert_eq!(leaf_of("work/dev/ssh"), "ssh");
        assert_eq!(folder_of("email"), "");
        assert_eq!(leaf_of("email"), "email");
    }
}
