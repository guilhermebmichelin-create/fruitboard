use fruitboard_flp_parser::validation::{
    PatternNoteCounts, PatternNoteReason, SavedPatterns, ValidationError,
    validate_stored_pattern_note_sequences,
};
use serde_json::json;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct CountingAllocator;
static ALLOCATED_BYTES: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every operation forwards to the system allocator and only adds
// relaxed accounting after a successful allocation.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            ALLOCATED_BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        }
        pointer
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) };
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc_zeroed(layout) };
        if !pointer.is_null() {
            ALLOCATED_BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        }
        pointer
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let result = unsafe { System.realloc(pointer, layout, new_size) };
        if !result.is_null() {
            ALLOCATED_BYTES.fetch_add(new_size, Ordering::Relaxed);
        }
        result
    }
}

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

#[test]
fn oversized_stored_note_sequences_are_rejected_without_mirroring_the_value() {
    // The fixed note-sequence ceiling is 128 KiB. Leave the oversized value
    // live, reset the counter, then prove validation rejects it without
    // serializing a multi-megabyte mirror copy (as the old to_vec path did).
    let value = json!({
        "coverage": "stored-pattern-note-records",
        "coordinateSystem": "pattern-local-ticks",
        "ppq": 96,
        "patterns": [],
        "padding": "x".repeat(10 * 1024 * 1024),
    });
    ALLOCATED_BYTES.store(0, Ordering::SeqCst);
    let result = validate_stored_pattern_note_sequences(
        &value,
        "26.1.0.5530",
        &SavedPatterns::Unavailable,
        &PatternNoteCounts::Unavailable(PatternNoteReason::DataNotStored),
        1,
    );
    let allocated = ALLOCATED_BYTES.load(Ordering::SeqCst);
    let error = match result {
        Err(error) => error,
        Ok(_) => panic!("oversized stored note sequences must be refused"),
    };
    assert_eq!(error, ValidationError::LimitExceeded);
    assert!(
        allocated < 4 * 1024 * 1024,
        "stored validation allocated {allocated} bytes before rejecting an oversized value"
    );
}
