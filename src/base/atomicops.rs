// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/atomicops.h

use crate::lib::atomic::{MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, atomic_ref, atomic_thread_fence};
use crate::src::base::logging::unreachable;
use crate::src::base::macros::is_aligned;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::atomicops::release_compare_and_swap;

#[inline]
pub unsafe fn seq_cst_memory_fence() { atomic_thread_fence(MEMORY_ORDER_SEQ_CST); }

pub trait RelaxedCompareAndSwap<T>: Sized {
    unsafe fn relaxed_compare_and_swap(ptr: Self, old_value: T, new_value: T) -> T;
}

/// Atomically execute:
///   result = *ptr;
///   if (result == old_value)
///     *ptr = new_value;
///   return result;
///
/// I.e. replace |*ptr| with |new_value| if |*ptr| used to be |old_value|.
/// Always return the value of |*ptr| before the operation.
/// Acquire, Relaxed, Release correspond to standard C++ memory orders.
#[inline(always)]
pub unsafe fn relaxed_compare_and_swap_i32(ptr: *mut i32, old_value: i32, new_value: i32) -> i32 {
    rt::atomic_compare_and_swap(ptr, old_value, new_value, rt::RELAXED, rt::RELAXED)
}

#[inline(always)]
pub unsafe fn relaxed_compare_and_swap_isize(ptr: *mut isize, old_value: isize, new_value: isize) -> isize {
    rt::atomic_compare_and_swap(ptr, old_value, new_value, rt::RELAXED, rt::RELAXED)
}

impl RelaxedCompareAndSwap<i32> for *mut i32 {
    #[inline(always)]
    unsafe fn relaxed_compare_and_swap(ptr: Self, old_value: i32, new_value: i32) -> i32 {
        relaxed_compare_and_swap_i32(ptr, old_value, new_value)
    }
}

impl RelaxedCompareAndSwap<isize> for *mut isize {
    #[inline(always)]
    unsafe fn relaxed_compare_and_swap(ptr: Self, old_value: isize, new_value: isize) -> isize {
        relaxed_compare_and_swap_isize(ptr, old_value, new_value)
    }
}

#[inline(always)]
pub unsafe fn acquire_release_compare_and_swap(ptr: *mut isize, old_value: isize, new_value: isize) -> isize {
    rt::atomic_compare_and_swap(ptr, old_value, new_value, rt::ACQ_REL, rt::ACQUIRE)
}

pub trait ReleaseCompareAndSwap<T>: Sized {
    unsafe fn release_compare_and_swap(ptr: Self, old_value: T, new_value: T) -> T;
}

#[inline(always)]
pub unsafe fn release_compare_and_swap_i32(ptr: *mut i32, old_value: i32, new_value: i32) -> i32 {
    rt::atomic_compare_and_swap(ptr, old_value, new_value, rt::RELEASE, rt::RELAXED)
}

#[inline(always)]
pub unsafe fn release_compare_and_swap_isize(ptr: *mut isize, old_value: isize, new_value: isize) -> isize {
    rt::atomic_compare_and_swap(ptr, old_value, new_value, rt::RELEASE, rt::RELAXED)
}

#[cfg(feature = "unittests")]
impl ReleaseCompareAndSwap<i8> for *mut i8 {
    #[inline(always)]
    unsafe fn release_compare_and_swap(ptr: Self, old_value: i8, new_value: i8) -> i8 {
        release_compare_and_swap(ptr, old_value, new_value)
    }
}

impl ReleaseCompareAndSwap<i32> for *mut i32 {
    #[inline(always)]
    unsafe fn release_compare_and_swap(ptr: Self, old_value: i32, new_value: i32) -> i32 {
        release_compare_and_swap_i32(ptr, old_value, new_value)
    }
}

impl ReleaseCompareAndSwap<isize> for *mut isize {
    #[inline(always)]
    unsafe fn release_compare_and_swap(ptr: Self, old_value: isize, new_value: isize) -> isize {
        release_compare_and_swap_isize(ptr, old_value, new_value)
    }
}

#[inline]
pub unsafe fn relaxed_fetch_or(ptr: *mut isize, bits: isize) -> isize {
    atomic_ref::<isize>::new::<8>(ptr).fetch_or(bits, MEMORY_ORDER_RELAXED)
}

#[inline]
pub unsafe fn relaxed_atomic_increment_i32(ptr: *mut i32, increment: i32) -> i32 {
    increment.wrapping_add(atomic_ref::<i32>::new::<4>(ptr).fetch_add(increment, MEMORY_ORDER_RELAXED))
}

#[inline]
pub unsafe fn relaxed_atomic_increment_isize(ptr: *mut isize, increment: isize) -> isize {
    increment.wrapping_add(atomic_ref::<isize>::new::<8>(ptr).fetch_add(increment, MEMORY_ORDER_RELAXED))
}

