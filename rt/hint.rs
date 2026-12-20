//! What tells the compiler something, and ways to stop.

/// `__builtin_unreachable`. If it is reached all the same, a build without optimization stops there.
#[inline(always)]
pub fn unreachable() -> ! {
    if cfg!(debug_assertions) {
        trap();
    }
    unsafe { core::hint::unreachable_unchecked() }
}

/// `__builtin_assume`
// PERF: Rattle would test the condition, and trap if it is false. So it learns nothing here.
#[inline(always)]
pub fn assume(_condition: bool) {
    #[cfg(not(feature = "rattle"))]
    unsafe {
        core::hint::assert_unchecked(_condition)
    };
}

// Rattle's optimizer takes no advice on branches but from a profile, and from calls of `#[cold]` functions.
#[inline(always)]
pub fn likely(condition: bool) -> bool {
    condition
}

#[inline(always)]
pub fn unlikely(condition: bool) -> bool {
    condition
}

/// `__builtin_trap`: an instruction that isn't one, which ends the process with SIGILL.
#[cold]
#[inline(never)]
pub fn trap() -> ! {
    #[cfg(feature = "rattle")]
    core::process::abort();
    #[cfg(not(feature = "rattle"))]
    unsafe {
        core::arch::asm!("ud2", options(noreturn, nomem, nostack))
    }
}

/// A number became an enum of Rust that has no such enumerator.
#[cold]
#[inline(never)]
pub const fn no_enumerator() -> ! {
    panic!("no enumerator has this number")
}

/// Stands for code that is not translated yet: says so with its name, and ends the process.
#[cold]
#[inline(never)]
pub fn gap<T>(what: &str) -> T {
    unsafe {
        let text = b"rt: not translated: ";
        crate::libc::write(2, text.as_ptr().cast(), text.len());
        crate::libc::write(2, what.as_ptr().cast(), what.len());
        crate::libc::write(2, b"\n".as_ptr().cast(), 1);
        crate::libc::abort()
    }
}

/// Says which `rt::dcheck!` failed, as V8's DCHECK does, and ends the process.
#[cold]
#[inline(never)]
pub fn dcheck_failed(what: &str, file: &str, line: u32) -> ! {
    let (mut digits, mut at, mut rest) = ([0u8; 10], 10, line);
    while at == 10 || rest != 0 {
        at -= 1;
        digits[at] = b'0' + (rest % 10) as u8;
        rest /= 10;
    }
    for text in [b"\n\n#\n# Fatal error in ", file.as_bytes(), b", line ", &digits[at..], b"\n# Debug check failed: ", what.as_bytes(), b".\n#\n"] {
        unsafe { crate::libc::write(2, text.as_ptr().cast(), text.len()) };
    }
    crate::trap()
}

/// What a table of virtual functions has for one without a body.
#[cold]
#[inline(never)]
pub fn pure_virtual() -> ! {
    gap("a call of a pure virtual function")
}

/// Keeps a value from the optimizer: it is computed, and nothing is known of the result.
#[inline(always)]
pub fn opaque<T>(value: T) -> T {
    core::hint::black_box(value)
}
