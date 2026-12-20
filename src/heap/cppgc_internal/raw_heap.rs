// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/raw-heap.cc, src/heap/cppgc-internal/raw-heap.h

use crate::include::cppgc::custom_space::{CustomSpaceBase, CustomSpaceBaseVtable, CustomSpaceIndex};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{UniquePtrBaseSpace, UniquePtrLargePageSpace, UniquePtrNormalPageSpace};
use crate::lib::vector::{VectorBaseSpace, VectorCustomSpaceBase};
use crate::src::copies::lib::memory::{make_unique_large_page_space, make_unique_normal_page_space};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LargePageSpace, NormalPageSpace};

/// RawHeap is responsible for space management.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawHeap {
    pub main_heap: *mut HeapBase,
    pub spaces: VectorBaseSpace,
}

/// Normal spaces are used to store objects of different size classes:
/// - Normal1:  < 32 bytes
/// - Normal2:  < 64 bytes
/// - Normal3:  < 128 bytes
/// - Normal4: >= 128 bytes
///
/// Objects of size greater than 2^16 get stored in the large space.
///
/// Users can override where objects are allocated via cppgc::CustomSpace to
/// force allocation in a custom space.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RegularSpaceType {
    Normal1,
    Normal2,
    Normal3,
    Normal4,
    Large,
}

impl RawHeap {
    pub const NUMBER_OF_REGULAR_SPACES: usize = RegularSpaceType::Large as usize + 1;
}

pub static NUMBER_OF_REGULAR_SPACES_STATIC: rt::Const<usize> = rt::Const::new(RawHeap::NUMBER_OF_REGULAR_SPACES);

impl RawHeap {
    /// Space iteration support.
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut UniquePtrBaseSpace> {
        VectorBaseSpace::begin(&raw mut (*this).spaces)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter<*mut UniquePtrBaseSpace> {
        VectorBaseSpace::end(&raw mut (*this).spaces)
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { VectorBaseSpace::size(&raw const (*this).spaces) }

    #[inline]
    pub unsafe fn space(this: *mut Self, type_: RegularSpaceType) -> *mut BaseSpace {
        let index = type_ as usize;
        Self::space_usize(this, index)
    }

    #[inline]
    pub unsafe fn space_const(this: *const Self, space: RegularSpaceType) -> *const BaseSpace {
        Self::space(this as *mut Self, space)
    }

    #[inline]
    pub unsafe fn custom_space(this: *mut Self, space_index: CustomSpaceIndex) -> *mut BaseSpace {
        Self::space_usize(this, Self::space_index_for_custom_space(this, space_index))
    }

    #[inline]
    pub unsafe fn heap(this: *mut Self) -> *mut HeapBase { (*this).main_heap }

    #[inline]
    pub unsafe fn space_index_for_custom_space(this: *const Self, space_index: CustomSpaceIndex) -> usize {
        Self::NUMBER_OF_REGULAR_SPACES.wrapping_add(space_index.value)
    }

    #[inline]
    pub unsafe fn space_usize(this: *mut Self, space_index: usize) -> *mut BaseSpace {
        let space = (*VectorBaseSpace::index(&raw mut (*this).spaces, space_index)).get();
        space
    }

    pub unsafe fn construct(this: *mut Self, heap: *mut HeapBase, custom_spaces: *const VectorCustomSpaceBase) {
        (*this).main_heap = heap;
        (*this).spaces = VectorBaseSpace::new();
        let mut i: usize = 0;
        while i < RegularSpaceType::Large as usize {
            VectorBaseSpace::push_back_move(
                &raw mut (*this).spaces,
                &mut rt::scoped(UniquePtrBaseSpace::from_unique_ptr::<UniquePtrNormalPageSpace, NormalPageSpace>(
                    &mut rt::scoped(make_unique_normal_page_space(this, i, false)).0,
                ))
                .0,
            );
            i += 1;
        }
        VectorBaseSpace::push_back_move(
            &raw mut (*this).spaces,
            &mut rt::scoped(UniquePtrBaseSpace::from_unique_ptr::<UniquePtrLargePageSpace, LargePageSpace>(
                &mut rt::scoped(make_unique_large_page_space(this, RegularSpaceType::Large as usize)).0,
            ))
            .0,
        );
        let mut j: usize = 0;
        while j < VectorCustomSpaceBase::size(custom_spaces) {
            VectorBaseSpace::push_back_move(
                &raw mut (*this).spaces,
                &mut rt::scoped(UniquePtrBaseSpace::from_unique_ptr::<UniquePtrNormalPageSpace, NormalPageSpace>(
                    &mut rt::scoped(make_unique_normal_page_space(
                        this,
                        Self::NUMBER_OF_REGULAR_SPACES.wrapping_add(j),
                        {
                            let object = (*VectorCustomSpaceBase::index_const(custom_spaces, j)).arrow()
                                as *const CustomSpaceBase;
                            ((**(object as *const *const CustomSpaceBaseVtable)).is_compactable)(object)
                        },
                    ))
                    .0,
                ))
                .0,
            );
            j += 1;
        }
    }

    pub unsafe fn destroy(this: *mut Self) { VectorBaseSpace::destroy_2(&raw mut (*this).spaces); }
}
