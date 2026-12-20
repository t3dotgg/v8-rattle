// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/liveness-broker.h

use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::sentinel_pointer::kSentinelPointer;
use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::src::d8::d8_console::D8Console;

impl LivenessBroker {
    #[inline]
    pub unsafe fn IsHeapObjectAlive_D8Console(this: *const Self, object: *const D8Console) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_D8Console_ptr_const_D8Console()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase::<D8Console>::internal_GetTraceDescriptor_void_ptr_72c97(object as *const rt::c_void)
                    .base_object_payload,
            )
    }
}
