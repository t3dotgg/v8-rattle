//! Variables inside of functions, which are made when the function first gets there, and the end of the program.
//!
//! ```
//! static VALUE: Global<Table> = Global::zeroed();     // static Table value(5);
//! static VALUE_GUARD: StaticGuard = StaticGuard::new();
//! if VALUE_GUARD.begin() {
//!     Table::ctor(VALUE.p(), 5);
//!     at_exit!(VALUE.p());
//!     VALUE_GUARD.end();
//! }
//! ```

use crate::{Destroy, libc};
use crate::c_void;
use core::sync::atomic::{AtomicU32, Ordering};

/// Guards one variable, as C++'s `__cxa_guard_acquire` and `__cxa_guard_release` do: another thread waits until the value is made.
#[repr(transparent)]
pub struct StaticGuard(AtomicU32);

const NEW: u32 = 0;
const DONE: u32 = 1;
const RUNNING: u32 = 2;
const AWAITED: u32 = 3;

impl StaticGuard {
    pub const fn new() -> Self {
        StaticGuard(AtomicU32::new(NEW))
    }

    /// Whether the caller has to make the value and then call `end`.
    #[inline(always)]
    pub fn begin(&self) -> bool {
        self.0.load(Ordering::Acquire) != DONE && self.begin_slowly()
    }

    #[cold]
    #[inline(never)]
    fn begin_slowly(&self) -> bool {
        loop {
            match self.0.compare_exchange(NEW, RUNNING, Ordering::AcqRel, Ordering::Acquire) {
                Ok(_) => return true,
                Err(DONE) => return false,
                Err(RUNNING) => {
                    if self.0.compare_exchange(RUNNING, AWAITED, Ordering::AcqRel, Ordering::Acquire).is_ok() {
                        self.wait();
                    }
                }
                Err(_) => self.wait(),
            }
        }
    }

    fn wait(&self) {
        unsafe { libc::futex(self.0.as_ptr(), libc::FUTEX_WAIT_PRIVATE, AWAITED) };
    }

    #[cold]
    #[inline(never)]
    pub fn end(&self) {
        if self.0.swap(DONE, Ordering::AcqRel) == AWAITED {
            unsafe { libc::futex(self.0.as_ptr(), libc::FUTEX_WAKE_PRIVATE, i32::MAX as u32) };
        }
    }
}

/// What to destroy at the program's end.
struct AtExit {
    destroy: unsafe fn(*mut c_void),
    object: *mut c_void,
}

#[cfg(feature = "swap")]
pub use crate::swap::at_exit;

/// Destroys the object when the program ends, in the same row as what libc's `atexit` and C++'s global variables have there: the last one first.
// The closure is one of the function that starts the object, so its address is a constant. For a generic function's, Rattle makes tables as the program runs.
#[macro_export]
macro_rules! at_exit {
    ($object:expr) => {
        $crate::at_exit($object, |it| unsafe { $crate::Destroy::destroy(it) })
    };
}

#[cfg(not(feature = "swap"))]
pub unsafe fn at_exit<T>(object: *mut T, destroy: unsafe fn(*mut T)) {
    // Which library this is. Without one the sanitizers' `__cxa_atexit` forgets the object.
    static HERE: u8 = 0;
    let row = crate::alloc::calloc(1, size_of::<AtExit>()).cast::<AtExit>();
    row.write(AtExit { destroy: crate::same_bytes(destroy), object: object.cast() });
    libc::__cxa_atexit(run_at_exit, row.cast(), (&raw const HERE).cast_mut().cast());
}

/// Calls a function when the program ends, as `__attribute__((destructor))` asks for.
pub unsafe fn at_end(f: unsafe fn()) {
    struct Call(unsafe fn());
    impl Destroy for Call {
        unsafe fn destroy(this: *mut Self) {
            let call = Box::from_raw(this);
            (call.0)()
        }
    }
    crate::at_exit!(Box::into_raw(Box::new(Call(f))));
}

unsafe extern "C" fn run_at_exit(row: *mut c_void) {
    let AtExit { destroy, object } = row.cast::<AtExit>().read();
    libc::free(row); // nobody has a pointer to it any more, which LeakSanitizer reports
    destroy(object);
}

/// `exit`: runs what waits for the program's end, and writes what stdio still has.
pub fn exit(code: i32) -> ! {
    unsafe { libc::exit(code) }
}

/// The arguments of C's `main`: their number, and an array of the texts that ends with null. It is a new copy, which the program may change.
/// It lives as long as the program, as in C: one piece of memory, so the texts are there even if the program takes them out of the array,
/// and `ALL` says that it isn't lost.
pub fn args() -> (i32, *mut *mut i8) {
    args_from(std::env::args_os().collect())
}

/// The same from given ones. Rattle's interpreter has none for a program (tools/sanitize/interpret.py).
pub fn args_from(all: Vec<std::ffi::OsString>) -> (i32, *mut *mut i8) {
    static ALL: core::sync::atomic::AtomicPtr<*mut i8> = core::sync::atomic::AtomicPtr::new(core::ptr::null_mut());
    let head = all.len().wrapping_add(1).wrapping_mul(8);
    let mut size = head;
    for text in &all {
        size = size.wrapping_add(text.len()).wrapping_add(1);
    }
    unsafe {
        // calloc: with `--trace=lines` the program's own blocks come from malloc, and this isn't one of them (tools/debug/memory).
        let list = libc::calloc(1, size).cast::<*mut i8>();
        let mut next = list.cast::<u8>().add(head);
        let mut i = 0usize;
        while i < all.len() {
            let text = std::os::unix::ffi::OsStrExt::as_bytes(all[i].as_os_str());
            core::ptr::copy_nonoverlapping(text.as_ptr(), next, text.len());
            *next.add(text.len()) = 0;
            *list.add(i) = next.cast();
            next = next.add(text.len().wrapping_add(1));
            i = i.wrapping_add(1);
        }
        *list.add(i) = core::ptr::null_mut();
        ALL.store(list, core::sync::atomic::Ordering::Relaxed);
        (all.len() as i32, list)
    }
}
