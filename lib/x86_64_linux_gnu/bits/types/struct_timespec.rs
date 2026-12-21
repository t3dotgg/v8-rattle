// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/types/struct_timespec.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// NB: Include guard matches what <linux/time.h> uses.

/// POSIX.1b structure for a time value.  This is like a `struct timeval' but
/// has nanoseconds instead of microseconds.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct timespec {
    pub tv_sec: isize,
    pub tv_nsec: isize,
}
