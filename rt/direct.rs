//! Functions of C that are called without the adapter that Rattle puts in front of them: 4 instructions and not 20, where a small `free` has 50, and
//! `memcpy` of a few bytes 10. A function that takes and gives words finds them where Rattle's own functions do, on a stack that is aligned as C wants
//! it. One that is added here must need little of that stack, and must not call back.

use crate::{alloc, c_void, libc};

#[cfg(all(feature = "rattle", not(any(feature = "swap", feature = "interpret"))))]
unsafe extern "C" {
    /// native/direct.c: the addresses of the functions below.
    fn rt_direct_functions() -> *const usize;
}

/// A pointer to a plain function points behind the word with its address. PERF: the functions' words are statics here, so such a pointer is a number that the
/// machine code has, and tools/layout makes `call [rip + word]` of a call, which is what C has for a function of another library.
#[cfg(all(feature = "rattle", not(any(feature = "swap", feature = "interpret"))))]
macro_rules! direct {
    ($($(#[$when:meta])? $number:literal $name:ident($($given:ident: $type:ty),*) -> $result:ty = $of:ident;)*) => {
        mod words {
            $($(#[$when])? pub static $name: crate::Global<usize> = crate::Global::new(0);)*
        }

        /// Finds the functions. `prepare_thread` calls it, which is the first thing that a program does.
        pub(crate) fn prepare() {
            unsafe {
                if *words::malloc.p() == 0 {
                    let found = rt_direct_functions();
                    $($(#[$when])? { *words::$name.p() = *found.add($number); })*
                }
            }
        }

        $(
            $(#[$when])?
            #[inline(always)]
            pub unsafe fn $name($($given: $type),*) -> $result {
                crate::plain::transmute::<*const usize, unsafe fn($($type),*) -> $result>(crate::Pointer::address(words::$name.p()).cast_const().add(1))($($given),*)
            }
        )*
    };
}

/// rustc has no adapters, and the build with `swap` finds its functions in another way.
#[cfg(any(feature = "swap", feature = "interpret", not(feature = "rattle")))]
macro_rules! direct {
    ($($(#[$when:meta])? $number:literal $name:ident($($given:ident: $type:ty),*) -> $result:ty = $of:ident;)*) => {
        pub(crate) fn prepare() {}

        $(
            $(#[$when])?
            #[inline(always)]
            pub unsafe fn $name($($given: $type),*) -> $result {
                $of::$name($($given),*)
            }
        )*
    };
}

direct! {
    0 malloc(size: usize) -> *mut c_void = libc;
    1 calloc(count: usize, size: usize) -> *mut c_void = libc;
    2 realloc(room: *mut c_void, size: usize) -> *mut c_void = libc;
    3 free(room: *mut c_void) -> () = libc;
    4 new_nothrow(size: usize) -> *mut c_void = alloc;
    5 new_aligned_nothrow(size: usize, align: usize) -> *mut c_void = alloc;
    6 memcpy(to: *mut c_void, from: *const c_void, n: usize) -> *mut c_void = libc;
    7 memmove(to: *mut c_void, from: *const c_void, n: usize) -> *mut c_void = libc;
    8 memset(to: *mut c_void, byte: i32, n: usize) -> *mut c_void = libc;
    9 memcmp(a: *const c_void, b: *const c_void, n: usize) -> i32 = libc;
    10 memchr(p: *const c_void, byte: i32, n: usize) -> *mut c_void = libc;
    11 strlen(text: *const i8) -> usize = libc;
    12 pow_of_bits(x: u64, y: u64) -> u64 = floats;
    13 fmod_of_bits(x: u64, y: u64) -> u64 = floats;
    14 new(size: usize) -> *mut c_void = alloc;
    15 new_aligned(size: usize, align: usize) -> *mut c_void = alloc;
    16 delete(room: *mut c_void) -> () = alloc;
    17 delete_aligned(room: *mut c_void, align: usize) -> () = alloc;
    18 malloc_usable_size(room: *mut c_void) -> usize = libc;
    #[cfg(not(feature = "heap"))] 19 operator_new_array(size: usize) -> *mut c_void = alloc;
    #[cfg(not(feature = "heap"))] 20 operator_new_array_aligned(size: usize, align: usize) -> *mut c_void = alloc;
    #[cfg(not(feature = "heap"))] 21 operator_new_array_nothrow(size: usize) -> *mut c_void = alloc;
    #[cfg(not(feature = "heap"))] 22 operator_new_array_aligned_nothrow(size: usize, align: usize) -> *mut c_void = alloc;
    #[cfg(not(feature = "heap"))] 23 operator_delete_array(room: *mut c_void) -> () = alloc;
    #[cfg(not(feature = "heap"))] 24 operator_delete_array_aligned(room: *mut c_void, align: usize) -> () = alloc;
}

#[cfg(any(feature = "swap", feature = "interpret", not(feature = "rattle")))]
mod floats {
    pub unsafe fn pow_of_bits(x: u64, y: u64) -> u64 {
        crate::libc::pow(f64::from_bits(x), f64::from_bits(y)).to_bits()
    }
    pub unsafe fn fmod_of_bits(x: u64, y: u64) -> u64 {
        crate::libc::fmod(f64::from_bits(x), f64::from_bits(y)).to_bits()
    }
}

/// Rattle passes a float as a word through a pointer to a function, so the ones for floats are for bits.
#[inline(always)]
pub fn pow(x: f64, y: f64) -> f64 {
    unsafe { f64::from_bits(pow_of_bits(x.to_bits(), y.to_bits())) }
}

#[inline(always)]
pub fn fmod(x: f64, y: f64) -> f64 {
    unsafe { f64::from_bits(fmod_of_bits(x.to_bits(), y.to_bits())) }
}
