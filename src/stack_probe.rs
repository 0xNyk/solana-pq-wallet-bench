//! Deterministic stack-painting probe on a dedicated thread to measure peak stack bytes.

use std::hint::black_box;
use std::ptr::{read_volatile, write_volatile};
use std::thread;

const PROBE_BYTES: usize = 512 * 1024; // 512 KiB probe window
const SENTINEL: u8 = 0xA5;

#[inline(never)]
fn paint_stack() -> usize {
    let mut buf = [0u8; PROBE_BYTES];
    let ptr = buf.as_mut_ptr();
    for i in 0..PROBE_BYTES {
        // SAFETY: i < PROBE_BYTES, within local stack buffer.
        unsafe { write_volatile(ptr.add(i), SENTINEL) };
    }
    black_box(ptr as usize)
}

#[inline(never)]
fn scan_stack_used(base_addr: usize) -> usize {
    // Scan upward from the deepest painted address toward the current stack pointer.
    // The first non-sentinel byte marks the deepest stack high-water mark.
    for i in 0..PROBE_BYTES {
        // SAFETY: base_addr..base_addr+PROBE_BYTES lies inside the dedicated thread's 2 MiB stack.
        let b = unsafe { read_volatile((base_addr + i) as *const u8) };
        if b != SENTINEL {
            return PROBE_BYTES - i;
        }
    }
    0
}

#[inline(never)]
fn run_boxed<F: FnOnce()>(f: F) {
    black_box(f)();
}

/// Measure peak stack high-water mark (in bytes) of closure `f` on a fresh 2 MiB thread.
pub fn measure_peak_stack_bytes<F>(f: F) -> usize
where
    F: FnOnce() + Send + 'static,
{
    let handle = thread::Builder::new()
        .name("stack-probe".to_string())
        .stack_size(2 * 1024 * 1024)
        .spawn(move || {
            let base0 = paint_stack();
            let baseline = scan_stack_used(base0);

            let base1 = paint_stack();
            run_boxed(f);
            let measured = scan_stack_used(base1);
            measured.saturating_sub(baseline)
        })
        .expect("spawn stack-probe thread");

    handle.join().expect("join stack-probe thread")
}
