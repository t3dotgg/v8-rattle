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
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::objects::tagged::TaggedUnion;
use crate::src::objects::union::UnionCppGCManagedBase;

/// The class is used to remember V8 to Oilpan references.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossHeapRememberedSet {
    pub heap_base: *mut HeapBase,
    /// The vector keeps handles to remembered V8 objects that have outgoing
    /// references to the cppgc heap. Please note that the handles are global.
    pub remembered_v8_to_cppgc_references: VectorJSObjectUnion,
}

impl CrossHeapRememberedSet {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorJSObjectUnion::destroy(&raw mut (*this).remembered_v8_to_cppgc_references);
    }

    #[inline]
    pub unsafe fn new(heap_base: *mut HeapBase) -> Self {
        Self { heap_base, remembered_v8_to_cppgc_references: VectorJSObjectUnion::new() }
    }

    pub unsafe fn visit(this: *mut Self, isolate: *mut Isolate, f: impl Fn(TaggedUnion<UnionCppGCManagedBase>) + Copy) {
        for obj in rt::each(
            VectorJSObjectUnion::begin_mut(&raw mut (*this).remembered_v8_to_cppgc_references).__i,
            VectorJSObjectUnion::end_mut(&raw mut (*this).remembered_v8_to_cppgc_references).__i,
        ) {
            f((*obj).deref_3());
        }
    }

    pub unsafe fn remember_reference_if_needed(
        this: *mut Self,
        isolate: *mut Isolate,
        host_obj: TaggedUnion<UnionCppGCManagedBase>,
        cppgc_object: *mut rt::c_void,
    ) {
        rt::dcheck!(!cppgc_object.is_null());
        // Any in-cage pointer must point to a vaild, not freed cppgc object.
        let page = BasePage::from_inner_address_mut((*this).heap_base, cppgc_object);
        // TODO(v8:13475): Better filter with on-cage check.
        if page.is_null() {
            return;
        }
        let value_hoh =
            BasePage::object_header_from_inner_address_mut::<{ AccessMode::NonAtomic as u8 }>(page, cppgc_object);
        if !HeapObjectHeader::is_young(value_hoh) {
            return;
        }
        VectorJSObjectUnion::push_back(
            &raw mut (*this).remembered_v8_to_cppgc_references,
            GlobalHandles::create_union(Isolate::global_handles(isolate), host_obj),
        );
    }

    pub unsafe fn reset(this: *mut Self, isolate: *mut Isolate) {
        for h in rt::each(
            VectorJSObjectUnion::begin_mut(&raw mut (*this).remembered_v8_to_cppgc_references).__i,
            VectorJSObjectUnion::end_mut(&raw mut (*this).remembered_v8_to_cppgc_references).__i,
        ) {
            GlobalHandles::destroy_with_location((*h).base.location());
        }
        VectorJSObjectUnion::clear(&raw mut (*this).remembered_v8_to_cppgc_references);
        VectorJSObjectUnion::shrink_to_fit(&raw mut (*this).remembered_v8_to_cppgc_references);
    }
}
