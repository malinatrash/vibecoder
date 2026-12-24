use chrono::{DateTime, Local, NaiveDate};

/// 1,284 / 12.9K / 4.2M / 14.2B
pub fn compact(value: i64) -> String {
    let scaled = |divisor: f64, unit: &str| {
        let value = value as f64 / divisor;
        if value >= 100. { format!("{value:.0}{unit}") } else { format!("{value:.1}{unit}") }
    };
    match value {
        1_000_000_000.. => scaled(1e9, "B"),
        1_000_000.. => scaled(1e6, "M"),
        10_000.. => scaled(1e3, "K"),
        _ => grouped(value),
    }
}

pub fn grouped(value: i64) -> String {
    let digits = value.abs().to_string();
    let groups: Vec<&str> = digits.as_bytes().rchunks(3).rev().map(|group| std::str::from_utf8(group).unwrap_or_default()).collect();
    format!("{}{}", if value < 0 { "-" } else { "" }, groups.join(","))
}

pub fn count(value: i64, unit: &str) -> String {
    let plural = match unit {
        _ if value == 1 => unit.to_string(),
        "push" => "pushes".to_string(),
        _ => format!("{unit}s"),
    };
    format!("{} {plural}", grouped(value))
}

pub fn duration(seconds: i64) -> String {
    match (seconds / 3600, seconds % 3600 / 60) {
        (0, minutes) => format!("{minutes}m"),
        (hours @ 1..100, minutes) => format!("{hours}h {minutes}m"),
        (hours, _) => format!("{}h", grouped(hours)),
    }
}

pub fn ago(at: i64) -> String {
    let seconds = (Local::now().timestamp() - at).max(0);
    match seconds {
        0..60 => "now".to_string(),
        60..3_600 => format!("{}m", seconds / 60),
        3_600..86_400 => format!("{}h", seconds / 3_600),
        86_400..2_592_000 => format!("{}d", seconds / 86_400),
        _ => DateTime::from_timestamp(at, 0).map(|at| at.with_timezone(&Local).format("%b %-d").to_string()).unwrap_or_default(),
    }
}

pub fn day(day: NaiveDate) -> String {
    day.format("%b %-d, %Y").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_stay_short() {
        assert_eq!(
            [compact(7), compact(9_999), compact(12_940), compact(412_047), compact(14_217_026_816)],
            ["7", "9,999", "12.9K", "412K", "14.2B"]
        );
        assert_eq!(
            (count(1, "push"), count(1200, "push"), count(2, "prompt")),
            ("1 push".into(), "1,200 pushes".into(), "2 prompts".into())
        );
        assert_eq!((duration(59 * 60), duration(4 * 3600 + 1260), duration(1_070_017)), ("59m".into(), "4h 21m".into(), "297h".into()));
    }
}
