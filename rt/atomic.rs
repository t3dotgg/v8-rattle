//! Atomic operations on raw memory, by the names of clang's `__c11_atomic_*` builtins without the prefix. `T` is any type of 1, 2, 4, 8 or 16 bytes. The orders are
//! numbers, as in C, and constants in nearly all calls.
//!
//! x86-64 has no weaker loads and stores than acquire and release, so the orders only tell the compiler what it may move.

use crate::bit_cast;
use core::sync::atomic::{AtomicU8, AtomicU16, AtomicU32, AtomicU64, Ordering};

pub const RELAXED: i32 = 0;
pub const CONSUME: i32 = 1;
pub const ACQUIRE: i32 = 2;
pub const RELEASE: i32 = 3;
pub const ACQ_REL: i32 = 4;
pub const SEQ_CST: i32 = 5;

#[cfg(feature = "swap")]
use crate::libc::*;

#[cfg(not(feature = "swap"))]
unsafe extern "C" {
    fn rt_atomic_load_16(p: *mut u8, result: *mut u8);
    fn rt_atomic_exchange_16(p: *mut u8, value: *const u8, old: *mut u8);
    fn rt_atomic_compare_exchange_16(p: *mut u8, expected: *mut u8, desired: *const u8) -> bool;
}

#[inline(always)]
fn load_order(order: i32) -> Ordering {
    match order {
        RELAXED => Ordering::Relaxed,
        SEQ_CST => Ordering::SeqCst,
        _ => Ordering::Acquire,
    }
}

#[inline(always)]
fn store_order(order: i32) -> Ordering {
    match order {
        RELAXED => Ordering::Relaxed,
        SEQ_CST => Ordering::SeqCst,
        _ => Ordering::Release,
    }
}

#[inline(always)]
fn full_order(order: i32) -> Ordering {
    match order {
        RELAXED => Ordering::Relaxed,
        CONSUME | ACQUIRE => Ordering::Acquire,
        RELEASE => Ordering::Release,
        ACQ_REL => Ordering::AcqRel,
        _ => Ordering::SeqCst,
    }
}

/// Runs a piece of code with the atomic type and the number type of `T`'s size.
macro_rules! by_size {
    ($t:ty, |$atomic:ident, $number:ident| $body:expr, else $other:expr) => { by_size!($t, AtomicU64 u64, |$atomic, $number| $body, else $other) };
    ($t:ty, $atomic_word:ident $word:ident, |$atomic:ident, $number:ident| $body:expr, else $other:expr) => {
        match size_of::<$t>() {
            1 => { type $atomic = AtomicU8; type $number = u8; $body }
            2 => { type $atomic = AtomicU16; type $number = u16; $body }
            4 => { type $atomic = AtomicU32; type $number = u32; $body }
            8 => { type $atomic = $atomic_word; type $number = $word; $body }
            _ => $other,
        }
    };
}

/// The same for what only moves values. Rattle's interpreter forgets where a pointer points to if it goes through a number, so a word is a pointer there.
macro_rules! by_size_moved {
    ($t:ty, |$atomic:ident, $number:ident| $body:expr, else $other:expr) => { by_size!($t, AtomicWord Word, |$atomic, $number| $body, else $other) };
}
#[cfg(not(feature = "interpret"))]
type Word = u64;
#[cfg(not(feature = "interpret"))]
type AtomicWord = AtomicU64;
#[cfg(feature = "interpret")]
type Word = *mut u8;
#[cfg(feature = "interpret")]
type AtomicWord = core::sync::atomic::AtomicPtr<u8>;

// To the optimizer an atomic is a call: it forgets all that it has loaded, and moves nothing across it. A plain load or store is free of that, and it is one instruction of
// x86-64 too, which other threads see whole. The optimizer may join two of them, and take one out of a loop without a call.
//
// But where code needs only a part of a word that it has loaded (the low half, a byte), Rattle may load that part *again*. If another thread has written in between, the parts
// come from two values, and C++ promises one. So a relaxed load of 4 or 8 bytes is a real atomic. Nobody takes a byte out of a number of two bytes that changes meanwhile.
// A store of a number is one instruction in any case; a struct could go field by field.
// `tools/twice.py` finds second loads in a finished program. The test `atomic/relaxed_loops` fails at O3 if this is wrong.
//
// rustc makes the same code of both, and ThreadSanitizer has to see which ones are atomic. So has Rattle's interpreter.
const IS_PLAIN: bool = cfg!(all(feature = "rattle", not(feature = "interpret")));

