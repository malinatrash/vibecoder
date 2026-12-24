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
        Self { home: slashes(&home.to_string_lossy()), known: RefCell::default() }
    }

    pub fn name(&self, folder: &str) -> String {
        if let Some(name) = self.known.borrow().get(folder) {
            return name.clone();
        }
        let name = name(&slashes(folder), &self.home);
        self.known.borrow_mut().insert(folder.to_string(), name.clone());
        name
    }
}

// Windows paths work with forward slashes too, so everything below only knows those.
fn slashes(path: &str) -> String {
    path.replace('\\', "/")
}

fn name(folder: &str, home: &str) -> String {
    if folder.is_empty() {
        return "Unknown".to_string();
    }
    let temporary = ["/scratch-workspaces/", "/AppData/Local/Temp"].iter().any(|part| folder.contains(part));
    if temporary || folder.starts_with("/private/") || folder.starts_with("/tmp") {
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
    use super::{name, slashes};

    #[test]
    fn subfolders_and_worktrees_fold_into_their_project() {
        let home = tempfile::tempdir_in(".").unwrap();
        let home = std::path::absolute(home.path()).unwrap();
        std::fs::create_dir_all(home.join("dev/app/.git")).unwrap();
        std::fs::create_dir_all(home.join("dev/app/src/ui")).unwrap();
        let home = home.to_str().unwrap();
        let read = |folder: &str| name(&slashes(&format!("{home}/{folder}")), &slashes(home));
        assert_eq!(read("dev/app/src/ui"), "app");
        assert_eq!(read("dev/app/.claude/worktrees/fix"), "app");
        assert_eq!(read("dev/plain"), "plain");
        assert_eq!(name(&slashes(home), &slashes(home)), "Home");
        assert_eq!(name("/private/tmp/x", "/Users/me"), "Scratch");
        assert_eq!(name(&slashes(r"C:\Users\me\dev\api"), "C:/Users/me"), "api");
        assert_eq!(name(&slashes(r"C:\Users\me\AppData\Local\Temp\x"), "C:/Users/me"), "Scratch");
    }
}
