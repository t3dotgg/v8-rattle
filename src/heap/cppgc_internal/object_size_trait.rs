// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/object-size-trait.cc

use crate::include::cppgc::object_size_trait::BaseObjectSizeTrait;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::object_view::ObjectView;

impl BaseObjectSizeTrait {
    // static
    pub unsafe fn GetObjectSizeForGarbageCollected(object: *const rt::c_void) -> usize {
        let mut t_1 = rt::room!(ObjectView<1>);
        ObjectView::<1>::internal_ctor_HeapObjectHeader_ref_b714b(
            &raw mut t_1,
            HeapObjectHeader::internal_FromObject_void_ptr_b0838(object),
        );
        ObjectView::<1>::internal_Size_const_47a41(&raw mut t_1)
    }

    // static
    pub unsafe fn GetObjectSizeForGarbageCollectedMixin(address: *const rt::c_void) -> usize {
        // `address` is guaranteed to be on a normal page because large object mixins
        // are not supported.
        let header = BasePage::ObjectHeaderFromInnerAddress_342::<1>(
            BasePage::internal_FromPayload_void_ptr_aee38(address),
            address,
        );
        HeapObjectHeader::ObjectSize_1(header)
    }
}
