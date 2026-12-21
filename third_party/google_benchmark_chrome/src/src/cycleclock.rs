// From third_party/google_benchmark_chrome/src/src/cycleclock.h

use rt::{Place as _, Ptr, Text as _};

// NOTE: only i386 and x86_64 have been well tested.
// PPC, sparc, alpha, and ia64 are based on
//    http://peter.kuscsik.com/wordpress/?p=14
// with modifications by m3b.  See also
//    https://setisvn.ssl.berkeley.edu/svn/lib/fftw-3.0.1/kernel/cycle.h

/// This should return the number of cycles since power-on.  Thread-safe.
#[inline(always)]
pub unsafe fn now() -> isize {
    // Note that Clang, like MSVC, defines the x64 preprocessor macros when building
    // for Arm64EC, despite it using Arm64 assembly instructions.

    let clock = rt::rdtsc();
    let low = clock as u32 as usize;
    let high = (clock >> 32) as u32 as usize;
    ((high << 32) | low) as isize
}
