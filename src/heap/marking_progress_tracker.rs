// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-progress-tracker.h

use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_usize_0};
use crate::lib::__atomic::memory_order::{memory_order_acq_rel, memory_order_relaxed};
use crate::src::common::globals::kMaxRegularHeapObjectSize;

/// The MarkingProgressTracker allows for keeping track of the bytes processed of
/// a single object. It splits marking of large arrays into chunks so that the
/// work can be shared across multiple concurrent markers. The tracker must be
/// enabled before it's used.
///
/// Only large objects use the tracker which is stored in their page metadata.
/// These objects are scanned in increments and concurrently and will be kept
/// black while being scanned. Even if the mutator writes to them they will be
/// kept black and a white to grey transition is performed in the value via
/// regular write barrier.
///
/// The tracker starts as disabled. After enabling (through `Enable()`), it can
/// never be disabled again.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTracker {
    pub overall_chunks_: usize,
    pub current_chunk_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
}

impl MarkingProgressTracker {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            overall_chunks_: 0,
            current_chunk_: __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_7b0b1(),
        }
    }

    pub const kChunkSize: usize = kMaxRegularHeapObjectSize as usize;

    #[inline]
    pub unsafe fn Enable(this: *mut Self, size: usize) {
        (*this).overall_chunks_ = size.wrapping_add(Self::kChunkSize).wrapping_sub(1) / Self::kChunkSize;
        __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(&raw mut (*this).current_chunk_, 0);
    }

    #[inline]
    pub unsafe fn IsEnabled(this: *const Self) -> bool { (*this).overall_chunks_ != 0 }

    #[inline]
    pub unsafe fn GetNextChunkToMark(this: *mut Self) -> usize {
        let new_chunk = __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).current_chunk_.base,
            1,
            memory_order_acq_rel,
        );
        new_chunk
    }

    #[inline]
    pub unsafe fn TotalNumberOfChunks(this: *const Self) -> usize { (*this).overall_chunks_ }

    #[inline]
    pub unsafe fn ResetIfEnabled(this: *mut Self) {
        if Self::IsEnabled(this) {
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(&raw mut (*this).current_chunk_, 0);
        }
    }

    #[inline]
    pub unsafe fn GetCurrentChunkForTesting(this: *const Self) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).current_chunk_.base.base,
            memory_order_relaxed,
        )
    }
}
