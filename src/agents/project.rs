use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;

/// Names projects by their working directory and remembers the answers.
pub struct Projects {
    home: String,
    known: RefCell<HashMap<String, String>>,
}

impl Projects {
    pub fn new(home: &Path) -> Self {
        Self { home: home.to_string_lossy().into_owned(), known: RefCell::default() }
    }

    pub fn name(&self, folder: &str) -> String {
        if let Some(name) = self.known.borrow().get(folder) {
            return name.clone();
        }
        let name = name(folder, &self.home);
        self.known.borrow_mut().insert(folder.to_string(), name.clone());
        name
    }
}

fn name(folder: &str, home: &str) -> String {
    if folder.is_empty() {
        return "Unknown".to_string();
    }
    if folder.contains("/scratch-workspaces/") || folder.starts_with("/private/") || folder.starts_with("/tmp") {
        return "Scratch".to_string();
    }
    // Worktrees belong to the project they were cut from.
    let cut = ["/.claude/", "/.codex/", "/.git/"].iter().find_map(|mark| folder.split_once(mark)).map_or(folder, |(root, _)| root);
    let folder = Path::new(cut);
    let root = folder.ancestors().take_while(|path| *path != Path::new(home)).find(|path| path.join(".git").exists()).unwrap_or(folder);
    if root == Path::new(home) {
        return "Home".to_string();
    }
    root.file_name().map_or("Unknown".to_string(), |name| name.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::name;

    #[test]
    fn subfolders_and_worktrees_fold_into_their_project() {
        let home = tempfile::tempdir_in(".").unwrap();
        let home = home.path().canonicalize().unwrap();
        std::fs::create_dir_all(home.join("dev/app/.git")).unwrap();
        std::fs::create_dir_all(home.join("dev/app/src/ui")).unwrap();
        let read = |folder: &str| name(home.join(folder).to_str().unwrap(), home.to_str().unwrap());
        assert_eq!(read("dev/app/src/ui"), "app");
        assert_eq!(read("dev/app/.claude/worktrees/fix"), "app");
        assert_eq!(read("dev/plain"), "plain");
        assert_eq!(name(home.to_str().unwrap(), home.to_str().unwrap()), "Home");
        assert_eq!(name("/private/tmp/x", "/Users/me"), "Scratch");
    }
}