#[inline(always)]
pub unsafe fn atomic_load<T: Copy>(p: *const T, order: i32) -> T {
    if IS_PLAIN && order == RELAXED && size_of::<T>() <= 2 {
        return by_size_moved!(T, |A, N| bit_cast::<N, T>(*p.cast::<N>()), else *p);
    }
    let order = load_order(order);
    by_size_moved!(T, |A, N| bit_cast::<N, T>((*p.cast::<A>()).load(order)), else {
        let mut result = crate::uninit::<T>();
        rt_atomic_load_16(p.cast::<u8>().cast_mut(), (&raw mut result).cast());
        result
    })
}

/// A relaxed load of a word whose parts nobody asks for: a compressed pointer or a Smi, a handle, a length. It can be a plain one, see above.
#[inline(always)]
pub unsafe fn atomic_load_undivided<T: Copy>(p: *const T) -> T {
    if IS_PLAIN { *p } else { atomic_load(p, RELAXED) }
}

#[inline(always)]
pub unsafe fn atomic_store<T: Copy>(p: *mut T, value: T, order: i32) {
    if IS_PLAIN && order == RELAXED && size_of::<T>() <= 8 {
        return by_size_moved!(T, |A, N| *p.cast::<N>() = bit_cast::<T, N>(value), else *p = value);
    }
    let order = store_order(order);
    by_size_moved!(T, |A, N| (*p.cast::<A>()).store(bit_cast::<T, N>(value), order), else {
        let mut old = crate::uninit::<T>();
        rt_atomic_exchange_16(p.cast(), (&raw const value).cast(), (&raw mut old).cast());
    })
}

/// `__c11_atomic_init`, which isn't atomic.
#[inline(always)]
pub unsafe fn atomic_init<T: Copy>(p: *mut T, value: T) {
    *p = value;
}

#[inline(always)]
pub unsafe fn atomic_exchange<T: Copy>(p: *mut T, value: T, order: i32) -> T {
    let order = full_order(order);
    by_size_moved!(T, |A, N| bit_cast::<N, T>((*p.cast::<A>()).swap(bit_cast::<T, N>(value), order)), else {
        let mut old = crate::uninit::<T>();
        rt_atomic_exchange_16(p.cast(), (&raw const value).cast(), (&raw mut old).cast());
        old
    })
}

/// If `*p` is `*expected`, writes `desired` and returns true. Otherwise writes what is there to `*expected`.
#[inline(always)]
pub unsafe fn atomic_compare_exchange_strong<T: Copy>(p: *mut T, expected: *mut T, desired: T, order: i32, failure: i32) -> bool {
    let (order, failure) = (full_order(order), load_order(failure));
    by_size_moved!(T, |A, N| {
        match (*p.cast::<A>()).compare_exchange(*expected.cast::<N>(), bit_cast::<T, N>(desired), order, failure) {
            Ok(_) => true,
            Err(now) => {
                *expected.cast::<N>() = now;
                false
            }
        }
    }, else rt_atomic_compare_exchange_16(p.cast(), expected.cast(), (&raw const desired).cast()))
}

/// If `*p` is `expected`, writes `desired`. Returns what was there, so nothing has to be kept in memory: one compare says how it went.
#[inline(always)]
pub unsafe fn atomic_compare_and_swap<T: Copy>(p: *mut T, expected: T, desired: T, order: i32, failure: i32) -> T {
    let (order, failure) = (full_order(order), load_order(failure));
    by_size!(T, |A, N| {
        match (*p.cast::<A>()).compare_exchange(bit_cast::<T, N>(expected), bit_cast::<T, N>(desired), order, failure) {
            Ok(there) | Err(there) => bit_cast::<N, T>(there),
        }
    }, else crate::trap())
}

