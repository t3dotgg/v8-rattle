// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/raw-heap.cc, src/heap/cppgc-internal/raw-heap.h

use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::vector::{VectorBaseSpace, VectorCustomSpaceBase};
use crate::src::copies::lib::memory::{make_unique_large_page_space, make_unique_normal_page_space};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_space::BaseSpace;
use rt::{Place as _, Ptr, Text as _};

/// RawHeap is responsible for space management.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawHeap {
    pub main_heap: Ptr<HeapBase>,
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
    pub unsafe fn begin(&self) -> __wrap_iter<Ptr<unique_ptr<BaseSpace, default_delete<BaseSpace>>>> {
        self.spaces.begin_mut()
    }

    #[inline]
    pub unsafe fn end(&self) -> __wrap_iter<Ptr<unique_ptr<BaseSpace, default_delete<BaseSpace>>>> {
        self.spaces.end_mut()
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.spaces.size() }

    #[inline]
    pub unsafe fn space_mut(&self, type_: RegularSpaceType) -> Ptr<BaseSpace> {
        let index = type_ as usize;
        rt::dcheck!(Self::NUMBER_OF_REGULAR_SPACES > index);
        self.space_usize(index)
    }

    #[inline]
    pub unsafe fn space(&self, space: RegularSpaceType) -> Ptr<BaseSpace> { self.space_mut(space) }

    #[inline]
    pub unsafe fn custom_space(&self, space_index: CustomSpaceIndex) -> Ptr<BaseSpace> {
        self.space_usize(self.space_index_for_custom_space(space_index))
    }

    #[inline]
    pub unsafe fn heap(&self) -> Ptr<HeapBase> { self.main_heap }

    #[inline]
    // DCHECK_LT(space_index.value, spaces.size() - NUMBER_OF_REGULAR_SPACES);
    pub unsafe fn space_index_for_custom_space(&self, space_index: CustomSpaceIndex) -> usize {
        Self::NUMBER_OF_REGULAR_SPACES.wrapping_add(space_index.value)
    }

    #[inline]
    pub unsafe fn space_usize(&self, space_index: usize) -> Ptr<BaseSpace> {
        // DCHECK_GT(spaces.size(), space_index);
        let space = self.spaces.index_mut(space_index).get();
        rt::dcheck!(!space.is_null());
        space
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(&self, heap: Ptr<HeapBase>, custom_spaces: Ptr<VectorCustomSpaceBase>) {
        self.m().main_heap = heap;
        self.m().spaces = VectorBaseSpace::new();
        let mut i: usize = 0;
        while i < RegularSpaceType::Large as usize {
            self.spaces.push_back(Ptr::to(
                &mut rt::scoped(unique_ptr::<BaseSpace, default_delete<BaseSpace>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique_normal_page_space(self.p(), i, false)).0,
                )))
                .0,
            ));
            i += 1;
        }
        self.spaces.push_back(Ptr::to(
            &mut rt::scoped(unique_ptr::<BaseSpace, default_delete<BaseSpace>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_large_page_space(self.p(), RegularSpaceType::Large as usize)).0,
            )))
            .0,
        ));
        // DCHECK_EQ(NUMBER_OF_REGULAR_SPACES, spaces.size());
        let mut j: usize = 0;
        while j < custom_spaces.size() {
            self.spaces.push_back(Ptr::to(
                &mut rt::scoped(unique_ptr::<BaseSpace, default_delete<BaseSpace>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique_normal_page_space(
                        self.p(),
                        Self::NUMBER_OF_REGULAR_SPACES.wrapping_add(j),
                        custom_spaces.index(j).is_compactable(),
                    ))
                    .0,
                )))
                .0,
            ));
            j += 1;
        }
    }

    pub unsafe fn destroy(&self) { self.spaces.destroy_2(); }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/raw_heap.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
