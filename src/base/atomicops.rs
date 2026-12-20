// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/atomicops.h

use crate::lib::__atomic::atomic_ref::atomic_ref;
use crate::lib::__atomic::fence::atomic_thread_fence;
use crate::lib::__atomic::memory_order::{memory_order_relaxed, memory_order_seq_cst};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::IsAligned_usize_usize;

#[inline]
pub unsafe fn SeqCst_MemoryFence() { atomic_thread_fence(memory_order_seq_cst); }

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
pub unsafe fn Relaxed_CompareAndSwap_i32(ptr: *mut i32, old_value: i32, new_value: i32) -> i32 {
    rt::atomic_compare_and_swap(ptr, old_value, new_value, rt::RELAXED, rt::RELAXED)
}

#[inline(always)]
pub unsafe fn Relaxed_CompareAndSwap_isize(ptr: *mut isize, old_value: isize, new_value: isize) -> isize {
    rt::atomic_compare_and_swap(ptr, old_value, new_value, rt::RELAXED, rt::RELAXED)
}

#[inline(always)]
pub unsafe fn AcquireRelease_CompareAndSwap_isize(ptr: *mut isize, old_value: isize, new_value: isize) -> isize {
    rt::atomic_compare_and_swap(ptr, old_value, new_value, rt::ACQ_REL, rt::ACQUIRE)
}

#[inline(always)]
pub unsafe fn Release_CompareAndSwap_i32(ptr: *mut i32, old_value: i32, new_value: i32) -> i32 {
    rt::atomic_compare_and_swap(ptr, old_value, new_value, rt::RELEASE, rt::RELAXED)
}

#[inline(always)]
pub unsafe fn Release_CompareAndSwap_isize(ptr: *mut isize, old_value: isize, new_value: isize) -> isize {
    rt::atomic_compare_and_swap(ptr, old_value, new_value, rt::RELEASE, rt::RELAXED)
}

#[inline]
pub unsafe fn Relaxed_FetchOr_isize(ptr: *mut isize, bits: isize) -> isize {
    atomic_ref::<isize>::new_isize_ref(ptr).fetch_or(bits, memory_order_relaxed)
}

#[inline]
pub unsafe fn Relaxed_AtomicIncrement_i32(ptr: *mut i32, increment: i32) -> i32 {
    increment.wrapping_add(atomic_ref::<i32>::new_i32_ref(ptr).fetch_add(increment, memory_order_relaxed))
}

#[inline]
pub unsafe fn Relaxed_AtomicIncrement_isize(ptr: *mut isize, increment: isize) -> isize {
    increment.wrapping_add(atomic_ref::<isize>::new_isize_ref(ptr).fetch_add_isize(increment, memory_order_relaxed))
}

#[inline(always)]
pub unsafe fn Relaxed_Store_i8(ptr: *mut i8, value: i8) { rt::atomic_store(ptr, value, rt::RELAXED) }

#[inline(always)]
pub unsafe fn Relaxed_Store_i32(ptr: *mut i32, value: i32) { rt::atomic_store(ptr, value, rt::RELAXED) }

#[inline(always)]
pub unsafe fn Relaxed_Store_isize(ptr: *mut isize, value: isize) { rt::atomic_store(ptr, value, rt::RELAXED) }

#[inline(always)]
pub unsafe fn Relaxed_Store_i16(ptr: *mut i16, value: i16) { rt::atomic_store(ptr, value, rt::RELAXED) }

#[inline(always)]
pub unsafe fn Release_Store_i32(ptr: *mut i32, value: i32) { rt::atomic_store(ptr, value, rt::RELEASE) }

#[inline(always)]
pub unsafe fn Release_Store_isize(ptr: *mut isize, value: isize) { rt::atomic_store(ptr, value, rt::RELEASE) }

#[inline(always)]
pub unsafe fn Relaxed_Load_i8(ptr: *const i8) -> i8 {
    if size_of::<i8>() == 4 { rt::atomic_load_undivided(ptr) } else { rt::atomic_load(ptr, rt::RELAXED) }
}

#[inline(always)]
pub unsafe fn Relaxed_Load_i32(ptr: *const i32) -> i32 {
    if size_of::<i32>() == 4 { rt::atomic_load_undivided(ptr) } else { rt::atomic_load(ptr, rt::RELAXED) }
}

#[inline(always)]
pub unsafe fn Relaxed_Load_isize(ptr: *const isize) -> isize {
    if size_of::<isize>() == 4 { rt::atomic_load_undivided(ptr) } else { rt::atomic_load(ptr, rt::RELAXED) }
}

#[inline(always)]
pub unsafe fn Relaxed_Load_i16(ptr: *const i16) -> i16 {
    if size_of::<i16>() == 4 { rt::atomic_load_undivided(ptr) } else { rt::atomic_load(ptr, rt::RELAXED) }
}

#[inline(always)]
pub unsafe fn Acquire_Load_i32(ptr: *const i32) -> i32 { rt::atomic_load(ptr, rt::ACQUIRE) }

#[inline(always)]
pub unsafe fn Acquire_Load_isize(ptr: *const isize) -> isize { rt::atomic_load(ptr, rt::ACQUIRE) }