/// Sets the bits of `mask`, a number of 1 to 8 bytes. Returns false if all were set. x86-64 has no instruction for that which says what was there, but for a single bit.
/// Not for a constant `mask` of whole bytes, for which the first load would be done twice, see `atomic_load_undivided`.
#[inline(always)]
pub unsafe fn atomic_set_bits<T: Copy>(p: *mut T, mask: T, order: i32) -> bool {
    by_size!(T, |A, N| {
        let mask = bit_cast::<T, N>(mask);
        let mut old = bit_cast::<T, N>(atomic_load_undivided::<T>(p));
        loop {
            if old & mask == mask {
                return false;
            }
            let there = bit_cast::<T, N>(atomic_compare_and_swap::<T>(p, bit_cast::<N, T>(old), bit_cast::<N, T>(old | mask), order, RELAXED));
            if there == old {
                return true;
            }
            old = there;
        }
    }, else crate::trap())
}

/// On x86-64 it doesn't fail without a reason either.
#[inline(always)]
pub unsafe fn atomic_compare_exchange_weak<T: Copy>(p: *mut T, expected: *mut T, desired: T, order: i32, failure: i32) -> bool {
    atomic_compare_exchange_strong(p, expected, desired, order, failure)
}

macro_rules! fetch {
    ($($(#[$doc:meta])* $name:ident $method:ident;)*) => { $(
        $(#[$doc])*
        #[inline(always)]
        pub unsafe fn $name<T: Copy>(p: *mut T, value: T, order: i32) -> T {
            let order = full_order(order);
            by_size!(T, |A, N| bit_cast::<N, T>((*p.cast::<A>()).$method(bit_cast::<T, N>(value), order)), else crate::trap())
        }
    )* };
}
fetch! {
    /// For numbers, which wrap. See `atomic_fetch_add_pointer` for pointers.
    atomic_fetch_add fetch_add;
    atomic_fetch_sub fetch_sub;
}

// x86-64 has no instruction for these that says what was there before. Rattle makes such a loop of `fetch_or` as well, but compares through memory.
macro_rules! fetch_in_loop {
    ($($name:ident |$old:ident, $value:ident| $new:expr;)*) => { $(
        #[inline(always)]
        pub unsafe fn $name<T: Copy>(p: *mut T, value: T, order: i32) -> T {
            by_size!(T, |A, N| {
                let $value = bit_cast::<T, N>(value);
                let mut $old = bit_cast::<T, N>(atomic_load::<T>(p, RELAXED));
                loop {
                    let there = bit_cast::<T, N>(atomic_compare_and_swap::<T>(p, bit_cast::<N, T>($old), bit_cast::<N, T>($new), order, RELAXED));
                    if there == $old {
                        return bit_cast::<N, T>(there);
                    }
                    $old = there;
                }
            }, else crate::trap())
        }
    )* };
}
fetch_in_loop! {
    atomic_fetch_and |old, value| old & value;
    atomic_fetch_or |old, value| old | value;
    atomic_fetch_xor |old, value| old ^ value;
    atomic_fetch_nand |old, value| !(old & value);
}

macro_rules! change {
    ($($name:ident $before:ident |$old:ident, $value:ident| $new:expr;)*) => { $(
        /// GNU's `__atomic_*_fetch`, which gives the new number.
        #[inline(always)]
        pub unsafe fn $name<T: Copy>(p: *mut T, value: T, order: i32) -> T {
            by_size!(T, |A, N| {
                let $value = bit_cast::<T, N>(value);
                let $old = bit_cast::<T, N>($before::<T>(p, value, order));
                bit_cast::<N, T>($new)
            }, else crate::trap())
        }
    )* };
}
change! {
    atomic_add_fetch atomic_fetch_add |old, value| old.wrapping_add(value);
    atomic_sub_fetch atomic_fetch_sub |old, value| old.wrapping_sub(value);
    atomic_and_fetch atomic_fetch_and |old, value| old & value;
    atomic_or_fetch atomic_fetch_or |old, value| old | value;
    atomic_xor_fetch atomic_fetch_xor |old, value| old ^ value;
    atomic_nand_fetch atomic_fetch_nand |old, value| !(old & value);
}

/// GNU's `__sync_bool_compare_and_swap`
#[inline(always)]
pub unsafe fn sync_bool_compare_and_swap<T: Copy>(p: *mut T, expected: T, desired: T) -> bool {
    let mut seen = expected;
    atomic_compare_exchange_strong(p, &raw mut seen, desired, SEQ_CST, SEQ_CST)
}

/// GNU's `__sync_val_compare_and_swap`, which gives what was there.
#[inline(always)]
pub unsafe fn sync_val_compare_and_swap<T: Copy>(p: *mut T, expected: T, desired: T) -> T {
    let mut seen = expected;
    atomic_compare_exchange_strong(p, &raw mut seen, desired, SEQ_CST, SEQ_CST);
    seen
}

/// Moves a pointer by a number of bytes, as GNU's `__atomic_fetch_add` does, and returns the old one.
#[inline(always)]
pub unsafe fn atomic_fetch_add_bytes<T>(p: *mut *mut T, bytes: isize, order: i32) -> *mut T {
    (*p.cast::<AtomicU64>()).fetch_add(bytes as u64, full_order(order)) as usize as *mut T
}

#[inline(always)]
pub unsafe fn atomic_fetch_sub_bytes<T>(p: *mut *mut T, bytes: isize, order: i32) -> *mut T {
    atomic_fetch_add_bytes(p, bytes.wrapping_neg(), order)
}

/// Moves a pointer by `count` objects, and returns the old one.
#[inline(always)]
pub unsafe fn atomic_fetch_add_pointer<T>(p: *mut *mut T, count: isize, order: i32) -> *mut T {
    let bytes = count.wrapping_mul(size_of::<T>() as isize) as u64;
    (*p.cast::<AtomicU64>()).fetch_add(bytes, full_order(order)) as usize as *mut T
}

#[inline(always)]
pub unsafe fn atomic_fetch_sub_pointer<T>(p: *mut *mut T, count: isize, order: i32) -> *mut T {
    atomic_fetch_add_pointer(p, count.wrapping_neg(), order)
}

#[inline(always)]
pub fn atomic_thread_fence(order: i32) {
    match order {
        RELAXED => {}
        CONSUME | ACQUIRE => core::sync::atomic::fence(Ordering::Acquire),
        RELEASE => core::sync::atomic::fence(Ordering::Release),
        ACQ_REL => core::sync::atomic::fence(Ordering::AcqRel),
        _ => core::sync::atomic::fence(Ordering::SeqCst),
    }
}

/// Only for the compiler.
#[inline(always)]
pub fn atomic_signal_fence(order: i32) {
    if order != RELAXED {
        core::sync::atomic::compiler_fence(Ordering::AcqRel);
    }
}

#[inline(always)]
pub unsafe fn atomic_flag_test_and_set(p: *mut bool, order: i32) -> bool {
    atomic_exchange(p, true, order)
}

#[inline(always)]
pub unsafe fn atomic_flag_clear(p: *mut bool, order: i32) {
    atomic_store(p, false, order);
}

/// A read of a `volatile`: it is done once, where it is written. Rattle has no volatile accesses, but it never removes or joins atomic ones. LLVM does, if nobody
/// else can see the variable.
#[inline(always)]
pub unsafe fn load_volatile<T: Copy>(p: *const T) -> T {
    #[cfg(not(feature = "rattle"))]
    return p.read_volatile();
    #[cfg(feature = "rattle")]
    by_size_moved!(T, |Atomic, Number| bit_cast::<Number, T>((*p.cast::<Atomic>()).load(Ordering::Relaxed)), else *p)
}

#[cfg(not(sanitizer))]
#[inline(always)]
pub unsafe fn store_volatile<T: Copy>(p: *mut T, value: T) {
    #[cfg(not(feature = "rattle"))]
    return p.write_volatile(value);
    #[cfg(feature = "rattle")]
    by_size_moved!(T, |Atomic, Number| (*p.cast::<Atomic>()).store(bit_cast::<T, Number>(value), Ordering::Relaxed), else *p = value)
}

/// With a sanitizer the write has no check: V8 fills memory that nobody may touch by volatile writes, in a function that asks for none (cppgc's `NoSanitizeMemset`).
#[cfg(sanitizer)]
#[sanitize(address = "off")]
pub unsafe fn store_volatile<T: Copy>(p: *mut T, value: T) {
    *p = value;
}
