// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/atomicops.h

use crate::lib::atomic::{
    IsSufficientlyAligned, MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, __atomic_ref_base, atomic_ref,
    atomic_thread_fence, memory_order,
};
use crate::src::base::atomic_utils::{
    AcquireLoad, RelaxedCompareAndSwap, RelaxedLoad, RelaxedStore, ReleaseCompareAndSwap, ReleaseStore,
};
use crate::src::base::logging::unreachable;
use crate::src::base::macros::is_aligned;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::atomicops::release_compare_and_swap;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn seq_cst_memory_fence() { atomic_thread_fence(MEMORY_ORDER_SEQ_CST); }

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

rt::forward!(*mut i32 as RelaxedCompareAndSwap<i32>: relaxed_compare_and_swap(ptr: Self, old_value: i32, new_value: i32) -> i32 = relaxed_compare_and_swap_i32);
rt::forward!(*mut isize as RelaxedCompareAndSwap<isize>: relaxed_compare_and_swap(ptr: Self, old_value: isize, new_value: isize) -> isize = relaxed_compare_and_swap_isize);

#[inline(always)]
pub unsafe fn acquire_release_compare_and_swap(ptr: *mut isize, old_value: isize, new_value: isize) -> isize {
    rt::atomic_compare_and_swap(ptr, old_value, new_value, rt::ACQ_REL, rt::ACQUIRE)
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
rt::forward!(*mut i8 as ReleaseCompareAndSwap<i8>: release_compare_and_swap(ptr: Self, old_value: i8, new_value: i8) -> i8 = release_compare_and_swap);
rt::forward!(*mut i32 as ReleaseCompareAndSwap<i32>: release_compare_and_swap(ptr: Self, old_value: i32, new_value: i32) -> i32 = release_compare_and_swap_i32);
rt::forward!(*mut isize as ReleaseCompareAndSwap<isize>: release_compare_and_swap(ptr: Self, old_value: isize, new_value: isize) -> isize = release_compare_and_swap_isize);

#[inline]
pub unsafe fn relaxed_atomic_exchange<T: Copy, const N: usize>(ptr: Ptr<T>, new_value: T) -> T
where
    *mut T: IsSufficientlyAligned<N>,
    __atomic_ref_base<T>: Exchange<T>,
{
    <__atomic_ref_base<T> as Exchange<T>>::exchange(&atomic_ref::<T>::new::<N>(ptr), new_value, MEMORY_ORDER_RELAXED)
}

pub trait Exchange<_Tp>: Sized {
    unsafe fn exchange(&self, __desired: _Tp, __order: memory_order) -> _Tp;
}

#[inline]
pub unsafe fn relaxed_fetch_or(ptr: Ptr<isize>, bits: isize) -> isize {
    atomic_ref::new::<8>(ptr).fetch_or(bits, MEMORY_ORDER_RELAXED)
}

#[inline]
pub unsafe fn relaxed_atomic_increment_i32(ptr: Ptr<i32>, increment: i32) -> i32 {
    increment.wrapping_add(atomic_ref::new::<4>(ptr).fetch_add(increment, MEMORY_ORDER_RELAXED))
}

#[inline]
pub unsafe fn relaxed_atomic_increment_isize(ptr: Ptr<isize>, increment: isize) -> isize {
    increment.wrapping_add(atomic_ref::new::<8>(ptr).fetch_add(increment, MEMORY_ORDER_RELAXED))
}

#[inline(always)]
pub unsafe fn relaxed_store_i8(ptr: *mut i8, value: i8) { rt::atomic_store(ptr, value, rt::RELAXED) }

#[inline(always)]
pub unsafe fn relaxed_store_i32(ptr: *mut i32, value: i32) { rt::atomic_store(ptr, value, rt::RELAXED) }

#[inline(always)]
pub unsafe fn relaxed_store_isize(ptr: *mut isize, value: isize) { rt::atomic_store(ptr, value, rt::RELAXED) }

#[inline(always)]
pub unsafe fn relaxed_store_i16(ptr: *mut i16, value: i16) { rt::atomic_store(ptr, value, rt::RELAXED) }

rt::forward!(*mut i8 as RelaxedStore<i8>: relaxed_store(ptr: Self, value: i8) = relaxed_store_i8);
rt::forward!(*mut i32 as RelaxedStore<i32>: relaxed_store(ptr: Self, value: i32) = relaxed_store_i32);
rt::forward!(*mut isize as RelaxedStore<isize>: relaxed_store(ptr: Self, value: isize) = relaxed_store_isize);
rt::forward!(*mut i16 as RelaxedStore<i16>: relaxed_store(ptr: Self, value: i16) = relaxed_store_i16);

#[inline(always)]
pub unsafe fn release_store_i32(ptr: *mut i32, value: i32) { rt::atomic_store(ptr, value, rt::RELEASE) }

#[inline(always)]
pub unsafe fn release_store_isize(ptr: *mut isize, value: isize) { rt::atomic_store(ptr, value, rt::RELEASE) }

rt::forward!(*mut i32 as ReleaseStore<i32>: release_store(ptr: Self, value: i32) = release_store_i32);
rt::forward!(*mut isize as ReleaseStore<isize>: release_store(ptr: Self, value: isize) = release_store_isize);

#[inline(always)]
pub unsafe fn relaxed_load_i8(ptr: *const i8) -> i8 {
    if size_of::<i8>() == 4 { rt::atomic_load_undivided(ptr) } else { rt::atomic_load(ptr, rt::RELAXED) }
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

rt::forward!(*const i32 as RelaxedLoad<i32>: relaxed_load(ptr: Self) -> i32 = relaxed_load_i32);
rt::forward!(*const isize as RelaxedLoad<isize>: relaxed_load(ptr: Self) -> isize = relaxed_load_isize);

#[inline(always)]
pub unsafe fn acquire_load_i32(ptr: *const i32) -> i32 { rt::atomic_load(ptr, rt::ACQUIRE) }

#[inline(always)]
pub unsafe fn acquire_load_isize(ptr: *const isize) -> isize { rt::atomic_load(ptr, rt::ACQUIRE) }

rt::forward!(*const i32 as AcquireLoad<i32>: acquire_load(ptr: Self) -> i32 = acquire_load_i32);
rt::forward!(*const isize as AcquireLoad<isize>: acquire_load(ptr: Self) -> isize = acquire_load_isize);

#[inline(always)]
pub unsafe fn seq_cst_load(ptr: *const i32) -> i32 { rt::atomic_load(ptr, rt::SEQ_CST) }

#[inline]
pub unsafe fn relaxed_memcpy(mut dst: Ptr<i8>, mut src: Ptr<i8>, mut bytes: usize) {
    let atomic_word_size: usize = size_of::<isize>();
    while bytes > 0 && !is_aligned(dst.raw() as usize, atomic_word_size) {
        relaxed_store_i8(dst.raw(), relaxed_load_i8(src.raw()));
        dst = dst.add(1);
        src = src.add(1);
        bytes -= 1;
    }
    if is_aligned(src.raw() as usize, atomic_word_size) && is_aligned(dst.raw() as usize, atomic_word_size) {
        while bytes >= atomic_word_size {
            relaxed_store_isize(dst.raw() as *mut isize, relaxed_load_isize(src.raw() as *const isize));
            dst = dst.add(atomic_word_size);
            src = src.add(atomic_word_size);
            bytes -= atomic_word_size;
        }
    }
    while bytes > 0 {
        relaxed_store_i8(dst.raw(), relaxed_load_i8(src.raw()));
        dst = dst.add(1);
        src = src.add(1);
        bytes -= 1;
    }
}

#[inline]
pub unsafe fn relaxed_memmove(mut dst: Ptr<i8>, mut src: Ptr<i8>, mut bytes: usize) {
    // Use relaxed_memcpy if copying forwards is safe. This is the case if there
    // is no overlap, or {dst} lies before {src}.
    // This single check checks for both:
    if (dst.raw() as usize).wrapping_sub(src.raw() as usize) >= bytes {
        relaxed_memcpy(dst, src, bytes);
        return;
    }
    // Otherwise copy backwards.
    dst = dst.add(bytes);
    src = src.add(bytes);
    let atomic_word_size: usize = size_of::<isize>();
    while bytes > 0 && !is_aligned(dst.raw() as usize, atomic_word_size) {
        dst = dst.sub(1);
        src = src.sub(1);
        relaxed_store_i8(dst.raw(), relaxed_load_i8(src.raw()));
        bytes -= 1;
    }
    if is_aligned(src.raw() as usize, atomic_word_size) && is_aligned(dst.raw() as usize, atomic_word_size) {
        while bytes >= atomic_word_size {
            dst = dst.offset((atomic_word_size as isize).wrapping_neg());
            src = src.offset((atomic_word_size as isize).wrapping_neg());
            bytes -= atomic_word_size;
            relaxed_store_isize(dst.raw() as *mut isize, relaxed_load_isize(src.raw() as *const isize));
        }
    }
    while bytes > 0 {
        dst = dst.sub(1);
        src = src.sub(1);
        relaxed_store_i8(dst.raw(), relaxed_load_i8(src.raw()));
        bytes -= 1;
    }
}

#[inline]
pub unsafe fn memcmp_not_equal_fundamental(u1: i8, u2: i8) -> i32 {
    rt::dcheck!(u1 != u2);
    if u1 < u2 { -1 } else { 1 }
}

#[inline]
pub unsafe fn memcmp_not_equal_fundamental_isize(mut u1: isize, mut u2: isize) -> i32 {
    rt::dcheck!(u1 != u2);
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
pub unsafe fn relaxed_memcmp(mut s1: Ptr<i8>, mut s2: Ptr<i8>, mut len: usize) -> i32 {
    let atomic_word_size: usize = size_of::<isize>();
    while len > 0
        && !(is_aligned(s1.raw() as usize, atomic_word_size) && is_aligned(s2.raw() as usize, atomic_word_size))
    {
        let u1 = relaxed_load_i8(s1.raw());
        s1 = s1.add(1);
        let u2 = relaxed_load_i8(s2.raw());
        s2 = s2.add(1);
        if u1 != u2 {
            return memcmp_not_equal_fundamental(u1, u2);
        }
        len -= 1;
    }
    if is_aligned(s1.raw() as usize, atomic_word_size) && is_aligned(s2.raw() as usize, atomic_word_size) {
        while len >= atomic_word_size {
            let u1 = relaxed_load_isize(s1.raw() as *const isize);
            let u2 = relaxed_load_isize(s2.raw() as *const isize);
            if u1 != u2 {
                return memcmp_not_equal_fundamental_isize(u1, u2);
            }
            s1 = s1.add(atomic_word_size);
            s2 = s2.add(atomic_word_size);
            len -= atomic_word_size;
        }
    }
    while len > 0 {
        let u1 = relaxed_load_i8(s1.raw());
        s1 = s1.add(1);
        let u2 = relaxed_load_i8(s2.raw());
        s2 = s2.add(1);
        if u1 != u2 {
            return memcmp_not_equal_fundamental(u1, u2);
        }
        len -= 1;
    }
    0
}
