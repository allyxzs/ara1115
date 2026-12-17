//! ARA 1115 · Mental Health Companion — CLI + local server (127.0.0.1 only).
use std::io::{Read, Write};
use std::net::TcpListener;

use ara1115::grafico::grafico_svg;
use ara1115::json::{parse_input, summary_json};
use ara1115::nucleo::{demo_checkins, summarize, Summary, CRISIS_GUIDANCE, DEMO_DATE};
use ara1115::web::PAGE_HTML;

const PORT: u16 = 11150;
const VERSION: &str = "1.0.0";

fn print_summary(s: &Summary, title: &str) {
    println!("{}", title);
    println!(
        "Check-ins: {} · streak {} day(s) · care habits logged: {}",
        s.checkins, s.streak_days, s.habit_total
    );
    println!(
        "Avg sleep {:.1}h · avg mood {:.1}/5 · avg energy {:.1}/5",
        s.avg_sleep, s.avg_mood, s.avg_energy
    );
    println!("Breathing practice: {} x{} cycles", s.breathing_pattern, s.breathing_cycles);
    for item in &s.items {
        println!("  - {} {} ({})", item.code, item.value, item.note);
    }
    for (code, level) in &s.alerts {
        println!("  [{}] {}", level, code);
    }
    println!("Not therapy, diagnosis or crisis care — companionship and routine support only.");
    println!("{}", CRISIS_GUIDANCE);
}

fn demo_summary() -> Summary {
    summarize(&demo_checkins(), 5.0).expect("demo data is valid")
}

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let head = format!(
        "HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        code,
        ctype,
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
}

fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1:11150");
    println!("ARA 1115 Mental Health Companion at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        std::thread::spawn(move || {
            let mut buf = vec![0u8; 65536];
            let n = stream.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let mut parts = req.split_whitespace();
            let method = parts.next().unwrap_or("");
            let path = parts.next().unwrap_or("/");
            match (method, path) {
                ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGE_HTML),
                ("GET", "/api/health") => respond(
                    &mut stream, 200, "application/json",
                    "{\"ok\":true,\"agente\":\"ara1115\",\"porta\":11150}",
                ),
                ("GET", "/api/demo") => {
                    respond(&mut stream, 200, "application/json", &summary_json(&demo_summary()))
                }
                ("POST", "/api/companion") => {
                    let body = req.split("\r\n\r\n").nth(1).unwrap_or("{}");
                    match parse_input(body).and_then(|(c, m)| summarize(&c, m)) {
                        Ok(s) => respond(&mut stream, 200, "application/json", &summary_json(&s)),
                        Err(e) => respond(
                            &mut stream, 400, "application/json",
                            &format!("{{\"error\":\"{}\"}}", ara1115::json::escape(&e)),
                        ),
                    }
                }
                _ => respond(&mut stream, 404, "application/json", "{\"error\":\"not found\"}"),
            }
        });
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1115 {}", VERSION),
        "demo" => print_summary(
            &demo_summary(),
            &format!("ARA 1115 Mental Health Companion — demo (fictional week) ({})", DEMO_DATE),
        ),
        "companion" => {
            let file = match args.get(2) {
                Some(f) => f,
                None => {
                    eprintln!("usage: ara1115 companion <checkins.json>");
                    std::process::exit(2);
                }
            };
            let text = std::fs::read_to_string(file).unwrap_or_else(|e| {
                eprintln!("error: {}", e);
                std::process::exit(1);
            });
            match parse_input(&text).and_then(|(c, m)| summarize(&c, m)) {
                Ok(s) => print_summary(&s, "ARA 1115 Mental Health Companion — your check-ins"),
                Err(e) => {
                    eprintln!("error: {}", e);
                    std::process::exit(1);
                }
            }
        }
        "grafico" => {
            let path = args.get(2).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(path, grafico_svg()).expect("write grafico");
            println!("{}", path);
        }
        "serve" => serve(),
        _ => {
            eprintln!("usage: ara1115 [demo|companion <file>|grafico <path>|serve|--version]");
            std::process::exit(2);
        }
    }
}
