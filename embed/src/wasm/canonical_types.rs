// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/canonical-types.cc, src/wasm/canonical-types.h
// What libv8.so has in another form than src/wasm/canonical_types.rs, or alone.

use super::*;
use crate::lib::atomic::__cxx_atomic_base_impl;

/// Conceptually a vector of CanonicalType. Modification generally requires
/// synchronization, read-only access can be done without locking.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalTypeVector {
    pub segments: [AtomicPtr<Ptr<CanonicalTypeVectorSegment>, __cxx_atomic_base_impl<Ptr<CanonicalTypeVectorSegment>>>;
        CanonicalTypeVector::NUM_SEGMENTS as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalTypeVectorSegment {
    pub content: [AtomicPtr<Ptr<CanonicalType>, __cxx_atomic_base_impl<Ptr<CanonicalType>>>;
        CanonicalTypeVector::SEGMENT_SIZE as usize],
}

impl CanonicalTypeVectorSegment {
    #[inline]
    pub unsafe fn index(&self, index: u32) -> Ptr<CanonicalType> {
        self.content
            .p()
            .cast::<AtomicPtr<Ptr<CanonicalType>, __cxx_atomic_base_impl<Ptr<CanonicalType>>>>()
            .offset(index as isize)
            .load(MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set(&self, index: u32, type_: Ptr<CanonicalType>) {
        self.content
            .p()
            .cast::<AtomicPtr<Ptr<CanonicalType>, __cxx_atomic_base_impl<Ptr<CanonicalType>>>>()
            .offset(index as isize)
            .store(type_, MEMORY_ORDER_RELAXED);
    }
}

impl CanonicalTypeVector {
    #[inline]
    pub unsafe fn index(&self, index: CanonicalTypeIndex) -> Ptr<CanonicalType> {
        let segment_idx = index.index / Self::SEGMENT_SIZE;
        // Only check against the static constant here; uninitialized segments are
        // {nullptr}, so accessing them crashes.
        let _cmp = Self::NUM_SEGMENTS > segment_idx;
        rt::check!(_cmp, v8_fatal, c"kNumSegments > segment_idx");
        let segment = self.segments.p().cast::<AtomicPtr<Ptr<CanonicalTypeVectorSegment>, __cxx_atomic_base_impl<Ptr<CanonicalTypeVectorSegment>>>>().offset(segment_idx as isize).load(MEMORY_ORDER_RELAXED);
        let type_ = segment.index(index.index % Self::SEGMENT_SIZE);
        // DCHECK is sufficient as returning {nullptr} is safe.
        type_
    }

    #[inline]
    pub unsafe fn reserve(&self, size: u32, zone: Ptr<Zone>) {
        let mut segment_idx = size / Self::SEGMENT_SIZE;
        // Stop on the first segment (iterating backwards) which already exists.
        while self.segments.p().cast::<AtomicPtr<Ptr<CanonicalTypeVectorSegment>, __cxx_atomic_base_impl<Ptr<CanonicalTypeVectorSegment>>>>().offset(segment_idx as isize).load(MEMORY_ORDER_RELAXED).is_null() {
            self.segments.p().cast::<AtomicPtr<Ptr<CanonicalTypeVectorSegment>, __cxx_atomic_base_impl<Ptr<CanonicalTypeVectorSegment>>>>().offset(segment_idx as isize).store(zone.make_canonical_type_vector_segment(), MEMORY_ORDER_RELAXED);
            let is = segment_idx == 0;
            segment_idx = segment_idx.wrapping_sub(1);
            if is {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn set(&self, index: CanonicalTypeIndex, type_: Ptr<CanonicalType>) {
        // No checking needed, this is only executed after CheckMaxCanonicalIndex.
        let segment_idx = index.index / Self::SEGMENT_SIZE;
        let segment = self.segments.p().cast::<AtomicPtr<Ptr<CanonicalTypeVectorSegment>, __cxx_atomic_base_impl<Ptr<CanonicalTypeVectorSegment>>>>().offset(segment_idx as isize).load(MEMORY_ORDER_RELAXED);
        segment.set(index.index % Self::SEGMENT_SIZE, type_);
    }

    #[inline]
    pub unsafe fn clear_for_testing(&self) {
        for i in 0..Self::NUM_SEGMENTS {
            if self.segments.p().cast::<AtomicPtr<Ptr<CanonicalTypeVectorSegment>, __cxx_atomic_base_impl<Ptr<CanonicalTypeVectorSegment>>>>().offset(i as isize).load(MEMORY_ORDER_RELAXED).is_null() {
                break;
            }
            self.segments.p().cast::<AtomicPtr<Ptr<CanonicalTypeVectorSegment>, __cxx_atomic_base_impl<Ptr<CanonicalTypeVectorSegment>>>>().offset(i as isize).store(Ptr::null(), MEMORY_ORDER_RELAXED);
        }
    }
}

impl CanonicalTypeVectorSegment {
    #[inline]
    pub unsafe fn construct(&self) {
        rt::construct_array(
            self.content.p().cast::<AtomicPtr<Ptr<CanonicalType>, __cxx_atomic_base_impl<Ptr<CanonicalType>>>>(),
            rt::len(self.content.p()),
            |e_1| *e_1.m() = AtomicPtr::<Ptr<CanonicalType>, __cxx_atomic_base_impl<Ptr<CanonicalType>>>::new(),
        );
    }
}

impl CanonicalTypeVector {
    #[inline]
    pub unsafe fn construct(&self) {
        rt::construct_array(self.segments.p().cast::<AtomicPtr<Ptr<CanonicalTypeVectorSegment>, __cxx_atomic_base_impl<Ptr<CanonicalTypeVectorSegment>>>>(), rt::len(self.segments.p()), |e_1| *e_1.m() = AtomicPtr::<Ptr<CanonicalTypeVectorSegment>, __cxx_atomic_base_impl<Ptr<CanonicalTypeVectorSegment>>>::new());
    }
}
