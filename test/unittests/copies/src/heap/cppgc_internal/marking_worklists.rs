// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-worklists.h

use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_5efe7, raw_hash_set_b627,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_worklists::MarkingWorklists_ExternalMarkingWorklist;

impl MarkingWorklists_ExternalMarkingWorklist {
    pub unsafe fn Contains_0(this: *mut Self, object: *mut HeapObjectHeader) -> bool {
        container_internal_op_ne_iterator_ref_iterator_ref_5efe7(
            &raw_hash_set_b627::find_HeapObjectHeader_ptr(&raw mut (*this).objects_.base, &raw const object),
            &raw_hash_set_b627::end(&raw mut (*this).objects_.base),
        )
    }
}
