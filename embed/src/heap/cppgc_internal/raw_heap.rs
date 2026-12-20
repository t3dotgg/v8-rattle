// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/raw-heap.cc, src/heap/cppgc-internal/raw-heap.h
// What libv8.so has in another form than src/heap/cppgc_internal/raw_heap.rs, or alone.

use super::*;
use crate::include::cppgc::custom_space::CustomSpaceBaseVtable;

impl RawHeap {
    pub unsafe fn construct(this: *mut Self, heap: *mut HeapBase, custom_spaces: *const VectorCustomSpaceBase) {
        (*this).main_heap = heap;
        (*this).spaces = VectorBaseSpace::new();
        let mut i: usize = 0;
        while i < RegularSpaceType::Large as usize {
            VectorBaseSpace::push_back(
                &raw mut (*this).spaces,
                &mut rt::scoped(unique_ptr::<BaseSpace, default_delete<BaseSpace>>::from_unique_ptr::<
                    unique_ptr<NormalPageSpace, default_delete<NormalPageSpace>>,
                    NormalPageSpace,
                >(&mut rt::scoped(make_unique_normal_page_space(this, i, false)).0))
                .0,
            );
            i += 1;
        }
        VectorBaseSpace::push_back(
            &raw mut (*this).spaces,
            &mut rt::scoped(unique_ptr::<BaseSpace, default_delete<BaseSpace>>::from_unique_ptr::<
                unique_ptr<LargePageSpace, default_delete<LargePageSpace>>,
                LargePageSpace,
            >(
                &mut rt::scoped(make_unique_large_page_space(this, RegularSpaceType::Large as usize)).0
            ))
            .0,
        );
        let mut j: usize = 0;
        while j < VectorCustomSpaceBase::size(custom_spaces) {
            VectorBaseSpace::push_back(
                &raw mut (*this).spaces,
                &mut rt::scoped(unique_ptr::<BaseSpace, default_delete<BaseSpace>>::from_unique_ptr::<
                    unique_ptr<NormalPageSpace, default_delete<NormalPageSpace>>,
                    NormalPageSpace,
                >(
                    &mut rt::scoped(make_unique_normal_page_space(
                        this,
                        Self::NUMBER_OF_REGULAR_SPACES.wrapping_add(j),
                        {
                            let object =
                                (*VectorCustomSpaceBase::index(custom_spaces, j)).arrow() as *const CustomSpaceBase;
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
}
