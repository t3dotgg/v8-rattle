// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/raw-heap.cc, src/heap/cppgc-internal/raw-heap.h
// What libv8.so has in another form than src/heap/cppgc_internal/raw_heap.rs, or alone.

use super::*;
use crate::include::cppgc::custom_space::CustomSpaceBaseVtable;

impl RawHeap {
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
        let mut j: usize = 0;
        while j < custom_spaces.size() {
            self.spaces.push_back(Ptr::to(
                &mut rt::scoped(unique_ptr::<BaseSpace, default_delete<BaseSpace>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique_normal_page_space(
                        self.p(),
                        Self::NUMBER_OF_REGULAR_SPACES.wrapping_add(j),
                        {
                            let object = custom_spaces.index(j).arrow();
                            ((*object.cast::<Ptr<CustomSpaceBaseVtable>>()).is_compactable)(object.raw())
                        },
                    ))
                    .0,
                )))
                .0,
            ));
            j += 1;
        }
    }
}
