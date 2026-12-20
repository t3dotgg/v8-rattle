// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/liveness-broker.h

use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::sentinel_pointer::kSentinelPointer;
use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::test_::cctest::test_api::TestGarbagedCollectedData;

impl LivenessBroker {
    #[inline]
    pub unsafe fn IsHeapObjectAlive_TestGarbagedCollectedData(
        this: *const Self,
        object: *const TestGarbagedCollectedData,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_TestGarbagedCollectedData_ptr_const_TestGarbagedCollectedData()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase::<TestGarbagedCollectedData>::internal_GetTraceDescriptor_void_ptr_60dcc(
                    object as *const rt::c_void,
                )
                .base_object_payload,
            )
    }
}
