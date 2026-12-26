// SPDX-License-Identifier: MIT OR Apache-2.0
//! The README says the scrubber's own copy of a secret is wiped when the scrubber is dropped. An allocator that looks
//! at each block of the two sizes under test as it is freed checks that. Its own test binary, one test: the allocator
//! is global.

use redactant::{Scrubber, Secret};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};

/// Length of the secret: an unusual size, so that no other allocation is counted.
const PLAIN: usize = 4093;
/// Length of its `Debug`-escaped form: the one `"` gains a backslash.
const ESCAPED: usize = PLAIN + 1;

static ARMED: AtomicBool = AtomicBool::new(false);
static WIPED: AtomicUsize = AtomicUsize::new(0);
static NOT_WIPED: AtomicUsize = AtomicUsize::new(0);

struct Watch;

// SAFETY: every call is forwarded to `System` unchanged; `dealloc` only reads the block before freeing it.
unsafe impl GlobalAlloc for Watch {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // Zeroed, so that every byte read in `dealloc` is initialised.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if ARMED.load(SeqCst) && (layout.size() == PLAIN || layout.size() == ESCAPED) {
            // SAFETY: the block is still allocated, is `layout.size()` long and was zeroed when it was allocated.
            let block = unsafe { std::slice::from_raw_parts(ptr, layout.size()) };
            if block.iter().all(|&b| b == 0) {
                WIPED.fetch_add(1, SeqCst);
            } else {
                NOT_WIPED.fetch_add(1, SeqCst);
            }
        }
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Watch = Watch;

/// Runs `drop_it` with the allocator watching and returns (blocks freed wiped, blocks freed not wiped).
fn watch(drop_it: impl FnOnce()) -> (usize, usize) {
    WIPED.store(0, SeqCst);
    NOT_WIPED.store(0, SeqCst);
    ARMED.store(true, SeqCst);
    drop_it();
    ARMED.store(false, SeqCst);
    (WIPED.load(SeqCst), NOT_WIPED.load(SeqCst))
}

#[test]
fn the_scrubbers_copies_are_wiped_when_it_is_dropped() {
    let mut text = "s".repeat(PLAIN - 1);
    text.push('"');

    // Control: a plain copy freed without wiping is seen as such.
    let copy = text.clone();
    assert_eq!(watch(|| drop(copy)), (0, 1));

    let secret = Secret::new(text);
    let mut scrubber = Scrubber::new();
    scrubber.register(&secret).expect("a usable secret");

    // `secret` is still alive, so both blocks are the scrubber's: the plain copy and the escaped one.
    assert_eq!(watch(|| drop(scrubber)), (2, 0));
}
