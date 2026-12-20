//! Functions with `...`. A translated one takes `Varargs` in its place, the address of the arguments, and `va![a, b]` writes them where it is called:
//!
//! ```
//! PrintF(c"%d of %s\n".as_ptr(), va![n, name]);
//! ```
//! `va_start` makes C's `va_list` of it, in the form of the System V ABI with no argument in a register, so libc's functions that take one read it.

use crate::libc;
use crate::c_void;

pub use crate::libc::{FILE, fflush, vfprintf, vfscanf, vprintf, vsnprintf, vsprintf, vsscanf};

/// What stands for `...`: the address of the arguments, each in a word of its own.
// PERF: a list that each caller made would be 34 bytes more for each of V8's 26,000 calls, most of them of `V8_Fatal`.
pub type Varargs = *const u64;

/// C's `va_list`, of which that is an array of one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VaList {
    pub gp_offset: u32,
    pub fp_offset: u32,
    pub overflow_arg_area: *mut c_void,
    pub reg_save_area: *mut c_void,
}

/// Where the arguments in general registers end in `reg_save_area`, and those in vector registers after them.
const GENERAL: u32 = 48;
const VECTOR: u32 = 176;

impl VaList {
    /// The list of arguments that lie in these words.
    #[inline(always)]
    pub const fn new(words: Varargs) -> VaList {
        VaList { gp_offset: GENERAL, fp_offset: VECTOR, overflow_arg_area: words.cast_mut().cast(), reg_save_area: core::ptr::null_mut() }
    }

    /// The next argument in general registers or in memory.
    #[inline(always)]
    unsafe fn next_word(this: *mut VaList) -> *mut c_void {
        let offset = (*this).gp_offset;
        if offset < GENERAL {
            (*this).gp_offset = offset.wrapping_add(8);
            (*this).reg_save_area.byte_add(offset as usize)
        } else {
            VaList::in_memory(this, 8, 8)
        }
    }

    #[inline(always)]
    unsafe fn next_float(this: *mut VaList) -> *mut c_void {
        let offset = (*this).fp_offset;
        if offset < VECTOR {
            (*this).fp_offset = offset.wrapping_add(16);
            (*this).reg_save_area.byte_add(offset as usize)
        } else {
            VaList::in_memory(this, 8, 8)
        }
    }

    /// The next argument that is passed in memory, such as a struct of more than 16 bytes.
    #[inline(always)]
    pub unsafe fn in_memory(this: *mut VaList, size: usize, align: usize) -> *mut c_void {
        let mut at = (*this).overflow_arg_area;
        if align > 8 {
            at = ((at as usize).wrapping_add(align.wrapping_sub(1)) & align.wrapping_neg()) as *mut c_void;
        }
        (*this).overflow_arg_area = at.byte_add(size.wrapping_add(7) & !7usize);
        at
    }
}

/// `va_start`: `given` is what the function's caller passed.
#[inline(always)]
pub unsafe fn va_start(list: *mut VaList, given: Varargs) {
    *list = VaList::new(given);
}

/// The same in a library that programs in C++ use (tools/cpp2rt/exports.cc). They give the address of a `va_list` of C's, plus 1.
#[inline(always)]
pub unsafe fn va_start_of_any(list: *mut VaList, given: Varargs) {
    *list = if given as usize & 1 == 0 { VaList::new(given) } else { *((given as usize - 1) as *const VaList) };
}

#[inline(always)]
pub unsafe fn va_copy(to: *mut VaList, from: *const VaList) {
    *to = *from;
}

#[inline(always)]
pub unsafe fn va_end(_list: *mut VaList) {}

/// `va_arg(list, T)`
#[inline(always)]
pub unsafe fn va_arg<T: VaArg>(list: *mut VaList) -> T {
    T::take(list)
}

/// What can be passed for `...`. C++ has made a small number an `int` and a `float` a `double` before.
pub trait VaArg: Copy {
    fn word(self) -> u64;
    unsafe fn take(list: *mut VaList) -> Self;
}

macro_rules! argument {
    ($($name:ty)*) => { $(impl VaArg for $name {
        #[inline(always)]
        fn word(self) -> u64 {
            self as u64
        }
        #[inline(always)]
        unsafe fn take(list: *mut VaList) -> Self {
            *VaList::next_word(list).cast::<$name>()
        }
    })* };
}
argument! { i32 u32 i64 u64 isize usize }

impl VaArg for f64 {
    #[inline(always)]
    fn word(self) -> u64 {
        self.to_bits()
    }
    #[inline(always)]
    unsafe fn take(list: *mut VaList) -> Self {
        *VaList::next_float(list).cast::<f64>()
    }
}

