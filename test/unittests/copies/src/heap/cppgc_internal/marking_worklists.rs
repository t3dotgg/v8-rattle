// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-worklists.h

use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_worklists::ExternalMarkingWorklist;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqHash;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{ne, raw_hash_set_2};

impl ExternalMarkingWorklist {
    pub unsafe fn contains_non_atomic(this: *mut Self, object: *mut HeapObjectHeader) -> bool {
        ne::<FlatHashSetPolicy<*mut HeapObjectHeader>, *mut HeapObjectHeader>(
            &raw_hash_set_2::<FlatHashSetPolicy<*mut HeapObjectHeader>>::find_mut::<
                *mut HeapObjectHeader,
                *mut HeapObjectHeader,
                (),
                (),
                HashEqHash<*mut HeapObjectHeader>,
            >(&raw mut (*this).objects.base, &raw const object),
            &raw_hash_set_2::<FlatHashSetPolicy<*mut HeapObjectHeader>>::end_mut::<*mut HeapObjectHeader>(
                &raw mut (*this).objects.base,
            ),
        )
    }
}
