// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-worklists.h

use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_worklists::ExternalMarkingWorklist;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqHash;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::ne_2;
use rt::{Place as _, Ptr, Text as _};

impl ExternalMarkingWorklist {
    pub unsafe fn contains_non_atomic(&self, object: Ptr<HeapObjectHeader>) -> bool {
        ne_2(
            Ptr::to(
                &mut self
                    .objects
                    .find_mut::<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>, HashEqHash<Ptr<HeapObjectHeader>>>(
                        object.p(),
                    ),
            ),
            Ptr::to(&mut self.objects.end_mut::<Ptr<HeapObjectHeader>>()),
        )
    }
}
