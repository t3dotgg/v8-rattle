// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/raw-heap.cc, src/heap/cppgc-internal/raw-heap.h

use crate::include::cppgc::custom_space::{CustomSpaceBase, CustomSpaceBase_vtable, CustomSpaceIndex};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::unique_ptr::unique_ptr_BaseSpace;
use crate::lib::__vector::vector::{vector_unique_ptr_BaseSpace, vector_unique_ptr_CustomSpaceBase};
use crate::src::copies::lib::__memory::unique_ptr::{make_unique_LargePageSpace_0, make_unique_NormalPageSpace_0};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LargePageSpace, NormalPageSpace};

impl RawHeap {
    pub unsafe fn ctor(this: *mut Self, heap: *mut HeapBase, custom_spaces: *const vector_unique_ptr_CustomSpaceBase) {
        (*this).main_heap_ = heap;
        (*this).spaces_ = vector_unique_ptr_BaseSpace::new();
        let mut i: usize = 0;
        while i < raw_heap_regular_space_type::kLarge as usize {
            vector_unique_ptr_BaseSpace::__Cr_push_back_T_73067(
                &raw mut (*this).spaces_,
                &mut rt::scoped(unique_ptr_BaseSpace::__Cr_new_T_192_5224d::<NormalPageSpace>(
                    &mut rt::scoped(make_unique_NormalPageSpace_0(this, i, false)).0,
                ))
                .0,
            );
            i = i.wrapping_add(1);
        }
        vector_unique_ptr_BaseSpace::__Cr_push_back_T_73067(
            &raw mut (*this).spaces_,
            &mut rt::scoped(unique_ptr_BaseSpace::__Cr_new_T_192_5224d::<LargePageSpace>(
                &mut rt::scoped(make_unique_LargePageSpace_0(this, raw_heap_regular_space_type::kLarge as usize)).0,
            ))
            .0,
        );
        let mut j: usize = 0;
        while j < vector_unique_ptr_CustomSpaceBase::size(custom_spaces) {
            vector_unique_ptr_BaseSpace::__Cr_push_back_T_73067(
                &raw mut (*this).spaces_,
                &mut rt::scoped(unique_ptr_BaseSpace::__Cr_new_T_192_5224d::<NormalPageSpace>(
                    &mut rt::scoped(make_unique_NormalPageSpace_0(
                        this,
                        Self::kNumberOfRegularSpaces.wrapping_add(j),
                        {
                            let this_1 = (*vector_unique_ptr_CustomSpaceBase::op_index_const(custom_spaces, j))
                                .op_arrow() as *const CustomSpaceBase;
                            ((**(this_1 as *const *const CustomSpaceBase_vtable)).IsCompactable)(this_1)
                        },
                    ))
                    .0,
                ))
                .0,
            );
            j = j.wrapping_add(1);
        }
    }

    pub unsafe fn dtor(this: *mut Self) { vector_unique_ptr_BaseSpace::__Cr_dtor_72fa9(&raw mut (*this).spaces_); }
}

/// RawHeap is responsible for space management.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawHeap {
    pub main_heap_: *mut HeapBase,
    pub spaces_: vector_unique_ptr_BaseSpace,
}

/// Normal spaces are used to store objects of different size classes:
/// - kNormal1:  < 32 bytes
/// - kNormal2:  < 64 bytes
/// - kNormal3:  < 128 bytes
/// - kNormal4: >= 128 bytes
///
/// Objects of size greater than 2^16 get stored in the large space.
///
/// Users can override where objects are allocated via cppgc::CustomSpace to
/// force allocation in a custom space.
pub type RawHeap_RegularSpaceType = u8;
pub mod raw_heap_regular_space_type {
    pub const kNormal1: u8 = 0;
    pub const kNormal2: u8 = 1;
    pub const kNormal3: u8 = 2;
    pub const kNormal4: u8 = 3;
    pub const kLarge: u8 = 4;
}

impl RawHeap {
    pub const kNumberOfRegularSpaces: usize = raw_heap_regular_space_type::kLarge as usize + 1;
}

pub static RawHeap_kNumberOfRegularSpaces_: rt::Const<usize> = rt::Const::new(RawHeap::kNumberOfRegularSpaces);

impl RawHeap {
    /// Space iteration support.
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut unique_ptr_BaseSpace> {
        vector_unique_ptr_BaseSpace::begin(&raw mut (*this).spaces_)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter<*mut unique_ptr_BaseSpace> {
        vector_unique_ptr_BaseSpace::end(&raw mut (*this).spaces_)
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { vector_unique_ptr_BaseSpace::size(&raw const (*this).spaces_) }

    #[inline]
    pub unsafe fn Space_RegularSpaceType(this: *mut Self, type_: RawHeap_RegularSpaceType) -> *mut BaseSpace {
        let index = type_ as usize;
        Self::Space(this, index)
    }

    #[inline]
    pub unsafe fn Space_RegularSpaceType_const(this: *const Self, space: RawHeap_RegularSpaceType) -> *const BaseSpace {
        Self::Space_RegularSpaceType(this as *mut Self, space)
    }

    #[inline]
    pub unsafe fn CustomSpace(this: *mut Self, space_index: CustomSpaceIndex) -> *mut BaseSpace {
        Self::Space(this, Self::SpaceIndexForCustomSpace(this, space_index))
    }

    #[inline]
    pub unsafe fn heap(this: *mut Self) -> *mut HeapBase { (*this).main_heap_ }

    #[inline]
    pub unsafe fn SpaceIndexForCustomSpace(this: *const Self, space_index: CustomSpaceIndex) -> usize {
        Self::kNumberOfRegularSpaces.wrapping_add(space_index.value)
    }

    #[inline]
    pub unsafe fn Space(this: *mut Self, space_index: usize) -> *mut BaseSpace {
        let space = (*vector_unique_ptr_BaseSpace::op_index(&raw mut (*this).spaces_, space_index)).get();
        space
    }
}
