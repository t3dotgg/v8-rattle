// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/cross-heap-remembered-set.cc, src/heap/cppgc-js/cross-heap-remembered-set.h

use crate::lib::__vector::vector::vector_f706;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::minor_mark_sweep::MinorMarkSweepCollector_MarkRootsFromTracedHandles_Lambda;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_351e1};
use crate::src::objects::union::Union_JSObject_bc8a;

impl CrossHeapRememberedSet {
    pub unsafe fn RememberReferenceIfNeeded(
        this: *mut Self,
        isolate: *mut Isolate,
        host_obj: internal_Tagged_351e1<Union_JSObject_bc8a, Tagged_HeapObject>,
        cppgc_object: *mut rt::c_void,
    ) {
        // Any in-cage pointer must point to a vaild, not freed cppgc object.
        let page = BasePage::internal_FromInnerAddress_HeapBase_ptr_void_ptr_5a1ea((*this).heap_base_, cppgc_object);
        // TODO(v8:13475): Better filter with on-cage check.
        if page.is_null() {
            return;
        }
        let value_hoh = BasePage::ObjectHeaderFromInnerAddress::<0>(page, cppgc_object);
        if !HeapObjectHeader::IsYoung_0(value_hoh) {
            return;
        }
        vector_f706::__Cr_push_back_T_780bf(
            &raw mut (*this).remembered_v8_to_cppgc_references_,
            GlobalHandles::internal_Create_T_19_f8bbd::<Union_JSObject_bc8a>(
                Isolate::global_handles(isolate),
                host_obj,
            ),
        );
    }

    pub unsafe fn Reset(this: *mut Self, isolate: *mut Isolate) {
        for h in rt::each(
            vector_f706::begin(&raw mut (*this).remembered_v8_to_cppgc_references_).__i_,
            vector_f706::end(&raw mut (*this).remembered_v8_to_cppgc_references_).__i_,
        ) {
            GlobalHandles::Destroy((*h).base.location());
        }
        vector_f706::__Cr_clear_b473f(&raw mut (*this).remembered_v8_to_cppgc_references_);
        vector_f706::shrink_to_fit(&raw mut (*this).remembered_v8_to_cppgc_references_);
    }
}

/// The class is used to remember V8 to Oilpan references.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossHeapRememberedSet {
    pub heap_base_: *mut HeapBase,
    /// The vector keeps handles to remembered V8 objects that have outgoing
    /// references to the cppgc heap. Please note that the handles are global.
    pub remembered_v8_to_cppgc_references_: vector_f706,
}

impl CrossHeapRememberedSet {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_f706::__Cr_dtor_6810b(&raw mut (*this).remembered_v8_to_cppgc_references_);
    }

    #[inline]
    pub unsafe fn new(heap_base: *mut HeapBase) -> Self {
        Self { heap_base_: heap_base, remembered_v8_to_cppgc_references_: vector_f706::new() }
    }

    pub unsafe fn Visit_Lambda(
        this: *mut Self,
        isolate: *mut Isolate,
        f: MinorMarkSweepCollector_MarkRootsFromTracedHandles_Lambda,
    ) {
        for obj in rt::each(
            vector_f706::begin(&raw mut (*this).remembered_v8_to_cppgc_references_).__i_,
            vector_f706::end(&raw mut (*this).remembered_v8_to_cppgc_references_).__i_,
        ) {
            MinorMarkSweepCollector_MarkRootsFromTracedHandles_Lambda::call(
                &raw const f,
                (*obj).internal_op_deref_const_693fd(),
            );
        }
    }
}
