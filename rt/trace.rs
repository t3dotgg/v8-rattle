//! What code that `cpp2rt --trace` wrote stores as it runs. `tools/debug/native/trace.h` has the form of an event, and what reads them.

use crate::{Global, c_void, libc::*};
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicU32, Ordering};

/// A thread's last events. C makes it, and C++ in the same program writes into it too.
#[repr(C)]
struct Ring {
    slots: [u64; 4096],
    /// How many there were.
    at: u32,
    /// Before an event with this number is stored, C wants to see those before it.
    limit: u32,
    /// How many calls are open in a function that is left out with its calls. If there is one, nothing is stored.
    skip: u32,
}

#[cfg(feature = "rattle")]
#[inline(always)]
unsafe fn own() -> *mut *mut Ring {
    #[thread_local]
    static VALUE: UnsafeCell<*mut Ring>;
    VALUE.get()
}

#[cfg(not(feature = "rattle"))]
#[inline(always)]
unsafe fn own() -> *mut *mut Ring {
    std::thread_local! { static VALUE: UnsafeCell<*mut Ring> = const { UnsafeCell::new(core::ptr::null_mut()) } }
    VALUE.with(|it| it.get())
}

unsafe extern "C" {
    fn rt_trace_start() -> *mut Ring;
    fn rt_trace_full(ring: *mut Ring);
}

#[cold]
#[inline(never)]
unsafe fn start() -> *mut Ring {
    *own() = rt_trace_start();
    *own()
}

/// Hands the batch on. Whether it ended in a function that is left out, so that this event isn't stored.
#[cold]
#[inline(never)]
unsafe fn full(ring: *mut Ring, event: u64) -> bool {
    rt_trace_full(ring);
    is_skipped(ring, event as u32)
}

#[inline(always)]
unsafe fn is_skipped(ring: *mut Ring, id: u32) -> bool {
    if (*ring).skip != 0 {
        match id >> 29 {
            6 => (*ring).skip += 1,
            0 => (*ring).skip -= 1,
            _ => {}
        }
    }
    (*ring).skip != 0
}

#[inline(always)]
unsafe fn ring() -> *mut Ring {
    let ring = *own();
    if ring.is_null() { start() } else { ring }
}

#[inline(always)]
unsafe fn push(ring: *mut Ring, event: u64) {
    if (*ring).at == (*ring).limit && full(ring, event) {
        return;
    }
    let at = (*ring).at;
    (&raw mut (*ring).slots).cast::<u64>().add(at as usize % 4096).write(event);
    (*ring).at = at.wrapping_add(1);
}

/// Control is at a line, or at the start of a function. The number has the kind, the file and the line.
// PERF: not inlined, so that a program with millions of these isn't mostly these. The code around it is as it would be with any call.
#[inline(never)]
pub unsafe fn trace_line(id: u32) {
    let ring = ring();
    if !is_skipped(ring, id) {
        push(ring, id as i32 as i64 as u64);
    }
}

/// The numbers in a value. One byte of `layout` for each: 0x80, its offset times 8, and how it is read, `u8` to `u64` or `i8` to `i64`.
#[inline(never)]
unsafe fn trace_numbers(at: *const u8, mut layout: u64) {
    let ring = ring();
    if (*ring).skip != 0 {
        return;
    }
    while layout != 0 {
        let from = at.add((layout >> 3 & 15) as usize);
        trace_bits(ring, match layout & 7 {
            0 => from.read() as u64,
            1 => from.cast::<u16>().read_unaligned() as u64,
            2 => from.cast::<u32>().read_unaligned() as u64,
            4 => from.cast::<i8>().read() as i64 as u64,
            5 => from.cast::<i16>().read_unaligned() as i64 as u64,
            6 => from.cast::<i32>().read_unaligned() as i64 as u64,
            _ => from.cast::<u64>().read_unaligned(),
        });
        layout >>= 8;
    }
}

/// An argument of the function that has just begun.
#[inline(always)]
pub unsafe fn trace_argument<T>(at: *const T, layout: u64) {
    trace_numbers(at.cast(), layout)
}

/// What the function returns.
#[inline(always)]
pub unsafe fn trace_result<T>(value: T, layout: u64) -> T {
    trace_numbers((&raw const value).cast(), layout);
    value
}

#[inline(always)]
unsafe fn trace_bits(ring: *mut Ring, bits: u64) {
    const VALUE: u64 = 1 << 29;
    const HIGH: u64 = 2 << 29;
    const LOW: u64 = 3 << 29;
    const POINTER: u64 = 4 << 29;
    // `rt_is_place` in trace.h.
    if bits.wrapping_sub(0x5000_0000_0000) < 0x3000_0000_0000 || bits.wrapping_sub(0x2000_0000_0000) < 0x0800_0000_0000 {
        push(ring, POINTER);
    } else if bits >> 32 == 0 {
        push(ring, bits << 32 | VALUE);
    } else {
        push(ring, bits >> 32 << 32 | HIGH);
        push(ring, bits << 32 | LOW);
    }
}

/// The start of a function, and when this goes out of scope, its end.
pub struct Traced(u32);

// (Inlined, so that both numbers are in the machine code, where the crash report finds the end of a function that was inlined.)
#[inline(always)]
pub unsafe fn trace_enter(id: u32) -> Traced {
    trace_line(id);
    Traced(id & 0x1fff_ffff)
}

impl Drop for Traced {
    #[inline(always)]
    fn drop(&mut self) {
        unsafe { trace_line(self.0) }
    }
}

/// The same for a program that keeps no trace: one store of a number to a place that nobody reads. The crash report finds the number in the
/// machine code, and so it knows the line of each call that is open, also of those that were inlined.
#[inline(always)]
pub unsafe fn trace_mark(id: u32) {
    static LAST: AtomicU32 = AtomicU32::new(0);
    LAST.store(id, Ordering::Relaxed);
}

/// How many functions a file of `ran` tells apart: by this many of the last bits of their ids.
const RAN: usize = 1 << 26;

/// `cpp2rt --trace=ran`: this function ran. There is a byte for each in the file V8R_RAN, which all processes write into at once.
#[inline(always)]
pub fn ran(id: u64) {
    unsafe {
        let mut at = *RAN_PLACES.p();
        if at.is_null() {
            at = ran_start();
        }
        at = at.add(id as usize & (RAN - 1));
        // PERF: a store at each call would send this line from CPU to CPU all the time.
        if *at == 0 {
            *at = 1;
        }
    }
}

static RAN_PLACES: Global<*mut u8> = Global::new(core::ptr::null_mut());

#[cold]
#[inline(never)]
unsafe fn ran_start() -> *mut u8 {
    let path = getenv(c"V8R_RAN".as_ptr());
    let file = if path.is_null() { -1 } else { open(path, O_RDWR | O_CREAT, 0o644) };
    let at = if file >= 0 && ftruncate(file, RAN as i64) == 0 {
        mmap(core::ptr::null_mut(), RAN, PROT_READ | PROT_WRITE, MAP_SHARED, file, 0)
    } else {
        mmap(core::ptr::null_mut(), RAN, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE, -1, 0)
    };
    assert!(at != usize::MAX as *mut c_void, "no memory for V8R_RAN");
    *RAN_PLACES.p() = at.cast();
    at.cast()
}
