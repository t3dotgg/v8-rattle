// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-worklists.h

use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_worklists::MarkingWorklists_ExternalMarkingWorklist;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_2bc3d, container_internal_raw_hash_set_60269,
};

impl MarkingWorklists_ExternalMarkingWorklist {
    pub unsafe fn Contains_0(this: *mut Self, object: *mut HeapObjectHeader) -> bool {
        container_internal_op_ne_iterator_ref_iterator_ref_2bc3d::<FlatHashSetPolicy<*mut HeapObjectHeader>, *mut HeapObjectHeader>(&container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut HeapObjectHeader>>::container_internal_find_T_3509_8cf2b(&raw mut (*this).objects_.base, &raw const object), &container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*mut HeapObjectHeader>>::end::<*mut HeapObjectHeader>(&raw mut (*this).objects_.base))
    }
}
