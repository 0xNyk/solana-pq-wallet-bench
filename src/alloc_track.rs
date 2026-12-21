//! Tracking GlobalAlloc wrapper to measure exact peak heap bytes per cryptographic operation.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct TrackingAlloc;

static CURRENT: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static ALLOC_COUNT: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for TrackingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            let cur = CURRENT.fetch_add(layout.size(), Ordering::Relaxed) + layout.size();
            PEAK.fetch_max(cur, Ordering::Relaxed);
            ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        CURRENT.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { System.dealloc(ptr, layout) };
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new_ptr = unsafe { System.realloc(ptr, layout, new_size) };
        if !new_ptr.is_null() {
            if new_size >= layout.size() {
                let diff = new_size - layout.size();
                let cur = CURRENT.fetch_add(diff, Ordering::Relaxed) + diff;
                PEAK.fetch_max(cur, Ordering::Relaxed);
            } else {
                let diff = layout.size() - new_size;
                CURRENT.fetch_sub(diff, Ordering::Relaxed);
            }
            ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        new_ptr
    }
}

#[derive(Debug, Clone, Copy)]
pub struct HeapStats {
    pub peak_delta_bytes: usize,
    pub alloc_calls: usize,
}

/// Measure peak heap delta and allocation count during closure `f`.
pub fn measure_heap<F, R>(f: F) -> (R, HeapStats)
where
    F: FnOnce() -> R,
{
    let base = CURRENT.load(Ordering::SeqCst);
    PEAK.store(base, Ordering::SeqCst);
    ALLOC_COUNT.store(0, Ordering::SeqCst);

    let out = f();

    let peak = PEAK.load(Ordering::SeqCst);
    let alloc_calls = ALLOC_COUNT.load(Ordering::SeqCst);
    let peak_delta_bytes = peak.saturating_sub(base);
    (
        out,
        HeapStats {
            peak_delta_bytes,
            alloc_calls,
        },
    )
}
