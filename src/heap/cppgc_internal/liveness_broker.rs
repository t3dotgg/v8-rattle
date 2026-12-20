// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/liveness-broker.cc, src/heap/cppgc-internal/liveness-broker.h

use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;

impl LivenessBroker {
    pub unsafe fn IsHeapObjectAliveImpl(this: *const Self, payload: *const rt::c_void) -> bool {
        HeapObjectHeader::IsMarked_0(HeapObjectHeader::internal_FromObject_void_ptr_b0838(payload))
    }
}

impl LivenessBrokerFactory {
    // static
    pub unsafe fn Create() -> LivenessBroker { rt::zeroed!(LivenessBroker) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LivenessBrokerFactory {
    pub _empty: u8,
}
