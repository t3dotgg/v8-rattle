// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/types/struct_timeval.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// A time value that is accurate to the nearest
/// microsecond but also has a range of years.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct timeval {
    pub tv_sec: isize,
    pub tv_usec: isize,
}
