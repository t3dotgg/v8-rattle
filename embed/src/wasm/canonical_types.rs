// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/canonical-types.cc, src/wasm/canonical-types.h
// What libv8.so has in another form than src/wasm/canonical_types.rs, or alone.

use super::*;

/// Conceptually a vector of CanonicalType. Modification generally requires
/// synchronization, read-only access can be done without locking.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalTypeVector {
    pub segments: [AtomicPtr<*mut CanonicalTypeVectorSegment, __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>>;
        CanonicalTypeVector::NUM_SEGMENTS as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalTypeVectorSegment {
    pub content: [AtomicPtr<*const CanonicalType, __cxx_atomic_base_impl<*const CanonicalType>>;
        CanonicalTypeVector::SEGMENT_SIZE as usize],
}

impl CanonicalTypeVectorSegment {
    #[inline]
    pub unsafe fn index(this: *const Self, index: u32) -> *const CanonicalType {
        __atomic_base::load(
            (&raw const (*this).content
                as *const AtomicPtr<*const CanonicalType, __cxx_atomic_base_impl<*const CanonicalType>>)
                .offset(index as isize)
                as *const __atomic_base<*const CanonicalType, __cxx_atomic_base_impl<*const CanonicalType>>,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, index: u32, type_: *const CanonicalType) {
        __atomic_base::store(
            (&raw mut (*this).content
                as *mut AtomicPtr<*const CanonicalType, __cxx_atomic_base_impl<*const CanonicalType>>)
                .offset(index as isize)
                as *mut __atomic_base<*const CanonicalType, __cxx_atomic_base_impl<*const CanonicalType>>,
            type_,
            MEMORY_ORDER_RELAXED,
        );
    }
}

impl CanonicalTypeVector {
    #[inline]
    pub unsafe fn index(this: *const Self, index: CanonicalTypeIndex) -> *const CanonicalType {
        let segment_idx = index.base.index / Self::SEGMENT_SIZE;
        // Only check against the static constant here; uninitialized segments are
        // {nullptr}, so accessing them crashes.
        let _cmp = cmp_gt_impl_lhs_u32(Self::NUM_SEGMENTS, segment_idx);
        rt::check!(_cmp, v8_fatal, c"kNumSegments > segment_idx");
        let segment = __atomic_base::load(
            (&raw const (*this).segments
                as *const AtomicPtr<
                    *mut CanonicalTypeVectorSegment,
                    __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>,
                >)
                .offset(segment_idx as isize)
                as *const __atomic_base<
                    *mut CanonicalTypeVectorSegment,
                    __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>,
                >,
            MEMORY_ORDER_RELAXED,
        );
        let type_ = CanonicalTypeVectorSegment::index(segment, index.base.index % Self::SEGMENT_SIZE);
        // DCHECK is sufficient as returning {nullptr} is safe.
        type_
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, size: u32, zone: *mut Zone) {
        let mut segment_idx = size / Self::SEGMENT_SIZE;
        // Stop on the first segment (iterating backwards) which already exists.
        while __atomic_base::load(
            (&raw mut (*this).segments
                as *mut AtomicPtr<
                    *mut CanonicalTypeVectorSegment,
                    __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>,
                >)
                .offset(segment_idx as isize)
                as *const __atomic_base<
                    *mut CanonicalTypeVectorSegment,
                    __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>,
                >,
            MEMORY_ORDER_RELAXED,
        )
        .is_null()
        {
            __atomic_base::store(
                (&raw mut (*this).segments
                    as *mut AtomicPtr<
                        *mut CanonicalTypeVectorSegment,
                        __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>,
                    >)
                    .offset(segment_idx as isize)
                    as *mut __atomic_base<
                        *mut CanonicalTypeVectorSegment,
                        __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>,
                    >,
                Zone::make_2::<CanonicalTypeVectorSegment>(zone),
                MEMORY_ORDER_RELAXED,
            );
            let is = segment_idx == 0;
            segment_idx = segment_idx.wrapping_sub(1);
            if is {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, index: CanonicalTypeIndex, type_: *const CanonicalType) {
        // No checking needed, this is only executed after CheckMaxCanonicalIndex.
        let segment_idx = index.base.index / Self::SEGMENT_SIZE;
        let segment = __atomic_base::load(
            (&raw mut (*this).segments
                as *mut AtomicPtr<
                    *mut CanonicalTypeVectorSegment,
                    __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>,
                >)
                .offset(segment_idx as isize)
                as *const __atomic_base<
                    *mut CanonicalTypeVectorSegment,
                    __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>,
                >,
            MEMORY_ORDER_RELAXED,
        );
        CanonicalTypeVectorSegment::set(segment, index.base.index % Self::SEGMENT_SIZE, type_);
    }

    #[inline]
    pub unsafe fn clear_for_testing(this: *mut Self) {
        for i in 0..Self::NUM_SEGMENTS {
            if __atomic_base::load(
                (&raw mut (*this).segments
                    as *mut AtomicPtr<
                        *mut CanonicalTypeVectorSegment,
                        __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>,
                    >)
                    .offset(i as isize)
                    as *const __atomic_base<
                        *mut CanonicalTypeVectorSegment,
                        __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>,
                    >,
                MEMORY_ORDER_RELAXED,
            )
            .is_null()
            {
                break;
            }
            __atomic_base::<*mut CanonicalTypeVectorSegment, __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>>::store((&raw mut (*this).segments as *mut AtomicPtr<*mut CanonicalTypeVectorSegment, __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>>).offset(i as isize) as *mut __atomic_base<*mut CanonicalTypeVectorSegment, __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>>, ptr::null_mut(), MEMORY_ORDER_RELAXED);
        }
    }
}

impl CanonicalTypeVectorSegment {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).content
                as *mut AtomicPtr<*const CanonicalType, __cxx_atomic_base_impl<*const CanonicalType>>,
            rt::len(&raw const (*this).content),
            |e_1| *e_1 = AtomicPtr::<*const CanonicalType, __cxx_atomic_base_impl<*const CanonicalType>>::new(),
        );
    }
}

impl CanonicalTypeVector {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).segments
                as *mut AtomicPtr<
                    *mut CanonicalTypeVectorSegment,
                    __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>,
                >,
            rt::len(&raw const (*this).segments),
            |e_1| {
                *e_1 = AtomicPtr::<
                    *mut CanonicalTypeVectorSegment,
                    __cxx_atomic_base_impl<*mut CanonicalTypeVectorSegment>,
                >::new()
            },
        );
    }
}
