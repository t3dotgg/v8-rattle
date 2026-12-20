// What libv8.so has in another form than opaque.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogSink {
    _unknown: [u8; 0],
}
