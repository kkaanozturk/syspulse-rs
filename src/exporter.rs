use crate::collector::collect_snapshot;
use crate::format::{render_json, render_prometheus};
use crate::watchdog::{evaluate, ThresholdConfig};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

pub fn handle_connection(mut stream: TcpStream, cfg: &ThresholdConfig) {
    let mut buf = [0u8; 2048];
    let n = match stream.read(&mut buf) {
        Ok(n) if n > 0 => n,
        _ => return,
    };
    let req = String::from_utf8_lossy(&buf[..n]);
    let path = req
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .unwrap_or("/");

    let (status, content_type, body) = match path {
        "/health" => ("200 OK", "application/json", "{\"status\":\"ok\"}\n".to_string()),
        "/metrics" => {
            let snap = collect_snapshot();
            ("200 OK", "text/plain; version=0.0.4", render_prometheus(&snap))
        }
        "/snapshot" => {
            let snap = collect_snapshot();
            let alerts = evaluate(&snap, cfg);
            ("200 OK", "application/json", render_json(&snap, &alerts))
        }
        _ => ("404 Not Found", "text/plain", "not found\n".to_string()),
    };

    let response = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        content_type,
        body.len(),
        body
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

pub fn serve(addr: &str, cfg: ThresholdConfig) -> Result<(), String> {
    let listener =
        TcpListener::bind(addr).map_err(|e| format!("failed to bind {}: {}", addr, e))?;
    eprintln!("syspulse exporter listening on http://{}/metrics", addr);
    for stream in listener.incoming().flatten() {
        handle_connection(stream, &cfg);
    }
    Ok(())
}
