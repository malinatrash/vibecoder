//! Just enough shell to tell a command that ran from the same words inside a text.

use std::iter::Peekable;
use std::str::Chars;

const PREFIXES: [&str; 10] = ["sudo", "time", "env", "command", "exec", "then", "do", "else", "!", "{"];

#[derive(Default)]
struct Command {
    words: Vec<String>,
    target: Option<String>,
    lines: i64,
}

/// The commits, pushes and pull requests a script makes, in order.
pub fn ships(script: &str) -> Vec<&'static str> {
    split(script).iter().flat_map(|command| shipped(&command.words)).collect()
}

/// The files a script writes out of heredocs, with their line counts.
pub fn writes(script: &str) -> Vec<(String, i64)> {
    let written = split(script).into_iter().filter(|command| command.lines > 0);
    written.filter_map(|command| Some((command.target.or_else(|| tee(&command.words))?, command.lines))).collect()
}

fn shipped(words: &[String]) -> Vec<&'static str> {
    let skipped = words.iter().take_while(|word| PREFIXES.contains(&word.as_str()) || is_assignment(word)).count();
    let words: Vec<&str> = words[skipped..].iter().map(String::as_str).collect();
    let Some((program, arguments)) = words.split_first() else { return Vec::new() };
    if arguments.contains(&"--dry-run") {
        return Vec::new();
    }
    match (program.rsplit('/').next().unwrap_or_default(), arguments) {
        ("git", _) => match subcommand(arguments) {
            Some("commit") => vec!["commit"],
            Some("push") => vec!["push"],
            _ => Vec::new(),
        },
        ("gh", ["pr", "create", ..]) | ("glab", ["mr", "create", ..]) => vec!["pr"],
        ("sh" | "bash" | "zsh", [flags, script, ..]) if flags.starts_with('-') && flags.ends_with('c') => ships(script),
        _ => Vec::new(),
    }
}

// `-C` and `-c` are the options of git that take a separate value.
fn subcommand<'a>(arguments: &[&'a str]) -> Option<&'a str> {
    let mut arguments = arguments.iter();
    while let Some(argument) = arguments.next() {
        match *argument {
            "-C" | "-c" => _ = arguments.next(),
            option if option.starts_with('-') => {}
            command => return Some(command),
        }
    }
    None
}

fn tee(words: &[String]) -> Option<String> {
    let (program, arguments) = words.split_first()?;
    arguments.iter().find(|argument| program == "tee" && !argument.starts_with('-')).cloned()
}

fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| !name.is_empty() && name.chars().all(|letter| letter.is_alphanumeric() || letter == '_'))
}

fn split(script: &str) -> Vec<Command> {
    let mut letters = script.chars().peekable();
    let mut commands = vec![Command::default()];
    let mut heredocs: Vec<(usize, String)> = Vec::new();
    while let Some(letter) = letters.peek().copied() {
        let current = commands.len() - 1;
        match letter {
            '\n' => {
                letters.next();
                for (owner, tag) in heredocs.drain(..) {
                    commands[owner].lines += body(&mut letters, &tag);
                }
                commands.push(Command::default());
            }
            ';' | '&' | '|' | '(' | ')' => {
                letters.next();
                commands.push(Command::default());
            }
            '#' => while letters.next_if(|letter| *letter != '\n').is_some() {},
            '<' => {
                let arrows = std::iter::from_fn(|| letters.next_if_eq(&'<')).count();
                letters.next_if_eq(&'-');
                let word = operand(&mut letters);
                if arrows == 2 {
                    heredocs.push((current, word));
                }
            }
            '>' => {
                while letters.next_if_eq(&'>').is_some() {}
                let duplicate = letters.next_if_eq(&'&').is_some();
                let word = operand(&mut letters);
                if !duplicate {
                    commands[current].target = Some(word);
                }
            }
            letter if letter.is_whitespace() => _ = letters.next(),
            _ => {
                let word = word(&mut letters);
                commands[current].words.push(word);
            }
        }
    }
    commands
}

fn operand(letters: &mut Peekable<Chars>) -> String {
    while letters.next_if(|letter| *letter == ' ' || *letter == '\t').is_some() {}
    word(letters)
}

// One word with its quotes taken off.
fn word(letters: &mut Peekable<Chars>) -> String {
    let mut word = String::new();
    while let Some(letter) = letters.next_if(|letter| !letter.is_whitespace() && !";&|()<>".contains(*letter)) {
        match letter {
            '\\' => word.extend(letters.next().filter(|escaped| *escaped != '\n')),
            '\'' => word.extend(letters.by_ref().take_while(|quoted| *quoted != '\'')),
            '"' => {
                while let Some(quoted) = letters.next().filter(|quoted| *quoted != '"') {
                    match quoted {
                        '\\' => word.extend(letters.next()),
                        _ => word.push(quoted),
                    }
                }
            }
            _ => word.push(letter),
        }
    }
    word
}

fn body(letters: &mut Peekable<Chars>, tag: &str) -> i64 {
    let mut lines = 0;
    while letters.peek().is_some() {
        let line: String = letters.by_ref().take_while(|letter| *letter != '\n').collect();
        if line.trim() == tag {
            break;
        }
        lines += 1;
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::{ships, writes};

    #[test]
    fn only_commands_that_run_ship_something() {
        assert_eq!(ships("cd app && git add -A && git commit -m 'one; two' && git push"), ["commit", "push"]);
        assert_eq!(ships("git -C \"my app\" -c user.name=me commit -m x\nGIT_EDITOR=true git commit --amend"), ["commit", "commit"]);
        assert_eq!(ships("/bin/zsh -lc \"git commit -m \\\"it's done\\\" && gh pr create --fill\""), ["commit", "pr"]);
        assert_eq!(ships("grep 'git commit' notes.md; echo git push; c=$(git commit-tree x); git push --dry-run"), [""; 0]);
        assert_eq!(ships("cat > a.md <<'END'\ngit commit -m x\nEND\n# git push\nls 2>&1"), [""; 0]);
    }

    #[test]
    fn heredocs_that_land_in_a_file_count_as_writing() {
        let script = "cat > src/a.rs <<'E' && ls\nfn a() {}\nfn b() {}\nE\ncat <<X | tee -a b.py\n1\nX\npython3 - <<E\nprint(1)\nE\ntee c.go <<E\nx\nE\n";
        assert_eq!(writes(script), [("src/a.rs".into(), 2), ("c.go".into(), 1)]);
    }
}
