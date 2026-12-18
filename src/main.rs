
use ara2083::grafico::chart_svg;
use ara2083::json::parse_claims;
use ara2083::nucleo::{assess, demo_claims, summary_json, Summary};
use ara2083::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;
fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 2083 — Laboratório de Alegações de Criônica e Extensão da Vida (demo, 2026-12-18)",
        "es" => "ARA 2083 — Laboratorio de Afirmaciones de Criónica y Extensión de la Vida (demo, 2026-12-18)",
        _ => "ARA 2083 — Cryonics and Life Extension Claims Lab (demo, 2026-12-18)",
    };
    println!("{}", title);
    for i in &s.items {
        println!("- {:<36} {:>5.1} {:<12} {} -> {}", i.name, i.score, i.grade, i.detail, i.flags.join(", "));
    }
    println!("{} claims · mean evidence {:.1} · {} speculative · strongest {}", s.count, s.mean_score, s.speculative, s.strongest);
}
fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", code, ctype, body.len(), body);
}
fn serve() {
    let listener = TcpListener::bind("127.0.0.1:20830").expect("bind 127.0.0.1:20830");
    println!("ARA 2083 Cryonics and Life Extension Claims Lab at http://127.0.0.1:20830");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:").and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json", "{\"ok\":true,\"agente\":\"ara2083\",\"porta\":20830}");
        } else if first.starts_with("GET /api/demo") {
            let s = assess(&demo_claims()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/check") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_claims(body).and_then(|c| assess(&c)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json", &format!("{{\"error\":\"{}\"}}", e)),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang").map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara2083 1.0.0"),
        "demo" => show(&assess(&demo_claims()).unwrap(), lang),
        "check" => {
            let path = args.get(1).expect("usage: ara2083 check exemplo/claims.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let claims = parse_claims(&raw).expect("parse claims");
            show(&assess(&claims).expect("assess"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => { eprintln!("commands: demo | check <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]"); std::process::exit(2); }
    }
}
