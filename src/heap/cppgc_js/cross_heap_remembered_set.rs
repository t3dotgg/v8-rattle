// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/cross-heap-remembered-set.cc, src/heap/cppgc-js/cross-heap-remembered-set.h

use crate::lib::vector::VectorJSObjectUnion;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::objects::tagged::TaggedUnion;
use crate::src::objects::union::UnionCppGCManagedBase;
use rt::{Place as _, Ptr, Text as _};

/// The class is used to remember V8 to Oilpan references.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossHeapRememberedSet {
    pub heap_base: Ptr<HeapBase>,
    /// The vector keeps handles to remembered V8 objects that have outgoing
    /// references to the cppgc heap. Please note that the handles are global.
    pub remembered_v8_to_cppgc_references: VectorJSObjectUnion,
}

impl CrossHeapRememberedSet {
    #[inline]
    pub unsafe fn destroy(&self) { self.remembered_v8_to_cppgc_references.destroy(); }

    #[inline]
    pub unsafe fn new(heap_base: Ptr<HeapBase>) -> Self {
        Self { heap_base, remembered_v8_to_cppgc_references: VectorJSObjectUnion::new() }
    }

    pub unsafe fn visit(&self, isolate: Ptr<Isolate>, f: impl Fn(TaggedUnion<UnionCppGCManagedBase>) + Copy) {
        for obj in rt::each(
            self.remembered_v8_to_cppgc_references.begin_mut().__i,
            self.remembered_v8_to_cppgc_references.end_mut().__i,
        ) {
            f((*obj).deref_2());
        }
    }

    pub unsafe fn remember_reference_if_needed(
        &self,
        isolate: Ptr<Isolate>,
        host_obj: TaggedUnion<UnionCppGCManagedBase>,
        cppgc_object: Ptr<rt::c_void>,
    ) {
        rt::dcheck!(!cppgc_object.is_null());
        // Any in-cage pointer must point to a vaild, not freed cppgc object.
        let page = BasePage::from_inner_address_mut(self.heap_base, cppgc_object);
        // TODO(v8:13475): Better filter with on-cage check.
        if page.is_null() {
            return;
        }
        let value_hoh = page.object_header_from_inner_address_mut::<{ AccessMode::NonAtomic as u8 }>(cppgc_object);
        if !value_hoh.is_young() {
            return;
        }
        self.remembered_v8_to_cppgc_references.push_back_move(isolate.global_handles().create_union(host_obj));
    }

    pub unsafe fn reset(&self, isolate: Ptr<Isolate>) {
        for h in rt::each(
            self.remembered_v8_to_cppgc_references.begin_mut().__i,
            self.remembered_v8_to_cppgc_references.end_mut().__i,
        ) {
            GlobalHandles::destroy_with_location(h.location());
        }
        self.remembered_v8_to_cppgc_references.clear();
        self.remembered_v8_to_cppgc_references.shrink_to_fit();
    }
}
