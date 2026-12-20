//! Thread locals.
//!
//! ```
//! rt::thread_local! {
//!     static CURRENT_ISOLATE: *mut Isolate;            // zero at first
//!     static DEPTH: i32 = 5;
//!     static COUNTERS: Counters => |this| unsafe {     // thread_local Counters counters(5);
//!         Counters::ctor(this, 5);
//!         at_thread_exit!(this);
//!     };
//! }
//! (*CURRENT_ISOLATE.p()) = isolate;
//! ```
//! The first form costs two instructions at each use, the others also a test of whether this thread has the value yet. A signal handler may read
//! only the first form.

use crate::{Destroy, Made, c_callback, c_void, libc, made};

/// The address of a thread's value, which is made at its first use there.
#[inline(always)]
pub unsafe fn started<T>(value: *mut T, is_set: *mut bool, start: fn() -> T) -> *mut T {
    if !*is_set {
        *is_set = true;
        value.write(start());
    }
    value
}

/// The same for a value that is built in its place. If building it needs the value, it gets what there is so far, as in C++.
#[inline(always)]
pub unsafe fn built<T>(value: *mut T, is_set: *mut bool, build: unsafe fn(Made<T>)) -> *mut T {
    if !*is_set {
        build_first(value, is_set, build);
    }
    value
}

#[cold]
#[inline(never)]
unsafe fn build_first<T>(value: *mut T, is_set: *mut bool, build: unsafe fn(Made<T>)) {
    *is_set = true;
    build(made(value));
}

/// What to destroy at a thread's end.
struct AtThreadExit {
    destroy: unsafe fn(*mut c_void),
    object: *mut c_void,
}

/// Destroys the object when this thread ends, the last one first.
// With a closure for the same reason as `at_exit!`.
#[macro_export]
macro_rules! at_thread_exit {
    ($object:expr) => {
        $crate::at_thread_exit($object, |it| unsafe { $crate::Destroy::destroy(it) })
    };
}

pub unsafe fn at_thread_exit<T>(object: *mut T, destroy: unsafe fn(*mut T)) {
    // glibc wants to know which library this is, so that nobody unloads it before.
    static HERE: u8 = 0;
    let row = crate::alloc::calloc(1, size_of::<AtThreadExit>()).cast::<AtThreadExit>();
    row.write(AtThreadExit { destroy: crate::same_bytes(destroy), object: object.cast() });
    libc::__cxa_thread_atexit_impl(c_callback(run_at_thread_exit as unsafe fn(*mut c_void)), row.cast(), (&raw const HERE).cast_mut().cast());
}

unsafe fn run_at_thread_exit(row: *mut c_void) {
    let AtThreadExit { destroy, object } = row.cast::<AtThreadExit>().read();
    crate::alloc::free(row);
    destroy(object);
}

/// Each name is a type without fields, whose method `p` gives the address of this thread's value.
#[cfg(not(feature = "swap"))]
#[macro_export]
macro_rules! thread_local {
    ($($(#[$note:meta])* $visible:vis static $name:ident: $type:ty $(= $start:expr)? $(=> $build:expr)?;)*) => { $(
        $(#[$note])*
        #[derive(Clone, Copy)]
        $visible struct $name;

        impl $name {
            #[inline(always)]
            pub fn p(self) -> $crate::Made<$type> {
                $crate::made($crate::this_thread!($type $(, $start)? $(=> $build)?))
            }
        }
    )* };
}

/// A new thread local that starts as zeros, or with a value.
// Rattle's `#[thread_local]` takes no value, and only numbers and raw pointers. So it is an array of numbers.
#[cfg(feature = "rattle")]
#[macro_export]
macro_rules! this_thread {
    ($type:ty) => {{
        #[thread_local]
        static VALUE: core::cell::UnsafeCell<[u64; (size_of::<$type>() + 7) / 8]>;
        const _: () = assert!(align_of::<$type>() <= 8);
        unsafe { VALUE.get().cast::<$type>() }
    }};
    ($type:ty, $start:expr) => {{
        #[thread_local]
        static IS_SET: core::cell::UnsafeCell<bool>;
        unsafe { $crate::started($crate::this_thread!($type), IS_SET.get(), || $start) }
    }};
    ($type:ty => $build:expr) => {{
        #[thread_local]
        static IS_SET: core::cell::UnsafeCell<bool>;
        unsafe { $crate::built($crate::this_thread!($type), IS_SET.get(), $build) }
    }};
}

#[cfg(not(feature = "rattle"))]
#[macro_export]
macro_rules! this_thread {
    ($type:ty) => {{
        std::thread_local! { static VALUE: $crate::Global<$type> = const { $crate::Global::zeroed() } }
        VALUE.with(|it| $crate::Pointer::address(it.p()))
    }};
    ($type:ty, $start:expr) => {{
        std::thread_local! { static IS_SET: $crate::Global<bool> = const { $crate::Global::zeroed() } }
        unsafe { $crate::started($crate::this_thread!($type), IS_SET.with(|it| $crate::Pointer::address(it.p())), || $start) }
    }};
    ($type:ty => $build:expr) => {{
        std::thread_local! { static IS_SET: $crate::Global<bool> = const { $crate::Global::zeroed() } }
        unsafe { $crate::built($crate::this_thread!($type), IS_SET.with(|it| $crate::Pointer::address(it.p())), $build) }
    }};
}
