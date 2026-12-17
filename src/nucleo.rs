//! ARA 1115 · Mental Health Companion — pure core.
//! Companionship and routine support ONLY: not therapy, diagnosis,
//! treatment or crisis care. Observations describe logged numbers;
//! they never assess a person's mental health.

#[derive(Debug, Clone)]
pub struct Checkin {
    pub date: String,
    pub sleep_hours: f64,
    pub mood: f64,   // 1..=5 self-reported
    pub energy: f64, // 1..=5 self-reported
    pub habits: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Item {
    pub code: &'static str,
    pub value: String,
    pub note: &'static str,
}

#[derive(Debug, Clone)]
pub struct Summary {
    pub checkins: usize,
    pub avg_sleep: f64,
    pub avg_mood: f64,
    pub avg_energy: f64,
    pub streak_days: usize,
    pub habit_total: usize,
    pub breathing_pattern: &'static str,
    pub breathing_cycles: u32,
    pub items: Vec<Item>,
    pub alerts: Vec<(&'static str, &'static str)>,
}

pub const DEMO_DATE: &str = "2026-12-17";
pub const CRISIS_GUIDANCE: &str = "If you ever feel you might act on thoughts of harming yourself, or you feel unsafe, please reach out right now: contact your local emergency services, go to the nearest emergency department, or talk to a trusted person or a qualified mental-health professional. You deserve support, and help exists in every country — this tool cannot provide it.";

pub fn demo_checkins() -> Vec<Checkin> {
    let rows: Vec<(&str, f64, f64, f64, Vec<&str>)> = vec![
        ("2026-12-11", 6.5, 3.0, 3.0, vec!["walk", "sunlight", "journal"]),
        ("2026-12-12", 7.0, 3.0, 2.0, vec!["walk", "tea"]),
        ("2026-12-13", 5.8, 2.0, 2.0, vec!["journal"]),
        ("2026-12-14", 6.2, 3.0, 3.0, vec!["walk", "stretch"]),
        ("2026-12-15", 7.4, 4.0, 4.0, vec!["walk", "sunlight", "call-friend", "stretch"]),
        ("2026-12-16", 6.9, 3.0, 3.0, vec!["sunlight", "journal", "tea"]),
        ("2026-12-17", 6.1, 3.0, 2.0, vec!["walk", "tea"]),
    ];
    rows.into_iter()
        .map(|(d, s, mo, e, h)| Checkin {
            date: d.to_string(),
            sleep_hours: s,
            mood: mo,
            energy: e,
            habits: h.into_iter().map(|x| x.to_string()).collect(),
        })
        .collect()
}

/// Days since civil epoch (Howard Hinnant's algorithm), for streaks.
pub fn date_to_days(date: &str) -> Option<i64> {
    let parts: Vec<i64> = date.split('-').filter_map(|p| p.parse().ok()).collect();
    if parts.len() != 3 {
        return None;
    }
    let (mut y, m, d) = (parts[0], parts[1], parts[2]);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    if m <= 2 {
        y -= 1;
    }
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe)
}

pub fn streak(checkins: &[Checkin]) -> usize {
    let mut days: Vec<i64> = checkins.iter().filter_map(|c| date_to_days(&c.date)).collect();
    days.sort_unstable();
    days.dedup();
    if days.is_empty() {
        return 0;
    }
    let mut streak = 1usize;
    for w in days.windows(2).rev() {
        if w[1] - w[0] == 1 {
            streak += 1;
        } else {
            break;
        }
    }
    streak
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

pub fn breathing(avg_mood: f64, avg_energy: f64, minutes: f64) -> (&'static str, u32) {
    // Longer exhale when mood is low; shorter hold when energy is low.
    let (pattern, cycle_secs) = if avg_mood <= 2.5 {
        ("4-4-6", 14.0)
    } else if avg_energy <= 2.5 {
        ("4-2-4", 10.0)
    } else {
        ("4-4-4", 12.0)
    };
    let cycles = ((minutes * 60.0) / cycle_secs).floor() as u32;
    (pattern, cycles.max(1))
}

pub fn summarize(checkins: &[Checkin], breathing_minutes: f64) -> Result<Summary, String> {
    if checkins.is_empty() {
        return Err("at least one check-in is required".to_string());
    }
    if !(1.0..=60.0).contains(&breathing_minutes) {
        return Err("breathingMinutes must be between 1 and 60".to_string());
    }
    for c in checkins {
        if !(0.0..=16.0).contains(&c.sleep_hours) {
            return Err("sleepHours must be between 0 and 16".to_string());
        }
        if !(1.0..=5.0).contains(&c.mood) || !(1.0..=5.0).contains(&c.energy) {
            return Err("mood and energy must be between 1 and 5".to_string());
        }
    }
    let n = checkins.len() as f64;
    let avg_sleep = round1(checkins.iter().map(|c| c.sleep_hours).sum::<f64>() / n);
    let avg_mood = round1(checkins.iter().map(|c| c.mood).sum::<f64>() / n);
    let avg_energy = round1(checkins.iter().map(|c| c.energy).sum::<f64>() / n);
    let short_nights = checkins.iter().filter(|c| c.sleep_hours < 6.0).count();
    let low_mood_days = checkins.iter().filter(|c| c.mood <= 2.0).count();
    let (pattern, cycles) = breathing(avg_mood, avg_energy, breathing_minutes);

    let mut items = vec![
        Item {
            code: "obs_sleep",
            value: format!("{:.1}h", avg_sleep),
            note: if avg_sleep < 6.5 || short_nights >= 3 { "sleep_short" } else { "sleep_ok" },
        },
        Item {
            code: "obs_mood",
            value: format!("{:.1}/5", avg_mood),
            note: if low_mood_days >= 3 || avg_mood <= 2.5 { "mood_low" } else { "mood_steady" },
        },
        Item {
            code: "obs_energy",
            value: format!("{:.1}/5", avg_energy),
            note: if avg_energy <= 2.5 { "energy_low" } else { "energy_ok" },
        },
    ];
    if avg_sleep < 7.0 {
        items.push(Item { code: "sug_wind_down", value: "tonight".into(), note: "wind_down" });
    }
    items.push(Item { code: "sug_daylight", value: "today".into(), note: "daylight" });
    if low_mood_days >= 2 || avg_mood <= 3.0 {
        items.push(Item { code: "sug_talk", value: "one person".into(), note: "talk" });
    }
    items.push(Item { code: "sug_routine", value: "tomorrow".into(), note: "routine" });
    items.push(Item {
        code: "sug_breathing",
        value: format!("{} x{}", pattern, cycles),
        note: "breathing",
    });

    let mut alerts = vec![("not_therapy", "info")];
    if short_nights >= 3 {
        alerts.push(("short_sleep", "medium"));
    }
    if low_mood_days >= 3 || avg_mood <= 2.0 {
        alerts.push(("seek_support", "high"));
    }

    Ok(Summary {
        checkins: checkins.len(),
        avg_sleep,
        avg_mood,
        avg_energy,
        streak_days: streak(checkins),
        habit_total: checkins.iter().map(|c| c.habits.len()).sum(),
        breathing_pattern: pattern,
        breathing_cycles: cycles,
        items,
        alerts,
    })
}
