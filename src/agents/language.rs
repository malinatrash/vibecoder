use std::path::Path;

const GENERATED: [&str; 7] = [".pb.go", ".pb.gw.go", ".min.js", ".min.css", ".lock", "-lock.json", "go.sum"];
const VENDORED: [&str; 5] = ["node_modules", "vendor", "target", "dist", ".venv"];

/// The language of a file, or `None` for generated and vendored ones.
pub fn of(path: &str) -> Option<String> {
    if GENERATED.iter().any(|suffix| path.ends_with(suffix)) || path.split(['/', '\\']).any(|part| VENDORED.contains(&part)) {
        return None;
    }
    let extension = Path::new(path).extension().and_then(|extension| extension.to_str()).unwrap_or_default();
    Some(
        match extension.to_lowercase().as_str() {
            "go" => "Go",
            "rs" => "Rust",
            "py" => "Python",
            "ts" | "tsx" | "mts" => "TypeScript",
            "js" | "jsx" | "mjs" | "cjs" => "JavaScript",
            "swift" => "Swift",
            "kt" | "kts" => "Kotlin",
            "java" => "Java",
            "cs" => "C#",
            "c" | "h" => "C",
            "cpp" | "cc" | "hpp" => "C++",
            "rb" => "Ruby",
            "php" => "PHP",
            "svelte" => "Svelte",
            "vue" => "Vue",
            "html" | "htm" => "HTML",
            "css" | "scss" | "less" => "CSS",
            "sql" => "SQL",
            "sh" | "bash" | "zsh" => "Shell",
            "md" | "mdx" => "Markdown",
            "yml" | "yaml" => "YAML",
            "json" | "jsonl" => "JSON",
            "toml" => "TOML",
            "proto" => "Protobuf",
            "puml" => "PlantUML",
            "bpmn" | "xml" | "svg" => "XML",
            _ => "Other",
        }
        .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::of;

    #[test]
    fn generated_and_vendored_files_do_not_count() {
        assert_eq!(of("/a/main.go").as_deref(), Some("Go"));
        assert_eq!(of("/a/api.pb.go"), None);
        assert_eq!(of("/a/node_modules/x/index.js"), None);
        assert_eq!(of(r"C:\a\node_modules\x\index.js"), None);
        assert_eq!(of("/a/Makefile").as_deref(), Some("Other"));
    }
}
