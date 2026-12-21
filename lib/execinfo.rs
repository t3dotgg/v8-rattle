use core::ffi::CStr;
use rt::{Place as _, Ptr, Text as _};

/// A number in hexadecimal digits, which end where `room` ends.
fn digits(room: &mut [u8; 16], mut number: usize) -> &[u8] {
    let mut at = room.len();
    loop {
        at -= 1;
        room[at] = b"0123456789abcdef"[number % 16];
        number /= 16;
        if number == 0 {
            return &room[at..];
        }
    }
}

/// The line about an address, in pieces. An address outside of the program has no file. `between` stands before the bracket: glibc has a space there in one of its two functions.
unsafe fn pieces<'a>(address: usize, between: &'static [u8], rooms: &'a mut [[u8; 16]; 2]) -> [&'a [u8]; 7] {
    let [place, whole] = rooms;
    let whole = digits(whole, address);
    match rt::place_in_image(address) {
        Some(it) => [
            CStr::from_ptr(rt::libc::program_invocation_name()).to_bytes(),
            b"(+0x",
            digits(place, it),
            b")",
            between,
            whole,
            b"]",
        ],
        None => [b"", b"", b"", b"", b"[0x", whole, b"]"],
    }
}

/// A handler of signals calls it: no `malloc` and no stdio.
pub unsafe fn backtrace_symbols_fd(addresses: *const *mut rt::c_void, count: i32, file: i32) {
    for i in 0..count as usize {
        let mut rooms = [[0u8; 16]; 2];
        let line = pieces(*addresses.add(i) as usize, b"[0x", &mut rooms);
        let mut parts = [rt::libc::iovec { iov_base: c"\n".as_ptr() as *mut rt::c_void, iov_len: 1 }; 8];
        for k in 0..line.len() {
            parts[k] = rt::libc::iovec { iov_base: line[k].as_ptr() as *mut rt::c_void, iov_len: line[k].len() };
        }
        if rt::libc::writev(file, parts.as_ptr(), parts.len() as i32) < 0 {
            return;
        }
    }
}

/// One block of memory, which the caller frees: the lines' addresses, and the lines behind them.
pub unsafe fn backtrace_symbols(addresses: *const *mut rt::c_void, count: i32) -> *mut *mut i8 {
    let count = count as usize;
    let mut size = count * size_of::<*mut i8>();
    for i in 0..count {
        let mut rooms = [[0u8; 16]; 2];
        for it in pieces(*addresses.add(i) as usize, b" [0x", &mut rooms) {
            size += it.len();
        }
        size += 1;
    }
    let lines = rt::alloc::malloc(size) as *mut *mut i8;
    if lines.is_null() {
        return lines;
    }
    let mut at = lines.add(count) as *mut u8;
    for i in 0..count {
        *lines.add(i) = at as *mut i8;
        let mut rooms = [[0u8; 16]; 2];
        for it in pieces(*addresses.add(i) as usize, b" [0x", &mut rooms) {
            core::ptr::copy_nonoverlapping(it.as_ptr(), at, it.len());
            at = at.add(it.len());
        }
        *at = 0;
        at = at.add(1);
    }
    lines
}
