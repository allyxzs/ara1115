use ara1115::grafico::grafico_svg;
use ara1115::json::{parse_input, summary_json};
use ara1115::nucleo::{breathing, date_to_days, demo_checkins, streak, summarize, Checkin};
use ara1115::web::{DICTIONARIES_JSON, PAGE_HTML};

fn checkin(date: &str, sleep: f64, mood: f64, energy: f64) -> Checkin {
    Checkin { date: date.into(), sleep_hours: sleep, mood, energy, habits: vec!["walk".into()] }
}

#[test]
fn demo_week_summary() {
    let s = summarize(&demo_checkins(), 5.0).unwrap();
    assert_eq!(s.checkins, 7);
    assert_eq!(s.avg_sleep, 6.6);
    assert_eq!(s.avg_mood, 3.0);
    assert_eq!(s.avg_energy, 2.7);
    assert_eq!(s.streak_days, 7);
    assert_eq!(s.habit_total, 17);
    assert_eq!(s.breathing_pattern, "4-4-4");
    assert_eq!(s.breathing_cycles, 25);
    assert!(s.alerts.iter().any(|(c, _)| *c == "not_therapy"));
    assert!(!s.alerts.iter().any(|(c, _)| *c == "seek_support"));
}

#[test]
fn low_mood_streak_suggests_professional_support_and_longer_exhale() {
    let rows = vec![
        checkin("2026-12-15", 5.5, 2.0, 2.0),
        checkin("2026-12-16", 5.0, 1.0, 2.0),
        checkin("2026-12-17", 5.8, 2.0, 1.0),
    ];
    let s = summarize(&rows, 7.0).unwrap();
    assert!(s.alerts.iter().any(|(c, _)| *c == "seek_support"));
    assert!(s.alerts.iter().any(|(c, _)| *c == "short_sleep"));
    assert_eq!(s.breathing_pattern, "4-4-6");
    assert_eq!(s.breathing_cycles, 30);
    assert!(s.items.iter().any(|i| i.code == "sug_talk" && i.note == "talk"));
}

#[test]
fn streak_and_dates() {
    assert_eq!(date_to_days("2026-12-17").unwrap() - date_to_days("2026-12-11").unwrap(), 6);
    assert_eq!(date_to_days("2027-01-01").unwrap() - date_to_days("2026-12-31").unwrap(), 1);
    let rows = vec![checkin("2026-12-10", 7.0, 3.0, 3.0), checkin("2026-12-16", 7.0, 3.0, 3.0), checkin("2026-12-17", 7.0, 3.0, 3.0)];
    assert_eq!(streak(&rows), 2);
}

#[test]
fn breathing_patterns() {
    assert_eq!(breathing(2.0, 3.0, 7.0), ("4-4-6", 30));
    assert_eq!(breathing(3.0, 2.0, 5.0), ("4-2-4", 30));
    assert_eq!(breathing(4.0, 4.0, 5.0), ("4-4-4", 25));
}

#[test]
fn validation_and_json_roundtrip() {
    assert!(summarize(&[], 5.0).is_err());
    assert!(summarize(&[checkin("2026-12-17", 7.0, 9.0, 3.0)], 5.0).is_err());
    let (rows, minutes) = parse_input(
        "{\"breathingMinutes\":5,\"checkins\":[{\"date\":\"2026-12-17\",\"sleepHours\":6.1,\"mood\":3,\"energy\":2,\"habits\":[\"walk\",\"tea\"]}]}",
    ).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].habits.len(), 2);
    assert_eq!(minutes, 5.0);
    let (flat, _) = parse_input("{\"sleepHours\":6.1,\"mood\":3,\"energy\":2,\"habitsDone\":2,\"breathingMinutes\":5}").unwrap();
    assert_eq!(flat[0].habits.len(), 2);
    let json = summary_json(&summarize(&demo_checkins(), 5.0).unwrap());
    assert!(json.contains("\"avgSleep\":6.6"));
    assert!(json.contains("\"breathingPattern\":\"4-4-4\""));
}

#[test]
fn grafico_is_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("ARA 1115"));
}

#[test]
fn trilingual_page_and_dictionaries() {
    for lang in ["en", "pt", "es"] {
        assert!(PAGE_HTML.contains(&format!("data-lang=\"{}\"", lang)), "selector {}", lang);
        assert!(DICTIONARIES_JSON.contains(&format!("\"{}\":", lang)));
    }
    // Same key present in all three dictionaries.
    for key in ["title", "disclaimer", "hero_title", "alert_not_therapy", "k_avgSleep"] {
        assert_eq!(DICTIONARIES_JSON.matches(&format!("\"{}\":", key)).count(), 3, "key {}", key);
    }
    assert!(PAGE_HTML.contains("localStorage.getItem('ara1115-lang')"));
    assert!(PAGE_HTML.contains("localStorage.setItem('ara1115-lang'"));
    assert!(PAGE_HTML.contains("<html lang=\"en\">"));
    assert!(!PAGE_HTML.contains("https://"));
    // Crisis guidance present in all three languages (generic, no invented number).
    assert!(PAGE_HTML.contains("local emergency services"));
    assert!(PAGE_HTML.contains("serviços de emergência locais"));
    assert!(PAGE_HTML.contains("servicios de emergencia locales"));
}

#[test]
fn readmes_exist_and_link_each_other() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(root.join(name)).expect(name);
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            if other != name {
                assert!(text[..1200.min(text.len())].contains(other), "{} links {}", name, other);
            }
        }
        assert!(text.contains("assets/demo.gif"), "{}", name);
        assert!(text.contains("127.0.0.1:11150"), "{}", name);
    }
}
