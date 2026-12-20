// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/trace-trait.cc

use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitFromInnerAddressImpl};
use crate::src::heap::cppgc_internal::gc_info_table::GlobalGCInfoTable;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;

impl TraceTraitFromInnerAddressImpl {
    pub unsafe fn GetTraceDescriptor(address: *const rt::c_void) -> TraceDescriptor {
        // address is guaranteed to be on a normal page because this is used only for
        // mixins.
        let page = BasePage::internal_FromPayload_void_ptr_aee38(address);
        let header: *const HeapObjectHeader = BasePage::ObjectHeaderFromInnerAddressConcurrent_1(page, address);
        TraceDescriptor {
            base_object_payload: HeapObjectHeader::ObjectStart(header) as *const rt::c_void,
            callback: (*GlobalGCInfoTable::GCInfoFromIndex(HeapObjectHeader::GetGCInfoIndex_1(header))).trace,
        }
    }
}
