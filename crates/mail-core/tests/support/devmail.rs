//! Integration helper for the dev mail server (`scripts/dev-mail up`).
//! Each call creates a new GreenMail user through its REST API, so tests never share a mailbox.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const HOST: &str = "127.0.0.1";

/// A mailbox user that belongs to one test only.
#[derive(Debug)]
pub struct Mailbox {
    pub address: String,
    pub password: String,
    pub host: String,
    pub imap_port: u16,
    pub smtp_port: u16,
}

fn port(variable: &str, default: u16) -> u16 {
    std::env::var(variable)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

pub fn fresh_mailbox() -> Result<Mailbox, String> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let unique = format!(
        "{nanos}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    let address = format!("test-{unique}@isupply.test");
    // A throwaway password for a throwaway user on the local test server.
    let password = format!("pw-{unique}");
    create_user(&address, &password)
        .map_err(|e| format!("{e} (is the server up? run: scripts/dev-mail up)"))?;
    Ok(Mailbox {
        address,
        password,
        host: HOST.to_string(),
        imap_port: port("DEV_MAIL_IMAP_PORT", 3143),
        smtp_port: port("DEV_MAIL_SMTP_PORT", 3025),
    })
}

fn create_user(address: &str, password: &str) -> Result<(), String> {
    let api = port("DEV_MAIL_API_PORT", 3080);
    let body = format!(r#"{{"email":"{address}","login":"{address}","password":"{password}"}}"#);
    let request = format!(
        "POST /api/user HTTP/1.1\r\nHost: {HOST}:{api}\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let mut stream = TcpStream::connect((HOST, api)).map_err(|e| e.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(15)))
        .map_err(|e| e.to_string())?;
    stream
        .write_all(request.as_bytes())
        .map_err(|e| e.to_string())?;
    // The status line is enough; the server may keep the connection open.
    let mut status = [0_u8; 12];
    stream.read_exact(&mut status).map_err(|e| e.to_string())?;
    if status.ends_with(b" 200") {
        Ok(())
    } else {
        Err(format!(
            "creating a test user failed: {}",
            String::from_utf8_lossy(&status)
        ))
    }
}
