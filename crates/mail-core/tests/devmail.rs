//! The dev mail server helper (docs/wayfinder/v1/tickets/02-test-harness.md).
//! These need the server, so they are ignored unless `scripts/test --integration` runs them.

#[path = "support/devmail.rs"]
mod devmail;

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use devmail::{Mailbox, fresh_mailbox};

struct Conn(BufReader<TcpStream>);

impl Conn {
    fn open(host: &str, port: u16) -> Conn {
        let stream = TcpStream::connect((host, port)).expect("is the dev mail server up?");
        stream
            .set_read_timeout(Some(Duration::from_secs(15)))
            .unwrap();
        let mut conn = Conn(BufReader::new(stream));
        conn.line();
        conn
    }

    fn line(&mut self) -> String {
        let mut line = String::new();
        assert!(
            self.0.read_line(&mut line).unwrap() > 0,
            "connection closed"
        );
        line
    }

    fn send(&mut self, text: &str) {
        let wire = format!("{text}\r\n");
        self.0.get_mut().write_all(wire.as_bytes()).unwrap();
    }

    fn smtp(&mut self, text: &str, code: &str) {
        self.send(text);
        loop {
            let line = self.line();
            assert!(line.starts_with(code), "{text}: {line}");
            if line.as_bytes().get(3) != Some(&b'-') {
                return;
            }
        }
    }

    fn imap(&mut self, command: &str) -> String {
        self.send(&format!("a {command}"));
        let mut all = String::new();
        loop {
            let line = self.line();
            all.push_str(&line);
            if line.starts_with("a ") {
                assert!(line.starts_with("a OK"), "{all}");
                return all;
            }
        }
    }
}

fn inbox_count(mailbox: &Mailbox) -> u32 {
    let mut imap = Conn::open(&mailbox.host, mailbox.imap_port);
    let (user, password) = (&mailbox.address, &mailbox.password);
    imap.imap(&format!("LOGIN \"{user}\" \"{password}\""));
    let reply = imap.imap("SELECT INBOX");
    reply
        .lines()
        .find_map(|l| l.strip_prefix("* ")?.strip_suffix(" EXISTS")?.parse().ok())
        .expect("EXISTS")
}

fn deliver(mailbox: &Mailbox) {
    let mut smtp = Conn::open(&mailbox.host, mailbox.smtp_port);
    smtp.smtp("EHLO localhost", "250");
    smtp.smtp("MAIL FROM:<sender@example.com>", "250");
    smtp.smtp(&format!("RCPT TO:<{}>", mailbox.address), "250");
    smtp.smtp("DATA", "354");
    smtp.smtp("Subject: harness\r\n\r\nhello\r\n.", "250");
}

// T02-AC2
#[test]
#[ignore = "integration: scripts/test --integration"]
fn t02_ac2_integration_each_test_gets_its_own_empty_mailbox() {
    let first = fresh_mailbox().unwrap();
    let second = fresh_mailbox().unwrap();
    assert_ne!(first.address, second.address);
    assert_eq!(inbox_count(&first), 0);
    assert_eq!(inbox_count(&second), 0);

    deliver(&first);
    let deadline = Instant::now() + Duration::from_secs(10);
    while inbox_count(&first) == 0 {
        assert!(Instant::now() < deadline, "the message never arrived");
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(inbox_count(&first), 1);
    assert_eq!(inbox_count(&second), 0, "mailboxes share state");
}

// T02-AC2
#[test]
#[ignore = "integration: scripts/test --integration"]
fn t02_ac2_integration_parallel_callers_never_share_a_user() {
    let threads: Vec<_> = (0..8)
        .map(|_| std::thread::spawn(|| fresh_mailbox().unwrap().address))
        .collect();
    let mut addresses: Vec<String> = threads.into_iter().map(|t| t.join().unwrap()).collect();
    addresses.sort();
    addresses.dedup();
    assert_eq!(addresses.len(), 8);
}
