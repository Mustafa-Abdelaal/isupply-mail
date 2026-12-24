//! Memory use of parsing a large message. This file holds one test only, because its allocator
//! counts everything the test binary allocates.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

const MIB: usize = 1024 * 1024;
const ATTACHMENT: usize = 20 * MIB;
/// The most heap parsing may add on top of the raw message: room for the decoded attachment to
/// exist twice (40 MiB) and for the bookkeeping around it, but not for several copies of the message.
const BUDGET: usize = 64 * MIB;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

struct Counting;

fn grow(size: usize) {
    let live = LIVE.fetch_add(size, Ordering::SeqCst) + size;
    PEAK.fetch_max(live, Ordering::SeqCst);
}

// SAFETY: every call is passed to `System` unchanged; only byte counts are recorded beside it.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller's contract is `System`'s contract.
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            grow(layout.size());
        }
        pointer
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: as above.
        unsafe { System.dealloc(pointer, layout) };
        LIVE.fetch_sub(layout.size(), Ordering::SeqCst);
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: as above.
        let moved = unsafe { System.realloc(pointer, layout, new_size) };
        if !moved.is_null() {
            // Old and new are counted together, as both can exist while the bytes are copied.
            grow(new_size);
            LIVE.fetch_sub(layout.size(), Ordering::SeqCst);
        }
        moved
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// A message of more than 25 MB: a text body and a 20 MiB attachment of zero bytes in base64.
fn large_message() -> Vec<u8> {
    let mut raw = Vec::with_capacity(30 * MIB);
    raw.extend_from_slice(
        b"Subject: Large\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n\
          --b\r\nContent-Type: text/plain\r\n\r\nSee attached.\r\n\
          --b\r\nContent-Type: application/octet-stream\r\n\
          Content-Disposition: attachment; filename=\"big.bin\"\r\n\
          Content-Transfer-Encoding: base64\r\n\r\n",
    );
    // Three zero bytes are "AAAA"; the two bytes left over are "AAA=".
    let mut left = ATTACHMENT / 3 * 4;
    while left > 0 {
        let line = left.min(76);
        raw.resize(raw.len() + line, b'A');
        raw.extend_from_slice(b"\r\n");
        left -= line;
    }
    assert_eq!(ATTACHMENT % 3, 2);
    raw.extend_from_slice(b"AAA=\r\n--b--\r\n");
    raw
}

// T10-AC5
#[test]
fn t10_ac5_parsing_a_25_mb_message_with_a_20_mb_attachment_stays_within_64_mib() {
    let raw = large_message();
    assert!(raw.len() >= 25_000_000, "{}", raw.len());

    let before = LIVE.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    let message = mail_core::mime::parse(&raw);
    let used = PEAK.load(Ordering::SeqCst) - before;

    assert_eq!(message.subject.as_deref(), Some("Large"));
    assert_eq!(message.attachments.len(), 1);
    assert_eq!(message.attachments[0].size, ATTACHMENT);
    assert!(
        used <= BUDGET,
        "parsing took {} MiB, the budget is {} MiB",
        used / MIB,
        BUDGET / MIB
    );
}