pub trait RelaxedStore<T>: Sized {
    unsafe fn relaxed_store(ptr: Self, value: T);
}

#[inline(always)]
pub unsafe fn relaxed_store_i8(ptr: *mut i8, value: i8) { rt::atomic_store(ptr, value, rt::RELAXED) }

#[inline(always)]
pub unsafe fn relaxed_store_i32(ptr: *mut i32, value: i32) { rt::atomic_store(ptr, value, rt::RELAXED) }

#[inline(always)]
pub unsafe fn relaxed_store_isize(ptr: *mut isize, value: isize) { rt::atomic_store(ptr, value, rt::RELAXED) }

#[inline(always)]
pub unsafe fn relaxed_store_i16(ptr: *mut i16, value: i16) { rt::atomic_store(ptr, value, rt::RELAXED) }

impl RelaxedStore<i8> for *mut i8 {
    #[inline(always)]
    unsafe fn relaxed_store(ptr: Self, value: i8) { relaxed_store_i8(ptr, value) }
}

impl RelaxedStore<i32> for *mut i32 {
    #[inline(always)]
    unsafe fn relaxed_store(ptr: Self, value: i32) { relaxed_store_i32(ptr, value) }
}

impl RelaxedStore<isize> for *mut isize {
    #[inline(always)]
    unsafe fn relaxed_store(ptr: Self, value: isize) { relaxed_store_isize(ptr, value) }
}

impl RelaxedStore<i16> for *mut i16 {
    #[inline(always)]
    unsafe fn relaxed_store(ptr: Self, value: i16) { relaxed_store_i16(ptr, value) }
}

pub trait ReleaseStore<T>: Sized {
    unsafe fn release_store(ptr: Self, value: T);
}

#[inline(always)]
pub unsafe fn release_store_i32(ptr: *mut i32, value: i32) { rt::atomic_store(ptr, value, rt::RELEASE) }

#[inline(always)]
pub unsafe fn release_store_isize(ptr: *mut isize, value: isize) { rt::atomic_store(ptr, value, rt::RELEASE) }

impl ReleaseStore<i32> for *mut i32 {
    #[inline(always)]
    unsafe fn release_store(ptr: Self, value: i32) { release_store_i32(ptr, value) }
}

impl ReleaseStore<isize> for *mut isize {
    #[inline(always)]
    unsafe fn release_store(ptr: Self, value: isize) { release_store_isize(ptr, value) }
}

#[inline(always)]
pub unsafe fn relaxed_load_i8(ptr: *const i8) -> i8 {
    if size_of::<i8>() == 4 { rt::atomic_load_undivided(ptr) } else { rt::atomic_load(ptr, rt::RELAXED) }
}

pub trait RelaxedLoad<T>: Sized {
    unsafe fn relaxed_load(ptr: Self) -> T;
}

#[inline(always)]
pub unsafe fn relaxed_load_i32(ptr: *const i32) -> i32 {
    if size_of::<i32>() == 4 { rt::atomic_load_undivided(ptr) } else { rt::atomic_load(ptr, rt::RELAXED) }
}

#[inline(always)]
pub unsafe fn relaxed_load_isize(ptr: *const isize) -> isize {
    if size_of::<isize>() == 4 { rt::atomic_load_undivided(ptr) } else { rt::atomic_load(ptr, rt::RELAXED) }
}

#[inline(always)]
pub unsafe fn relaxed_load_i16(ptr: *const i16) -> i16 {
    if size_of::<i16>() == 4 { rt::atomic_load_undivided(ptr) } else { rt::atomic_load(ptr, rt::RELAXED) }
}

impl RelaxedLoad<i32> for *const i32 {
    #[inline(always)]
    unsafe fn relaxed_load(ptr: Self) -> i32 { relaxed_load_i32(ptr) }
}

impl RelaxedLoad<isize> for *const isize {
    #[inline(always)]
    unsafe fn relaxed_load(ptr: Self) -> isize { relaxed_load_isize(ptr) }
}

pub trait AcquireLoad<T>: Sized {
    unsafe fn acquire_load(ptr: Self) -> T;
}

#[inline(always)]
pub unsafe fn acquire_load_i32(ptr: *const i32) -> i32 { rt::atomic_load(ptr, rt::ACQUIRE) }

#[inline(always)]
pub unsafe fn acquire_load_isize(ptr: *const isize) -> isize { rt::atomic_load(ptr, rt::ACQUIRE) }

impl AcquireLoad<i32> for *const i32 {
    #[inline(always)]
    unsafe fn acquire_load(ptr: Self) -> i32 { acquire_load_i32(ptr) }
}

impl AcquireLoad<isize> for *const isize {
    #[inline(always)]
    unsafe fn acquire_load(ptr: Self) -> isize { acquire_load_isize(ptr) }
}

