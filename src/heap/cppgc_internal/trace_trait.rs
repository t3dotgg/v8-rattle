// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/trace-trait.cc

use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitFromInnerAddressImpl};
use crate::src::heap::cppgc_internal::gc_info_table::GlobalGCInfoTable;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;

impl TraceTraitFromInnerAddressImpl {
    pub unsafe fn get_trace_descriptor(address: *const rt::c_void) -> TraceDescriptor {
        // address is guaranteed to be on a normal page because this is used only for
        // mixins.
        let page = BasePage::from_payload(address);
        let header = BasePage::object_header_from_inner_address_concurrent(page, address);
        TraceDescriptor {
            base_object_payload: HeapObjectHeader::object_start(header) as *const rt::c_void,
            callback: (*GlobalGCInfoTable::gc_info_from_index(HeapObjectHeader::get_gc_info_index::<
                { AccessMode::Atomic as u8 },
            >(header)))
            .trace,
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/trace_trait.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
