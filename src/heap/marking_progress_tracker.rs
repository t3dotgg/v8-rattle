// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-progress-tracker.h

use crate::lib::atomic::{
    AtomicBaseTrue, MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::src::common::globals::MAX_REGULAR_HEAP_OBJECT_SIZE;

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
/// The tracker starts as disabled. After enabling (through `enable()`), it can
/// never be disabled again.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingProgressTracker {
    pub overall_chunks: usize,
    pub current_chunk: atomic<usize, AtomicBaseTrue<usize>>,
}

impl MarkingProgressTracker {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { overall_chunks: 0, current_chunk: atomic::<usize, AtomicBaseTrue<usize>>::new() }
    }

    pub const CHUNK_SIZE: usize = MAX_REGULAR_HEAP_OBJECT_SIZE as usize;

    #[inline]
    pub unsafe fn enable(this: *mut Self, size: usize) {
        (*this).overall_chunks = size.wrapping_add(Self::CHUNK_SIZE).wrapping_sub(1) / Self::CHUNK_SIZE;
        atomic::<usize, AtomicBaseTrue<usize>>::assign(&raw mut (*this).current_chunk, 0);
    }

    #[inline]
    pub unsafe fn is_enabled(this: *const Self) -> bool { (*this).overall_chunks != 0 }

    #[inline]
    pub unsafe fn get_next_chunk_to_mark(this: *mut Self) -> usize {
        let new_chunk =
            AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).current_chunk.base, 1, MEMORY_ORDER_ACQ_REL);
        new_chunk
    }

    #[inline]
    pub unsafe fn total_number_of_chunks(this: *const Self) -> usize { (*this).overall_chunks }

    #[inline]
    pub unsafe fn reset_if_enabled(this: *mut Self) {
        if Self::is_enabled(this) {
            atomic::<usize, AtomicBaseTrue<usize>>::assign(&raw mut (*this).current_chunk, 0);
        }
    }

    #[inline]
    pub unsafe fn get_current_chunk_for_testing(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).current_chunk.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }
}
