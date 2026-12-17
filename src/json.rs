//! Minimal JSON helpers (no external crates): parse check-ins, emit results.
use crate::nucleo::{Checkin, Summary};

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn habits_of(obj: &str) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(start) = obj.find("\"habits\"") {
        if let Some(open) = obj[start..].find('[') {
            if let Some(close) = obj[start + open..].find(']') {
                let inner = &obj[start + open + 1..start + open + close];
                for part in inner.split(',') {
                    let name = part.trim().trim_matches('"');
                    if !name.is_empty() {
                        out.push(name.to_string());
                    }
                }
            }
        }
    }
    out
}

/// Parse {"breathingMinutes":5,"checkins":[{...}, ...]} or a flat
/// single-day object {sleepHours, mood, energy, habitsDone, breathingMinutes}.
pub fn parse_input(input: &str) -> Result<(Vec<Checkin>, f64), String> {
    let breathing_minutes = field_num(input, "breathingMinutes").unwrap_or(5.0);
    let mut checkins = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == 1 {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(date) = field_str(obj, "date") {
                            checkins.push(Checkin {
                                date,
                                sleep_hours: field_num(obj, "sleepHours").ok_or("missing sleepHours")?,
                                mood: field_num(obj, "mood").ok_or("missing mood")?,
                                energy: field_num(obj, "energy").ok_or("missing energy")?,
                                habits: habits_of(obj),
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if checkins.is_empty() {
        // Flat single-day form from the web page.
        let habits_done = field_num(input, "habitsDone").unwrap_or(0.0) as usize;
        checkins.push(Checkin {
            date: crate::nucleo::DEMO_DATE.to_string(),
            sleep_hours: field_num(input, "sleepHours").ok_or("missing sleepHours")?,
            mood: field_num(input, "mood").ok_or("missing mood")?,
            energy: field_num(input, "energy").ok_or("missing energy")?,
            habits: (0..habits_done.min(12)).map(|i| format!("habit-{}", i + 1)).collect(),
        });
    }
    Ok((checkins, breathing_minutes))
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s
        .items
        .iter()
        .map(|it| {
            format!(
                "{{\"code\":\"{}\",\"value\":\"{}\",\"note\":\"{}\"}}",
                it.code,
                escape(&it.value),
                it.note
            )
        })
        .collect();
    let alerts: Vec<String> = s
        .alerts
        .iter()
        .map(|(code, level)| format!("{{\"code\":\"{}\",\"level\":\"{}\"}}", code, level))
        .collect();
    format!(
        "{{\"summary\":{{\"checkins\":{},\"avgSleep\":{:.1},\"avgMood\":{:.1},\"avgEnergy\":{:.1},\"streakDays\":{},\"habitTotal\":{},\"breathingPattern\":\"{}\",\"breathingCycles\":{}}},\"items\":[{}],\"alerts\":[{}]}}",
        s.checkins, s.avg_sleep, s.avg_mood, s.avg_energy, s.streak_days, s.habit_total,
        s.breathing_pattern, s.breathing_cycles,
        items.join(","),
        alerts.join(",")
    )
}