#[inline(always)]
pub unsafe fn seq_cst_load(ptr: *const i32) -> i32 { rt::atomic_load(ptr, rt::SEQ_CST) }

#[inline]
pub unsafe fn relaxed_memcpy(mut dst: *mut i8, mut src: *const i8, mut bytes: usize) {
    let atomic_word_size: usize = size_of::<isize>();
    while bytes > 0 && !is_aligned(dst as usize, atomic_word_size) {
        relaxed_store_i8(dst, relaxed_load_i8(src));
        dst = dst.add(1);
        src = src.add(1);
        bytes -= 1;
    }
    if is_aligned(src as usize, atomic_word_size) && is_aligned(dst as usize, atomic_word_size) {
        while bytes >= atomic_word_size {
            relaxed_store_isize(dst as *mut isize, relaxed_load_isize(src as *const isize));
            dst = dst.add(atomic_word_size);
            src = src.add(atomic_word_size);
            bytes -= atomic_word_size;
        }
    }
    while bytes > 0 {
        relaxed_store_i8(dst, relaxed_load_i8(src));
        dst = dst.add(1);
        src = src.add(1);
        bytes -= 1;
    }
}

#[inline]
pub unsafe fn relaxed_memmove(mut dst: *mut i8, mut src: *const i8, mut bytes: usize) {
    // Use relaxed_memcpy if copying forwards is safe. This is the case if there
    // is no overlap, or {dst} lies before {src}.
    // This single check checks for both:
    if (dst as usize).wrapping_sub(src as usize) >= bytes {
        relaxed_memcpy(dst, src, bytes);
        return;
    }
    // Otherwise copy backwards.
    dst = dst.add(bytes);
    src = src.add(bytes);
    let atomic_word_size: usize = size_of::<isize>();
    while bytes > 0 && !is_aligned(dst as usize, atomic_word_size) {
        dst = dst.sub(1);
        src = src.sub(1);
        relaxed_store_i8(dst, relaxed_load_i8(src));
        bytes -= 1;
    }
    if is_aligned(src as usize, atomic_word_size) && is_aligned(dst as usize, atomic_word_size) {
        while bytes >= atomic_word_size {
            dst = dst.offset((atomic_word_size as isize).wrapping_neg());
            src = src.offset((atomic_word_size as isize).wrapping_neg());
            bytes -= atomic_word_size;
            relaxed_store_isize(dst as *mut isize, relaxed_load_isize(src as *const isize));
        }
    }
    while bytes > 0 {
        dst = dst.sub(1);
        src = src.sub(1);
        relaxed_store_i8(dst, relaxed_load_i8(src));
        bytes -= 1;
    }
}

#[inline]
pub unsafe fn memcmp_not_equal_fundamental(u1: i8, u2: i8) -> i32 { if u1 < u2 { -1 } else { 1 } }

#[inline]
pub unsafe fn memcmp_not_equal_fundamental_isize(mut u1: isize, mut u2: isize) -> i32 {
    for _ in 0..size_of::<isize>() {
        let byte1 = (u1 & 0xFF) as u8;
        let byte2 = (u2 & 0xFF) as u8;
        if byte1 != byte2 {
            return if byte1 < byte2 { -1 } else { 1 };
        }
        u1 >>= 8;
        u2 >>= 8;
    }
    unreachable!()
}

#[inline]
pub unsafe fn relaxed_memcmp(mut s1: *const i8, mut s2: *const i8, mut len: usize) -> i32 {
    let atomic_word_size: usize = size_of::<isize>();
    while len > 0 && !(is_aligned(s1 as usize, atomic_word_size) && is_aligned(s2 as usize, atomic_word_size)) {
        let u1 = relaxed_load_i8(s1);
        s1 = s1.add(1);
        let u2 = relaxed_load_i8(s2);
        s2 = s2.add(1);
        if u1 != u2 {
            return memcmp_not_equal_fundamental(u1, u2);
        }
        len -= 1;
    }
    if is_aligned(s1 as usize, atomic_word_size) && is_aligned(s2 as usize, atomic_word_size) {
        while len >= atomic_word_size {
            let u1 = relaxed_load_isize(s1 as *const isize);
            let u2 = relaxed_load_isize(s2 as *const isize);
            if u1 != u2 {
                return memcmp_not_equal_fundamental_isize(u1, u2);
            }
            s1 = s1.add(atomic_word_size);
            s2 = s2.add(atomic_word_size);
            len -= atomic_word_size;
        }
    }
    while len > 0 {
        let u1 = relaxed_load_i8(s1);
        s1 = s1.add(1);
        let u2 = relaxed_load_i8(s2);
        s2 = s2.add(1);
        if u1 != u2 {
            return memcmp_not_equal_fundamental(u1, u2);
        }
        len -= 1;
    }
    0
}
