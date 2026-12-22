use fruitboard_plugin_inventory::{CanonicalClassUid, ClassUidError};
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
fn oversized_class_uid_input_is_rejected_without_mirroring_the_input() {
    let input = "A".repeat(10 * 1024 * 1024);
    ALLOCATED_BYTES.store(0, Ordering::SeqCst);
    let result = CanonicalClassUid::parse(&input);
    let allocated = ALLOCATED_BYTES.load(Ordering::SeqCst);
    assert_eq!(result, Err(ClassUidError::WrongLength));
    assert!(
        allocated < 64 * 1024,
        "class UID parsing allocated {allocated} bytes before rejecting oversized input"
    );
    // Error precedence is unchanged: an invalid character after too many hex
    // digits still reports the invalid character rather than the length.
    assert_eq!(
        CanonicalClassUid::parse(&format!("{}!", "A".repeat(33))),
        Err(ClassUidError::InvalidCharacter)
    );
}
