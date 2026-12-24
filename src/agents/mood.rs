use crate::archive::{Event, Kind};

const SWEARS: [&str; 16] =
    ["fuck", "shit", "wtf", "damn", "bullshit", "бля", "хуй", "хуе", "хуё", "пизд", "нахуй", "нахуя", "ебан", "ебат", "ёбан", "сука"];
const THANKS: [&str; 7] = ["thanks", "thank", "thx", "please", "спасибо", "спс", "пожалуйста"];

/// Counts how the prompt was put, then forgets the prompt.
pub fn read(prompt: &Event, text: &str) -> Vec<Event> {
    let text = text.to_lowercase();
    let count = |stems: &[&str]| {
        text.split(|letter: char| !letter.is_alphabetic()).filter(|word| stems.iter().any(|stem| word.starts_with(stem))).count() as i64
    };
    [(Kind::Swear, count(&SWEARS)), (Kind::Thanks, count(&THANKS))]
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|(kind, count)| Event { key: format!("{}:{}", prompt.key, kind.code()), kind, added: count, ..prompt.clone() })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::Agent;

    #[test]
    fn whole_words_are_matched_by_stem() {
        let prompt = Event::new("k", Agent::Claude, Kind::Prompt, 0, "s", "p");
        let mood = read(&prompt, "Fucking hell, thanks. Applesauce please");
        assert_eq!(mood.iter().map(|event| (event.kind, event.added)).collect::<Vec<_>>(), [(Kind::Swear, 1), (Kind::Thanks, 2)]);
    }
}