impl<T> VaArg for *mut T {
    #[inline(always)]
    fn word(self) -> u64 {
        self as usize as u64
    }
    #[inline(always)]
    unsafe fn take(list: *mut VaList) -> Self {
        *VaList::next_word(list).cast::<*mut T>()
    }
}

impl<T> VaArg for *const T {
    #[inline(always)]
    fn word(self) -> u64 {
        self as usize as u64
    }
    #[inline(always)]
    unsafe fn take(list: *mut VaList) -> Self {
        *VaList::next_word(list).cast::<*const T>()
    }
}

/// These arguments for a function with `...`. They live until the end of the statement around it.
#[macro_export]
macro_rules! va {
    () => { core::ptr::null::<u64>() };
    ($($argument:expr),+ $(,)?) => { (&[$($crate::VaArg::word($argument)),+]).as_ptr() };
}

/// V8's `CHECK(a)`: `rt::check!(a, V8_Fatal, c"a");`. A build that says where has the file and the line before the text. Any other assertion has what it does
/// if it fails, which never returns: `rt::check!(a, fail());`.
// A `match`, because Rattle takes `!flag` for `flag != 1`: it asks again where the code before has asked `flag != 0`, and keeps the call for that. An `else`
// counts as one more way through the function, so fewer functions are inlined.
#[macro_export]
macro_rules! check {
    ($condition:expr, $failed:expr) => {
        match $condition {
            false => $failed,
            true => {}
        }
    };
    ($condition:expr, $fatal:path, $text:literal) => {
        match $condition {
            false => $fatal(c"Check failed: %s.".as_ptr().into(), $crate::va![$text.as_ptr()]),
            true => {}
        }
    };
    ($condition:expr, $fatal:path, $file:literal, $line:literal, $text:literal) => {
        match $condition {
            false => $fatal($file.as_ptr().into(), $line, c"Check failed: %s.".as_ptr().into(), $crate::va![$text.as_ptr()]),
            true => {}
        }
    };
}

/// V8's `UNREACHABLE()`: `rt::fatal!(V8_Fatal, c"unreachable code");`, and `FATAL("..")` with nothing but a text.
#[macro_export]
macro_rules! fatal {
    ($fatal:path, $text:literal) => { $fatal($text.as_ptr().into(), $crate::va!()) };
    ($fatal:path, $file:literal, $line:literal, $text:literal) => { $fatal($file.as_ptr().into(), $line, $text.as_ptr().into(), $crate::va!()) };
}

/// `DCHECK(a)`, with `V8_Dcheck`. A program may have put a handler of its own behind it, which returns.
///
/// `rt::dcheck!(a);` stands in the source of a release build, where it is nothing at all. With the feature `dchecks`, the program looks, and ends if `a` is false.
#[macro_export]
macro_rules! dcheck {
    ($condition:expr) => {
        #[cfg(feature = "dchecks")]
        {
            if !$condition {
                $crate::dcheck_failed(stringify!($condition), file!(), line!());
            }
        }
    };
    ($condition:expr, $failed:path, $text:literal) => {
        if !$condition {
            $failed($text.as_ptr().into());
        }
    };
    ($condition:expr, $failed:path, $file:literal, $line:literal, $text:literal) => {
        if !$condition {
            $failed($file.as_ptr().into(), $line, $text.as_ptr().into());
        }
    };
}

// libc's functions with `...`, by those that take a list: `printf(c"%d".as_ptr(), va![n])`.
macro_rules! with_list {
    ($($name:ident $of_list:ident ($($parameter:ident: $type:ty),*);)*) => { $(
        pub unsafe fn $name($($parameter: $type,)* rest: Varargs) -> i32 {
            let mut list = VaList::new(rest);
            libc::$of_list($($parameter,)* &raw mut list)
        }
    )* };
}
with_list! {
    printf vprintf (format: *const i8);
    sprintf vsprintf (to: *mut i8, format: *const i8);
    snprintf vsnprintf (to: *mut i8, size: usize, format: *const i8);
    scanf vscanf (format: *const i8);
    sscanf vsscanf (from: *const i8, format: *const i8);
}

// The program may have a type of its own for libc's `FILE`.
pub unsafe fn fprintf<File>(file: *mut File, format: *const i8, rest: Varargs) -> i32 {
    let mut list = VaList::new(rest);
    libc::vfprintf(file.cast(), format, &raw mut list)
}

pub unsafe fn fscanf<File>(file: *mut File, format: *const i8, rest: Varargs) -> i32 {
    let mut list = VaList::new(rest);
    libc::vfscanf(file.cast(), format, &raw mut list)
}