#[inline(always)]
pub unsafe fn SeqCst_Load_i32(ptr: *const i32) -> i32 { rt::atomic_load(ptr, rt::SEQ_CST) }

#[inline]
pub unsafe fn Relaxed_Memcpy(mut dst: *mut i8, mut src: *const i8, mut bytes: usize) {
    let kAtomicWordSize: usize = size_of::<isize>();
    while bytes > 0 && !IsAligned_usize_usize(dst as usize, kAtomicWordSize) {
        Relaxed_Store_i8(dst, Relaxed_Load_i8(src));
        dst = dst.add(1);
        src = src.add(1);
        bytes = bytes.wrapping_sub(1);
    }
    if IsAligned_usize_usize(src as usize, kAtomicWordSize) && IsAligned_usize_usize(dst as usize, kAtomicWordSize) {
        while bytes >= kAtomicWordSize {
            Relaxed_Store_isize(dst as *mut isize, Relaxed_Load_isize(src as *const isize));
            dst = dst.add(kAtomicWordSize);
            src = src.add(kAtomicWordSize);
            bytes = bytes.wrapping_sub(kAtomicWordSize);
        }
    }
    while bytes > 0 {
        Relaxed_Store_i8(dst, Relaxed_Load_i8(src));
        dst = dst.add(1);
        src = src.add(1);
        bytes = bytes.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn Relaxed_Memmove(mut dst: *mut i8, mut src: *const i8, mut bytes: usize) {
    // Use Relaxed_Memcpy if copying forwards is safe. This is the case if there
    // is no overlap, or {dst} lies before {src}.
    // This single check checks for both:
    if (dst as usize).wrapping_sub(src as usize) >= bytes {
        Relaxed_Memcpy(dst, src, bytes);
        return;
    }
    // Otherwise copy backwards.
    dst = dst.add(bytes);
    src = src.add(bytes);
    let kAtomicWordSize: usize = size_of::<isize>();
    while bytes > 0 && !IsAligned_usize_usize(dst as usize, kAtomicWordSize) {
        dst = dst.sub(1);
        src = src.sub(1);
        Relaxed_Store_i8(dst, Relaxed_Load_i8(src));
        bytes = bytes.wrapping_sub(1);
    }
    if IsAligned_usize_usize(src as usize, kAtomicWordSize) && IsAligned_usize_usize(dst as usize, kAtomicWordSize) {
        while bytes >= kAtomicWordSize {
            dst = dst.offset((kAtomicWordSize as isize).wrapping_neg());
            src = src.offset((kAtomicWordSize as isize).wrapping_neg());
            bytes = bytes.wrapping_sub(kAtomicWordSize);
            Relaxed_Store_isize(dst as *mut isize, Relaxed_Load_isize(src as *const isize));
        }
    }
    while bytes > 0 {
        dst = dst.sub(1);
        src = src.sub(1);
        Relaxed_Store_i8(dst, Relaxed_Load_i8(src));
        bytes = bytes.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn MemcmpNotEqualFundamental(u1: i8, u2: i8) -> i32 { if u1 < u2 { -1 } else { 1 } }

#[inline]
pub unsafe fn MemcmpNotEqualFundamental_isize(mut u1: isize, mut u2: isize) -> i32 {
    for _ in 0..size_of::<isize>() {
        let byte1 = (u1 & 0xFF) as u8;
        let byte2 = (u2 & 0xFF) as u8;
        if byte1 != byte2 {
            return if byte1 < byte2 { -1 } else { 1 };
        }
        u1 >>= 8;
        u2 >>= 8;
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[inline]
pub unsafe fn Relaxed_Memcmp(mut s1: *const i8, mut s2: *const i8, mut len: usize) -> i32 {
    let kAtomicWordSize: usize = size_of::<isize>();
    while len > 0
        && !(IsAligned_usize_usize(s1 as usize, kAtomicWordSize) && IsAligned_usize_usize(s2 as usize, kAtomicWordSize))
    {
        let u1 = Relaxed_Load_i8(s1);
        s1 = s1.add(1);
        let u2 = Relaxed_Load_i8(s2);
        s2 = s2.add(1);
        if u1 != u2 {
            return MemcmpNotEqualFundamental(u1, u2);
        }
        len = len.wrapping_sub(1);
    }
    if IsAligned_usize_usize(s1 as usize, kAtomicWordSize) && IsAligned_usize_usize(s2 as usize, kAtomicWordSize) {
        while len >= kAtomicWordSize {
            let u1 = Relaxed_Load_isize(s1 as *const isize);
            let u2 = Relaxed_Load_isize(s2 as *const isize);
            if u1 != u2 {
                return MemcmpNotEqualFundamental_isize(u1, u2);
            }
            s1 = s1.add(kAtomicWordSize);
            s2 = s2.add(kAtomicWordSize);
            len = len.wrapping_sub(kAtomicWordSize);
        }
    }
    while len > 0 {
        let u1 = Relaxed_Load_i8(s1);
        s1 = s1.add(1);
        let u2 = Relaxed_Load_i8(s2);
        s2 = s2.add(1);
        if u1 != u2 {
            return MemcmpNotEqualFundamental(u1, u2);
        }
        len = len.wrapping_sub(1);
    }
    0
}
