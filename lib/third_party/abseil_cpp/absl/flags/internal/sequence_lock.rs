//
// Copyright 2020 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/flags/internal/sequence_lock.h

use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_isize_0, __atomic_base_usize_0, atomic_isize,
};
use crate::lib::__atomic::fence::atomic_thread_fence;
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed};

/// A SequenceLock implements lock-free reads. A sequence counter is incremented
/// before and after each write, and readers access the counter before and after
/// accessing the protected data. If the counter is verified to not change during
/// the access, and the sequence counter value was even, then the reader knows
/// that the read was race-free and valid. Otherwise, the reader must fall back
/// to a Mutex-based code path.
///
/// This particular SequenceLock starts in an "uninitialized" state in which
/// TryRead() returns false. It must be enabled by calling MarkInitialized().
/// This serves as a marker that the associated flag value has not yet been
/// initialized and a slow path needs to be taken.
///
/// The memory reads and writes protected by this lock must use the provided
/// `TryRead()` and `Write()` functions. These functions behave similarly to
/// `memcpy()`, with one oddity: the protected data must be an array of
/// `std::atomic<uint64>`. This is to comply with the C++ standard, which
/// considers data races on non-atomic objects to be undefined behavior. See "Can
/// Seqlocks Get Along With Programming Language Memory Models?"[1] by Hans J.
/// Boehm for more details.
///
/// [1] https://www.hpl.hp.com/techreports/2012/HPL-2012-68.pdf
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceLock {
    pub lock_: atomic_isize,
}

impl SequenceLock {
    #[inline]
    pub unsafe fn new() -> Self { Self { lock_: atomic_isize::__Cr_new_T_c444d(Self::kUninitialized) } }

    /// Copy "size" bytes of data from "src" to "dst", protected as a read-side
    /// critical section of the sequence lock.
    ///
    /// Unlike traditional sequence lock implementations which loop until getting a
    /// clean read, this implementation returns false in the case of concurrent
    /// calls to `Write`. In such a case, the caller should fall back to a
    /// locking-based slow path.
    ///
    /// Returns false if the sequence lock was not yet marked as initialized.
    ///
    /// NOTE: If this returns false, "dst" may be overwritten with undefined
    /// (potentially uninitialized) data.
    #[inline]
    pub unsafe fn TryRead(
        this: *const Self,
        dst: *mut rt::c_void,
        src: *const __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
        size: usize,
    ) -> bool {
        // Acquire barrier ensures that no loads done by f() are reordered
        // above the first load of the sequence counter.
        let seq_before = __atomic_base_isize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).lock_.base.base,
            memory_order_acquire,
        );
        if ((seq_before & 1) != 0) as isize == 1 {
            return false;
        }
        Self::RelaxedCopyFromAtomic(dst, src, size);
        // Another acquire fence ensures that the load of 'lock_' below is
        // strictly ordered after the RelaxedCopyToAtomic call above.
        atomic_thread_fence(memory_order_acquire);
        let seq_after = __atomic_base_isize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).lock_.base.base,
            memory_order_relaxed,
        );
        seq_before == seq_after
    }

    /// Perform the equivalent of "memcpy(dst, src, size)", but using relaxed
    /// atomics.
    #[inline]
    pub unsafe fn RelaxedCopyFromAtomic(
        dst: *mut rt::c_void,
        mut src: *const __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
        mut size: usize,
    ) {
        let mut dst_byte = dst as *mut i8;
        while size >= size_of::<usize>() {
            let mut word = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*src).base.base,
                memory_order_relaxed,
            );
            (dst_byte as *mut usize).write_unaligned(word);
            dst_byte = dst_byte.add(size_of::<usize>());
            src = src.add(1);
            size = size.wrapping_sub(size_of::<usize>());
        }
        if size > 0 {
            let mut word = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*src).base.base,
                memory_order_relaxed,
            );
            rt::memcpy(dst_byte as *mut rt::c_void, &raw mut word as *const rt::c_void, size);
        }
    }

    pub const kUninitialized: isize = -1;
}
