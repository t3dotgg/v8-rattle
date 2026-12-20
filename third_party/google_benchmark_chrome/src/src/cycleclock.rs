// From third_party/google_benchmark_chrome/src/src/cycleclock.h

// This should return the number of cycles since power-on.  Thread-safe.
#[inline(always)]
pub unsafe fn Now() -> isize {
    let clock1 = rt::rdtsc();
    let low: usize = clock1 as u32 as usize;
    let high: usize = (clock1 >> 32) as u32 as usize;
    ((high << 32) | low) as isize
}
