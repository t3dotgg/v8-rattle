// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/liveness-broker.h

use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::sentinel_pointer::SENTINEL_POINTER;
use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::src::d8::d8_console::D8Console;

impl LivenessBroker {
    #[inline]
    pub unsafe fn is_heap_object_alive_d8_console(this: *const Self, object: *const D8Console) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_d8_console_ptr()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<D8Console>::get_trace_descriptor(object as *const rt::c_void).base_object_payload,
            )
    }
}
